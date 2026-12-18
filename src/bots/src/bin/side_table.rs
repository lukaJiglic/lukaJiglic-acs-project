//! The table "one side's cards" (spec 042, reading 6 and criterion 7).
//! From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin side_table -- BASE MODE DEALS SEED THREADS OUT LINE...
//! ```
//!
//! `BASE` is the base network's file, `MODE` natural, klop or berac, and
//! each `LINE` is `defence=STYLE` or `declarer=STYLE`, a style being
//! `random`, `rule`, `net:FILE` or `search:FILE`. The other side plays as
//! `net:BASE`. In klop `defence=STYLE` is one seat. See
//! `tarok_bots::side_table`.
//!
//! The file also compares every two lines of the same side on the same
//! deals (criterion 8 decides between the variants by that interval).

use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::json;
use tarok_bots::Model;
use tarok_bots::arena::interval;
use tarok_bots::side_table::{Mode, Style, measure, play};

const USAGE: &str = "usage: side_table BASE MODE DEALS SEED THREADS OUT LINE...";
const GROUPS: [&str; 5] = ["with a partner", "alone", "berac", "klop", "all"];

/// Is a deal of group `x`, against one of group `y`, counted in line `g`?
/// The last line holds every deal (criterion 8 decides by it).
fn counted(g: usize, x: usize, y: usize) -> bool {
    x == y && (x == g || g + 1 == GROUPS.len())
}

/// One deal of a line: the group, the number, won. None: not counted.
type Counted = Option<(usize, f64, bool)>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 7 {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let base_path = args[0].clone();
    let base = Arc::new(
        Model::from_bytes(&std::fs::read(&base_path).expect("the base model"))
            .expect("a model")
            .with_home_suits(),
    );
    let mode = Mode::parse(&args[1]).expect("a mode");
    let number = |i: usize| -> u64 { args[i].parse().expect(USAGE) };
    let (deals, seed, threads) = (number(2), number(3), number(4));
    let out = args[5].clone();
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads as usize)
        .build_global()
        .expect("the thread pool");
    let net = Style::parse(&format!("net:{base_path}")).expect("the base style");
    let run = |declarer: &Style, defence: &Style| -> Vec<Counted> {
        (0..deals)
            .into_par_iter()
            .map(|d| measure(&play(&base, seed, d, mode, declarer, defence), d))
            .collect()
    };
    let started = std::time::Instant::now();
    let reference = run(&net, &net);
    let mut lines = Vec::new();
    let mut emit = |name: &str, rows: &[Counted]| {
        for (g, group) in GROUPS.iter().enumerate() {
            let pairs: Vec<(f64, f64, bool)> = reference
                .iter()
                .zip(rows)
                .filter_map(|(b, x)| match (b, x) {
                    (Some(b), Some(x)) if counted(g, b.0, x.0) => Some((b.1, x.1, x.2)),
                    _ => None,
                })
                .collect();
            if pairs.is_empty() {
                continue;
            }
            let n = pairs.len() as f64;
            let mean = pairs.iter().map(|p| p.1).sum::<f64>() / n;
            let won = 100.0 * pairs.iter().filter(|p| p.2).count() as f64 / n;
            let diff = interval(&pairs.iter().map(|p| p.1 - p.0).collect::<Vec<_>>());
            println!(
                "{name:<44} {group:<15} {:>6} deals: {mean:+7.2}, won {won:5.1}% | against the base {:+.2} ({:+.2} to {:+.2})",
                pairs.len(),
                diff.mean,
                diff.low,
                diff.high
            );
            lines.push(json!({
                "line": name, "group": group, "deals": pairs.len(), "mean": mean, "won_percent": won,
                "against_base": {"mean": diff.mean, "low": diff.low, "high": diff.high},
            }));
        }
    };
    emit("base on both sides", &reference);
    let mut played: Vec<(&str, &String, Vec<Counted>)> = Vec::new();
    for line in &args[6..] {
        let (side, style) = line.split_once('=').expect("LINE is side=STYLE");
        let s = Style::parse(style).expect("a style");
        let rows = match side {
            "defence" => run(&net, &s),
            "declarer" => run(&s, &net),
            _ => panic!("the side is defence or declarer, not {side}"),
        };
        emit(line, &rows);
        played.push((side, line, rows));
    }
    let mut comparisons = Vec::new();
    for (i, (side, first, a)) in played.iter().enumerate() {
        for (other, second, b) in &played[i + 1..] {
            if side != other {
                continue;
            }
            for (g, group) in GROUPS.iter().enumerate() {
                let diff: Vec<f64> = a
                    .iter()
                    .zip(b)
                    .filter_map(|(a, b)| match (a, b) {
                        (Some(a), Some(b)) if counted(g, a.0, b.0) => Some(b.1 - a.1),
                        _ => None,
                    })
                    .collect();
                if diff.is_empty() {
                    continue;
                }
                let i = interval(&diff);
                println!(
                    "{second} minus {first}, {group}: {:+.2} ({:+.2} to {:+.2})",
                    i.mean, i.low, i.high
                );
                comparisons.push(json!({
                    "line": second, "minus": first, "group": group, "deals": diff.len(),
                    "mean": i.mean, "low": i.low, "high": i.high,
                }));
            }
        }
    }
    let file = json!({
        "base": base_path, "mode": args[1], "deals": deals, "seed": seed,
        "seconds": started.elapsed().as_secs_f64(), "lines": lines,
        "comparisons": comparisons,
        "note": "the declarer's mean entry (in klop the style seat's); the other side plays as the base network",
    });
    std::fs::write(&out, serde_json::to_string_pretty(&file).expect("json")).expect("the out file");
    ExitCode::SUCCESS
}
