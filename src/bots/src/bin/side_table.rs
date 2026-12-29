//! The table "one side's cards" (spec 042, reading 6 and criterion 7).
//! From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin side_table -- BASE MODE DEALS SEED THREADS OUT [other=STYLE] LINE...
//! ```
//!
//! `BASE` is the base network's file, `MODE` natural, klop or berac, and
//! each `LINE` is `defence=STYLE` or `declarer=STYLE`, a style being
//! `random`, `rule`, `net:FILE`, `search:FILE` or `likely-P-A:FILE` (spec
//! 044: a pool of P draws, weighted to the power A) or `exact-A-N-L:FILE`
//! (spec 046: N hands straight from the guess); `FILE+BELIEF` weights
//! them by a belief network. The other side plays as
//! `net:BASE`, or as `other=STYLE` says (criterion 17 of spec 044: against
//! `rule-v0`); all lines are then of one side. In klop `defence=STYLE` is one seat. See
//! `tarok_bots::side_table`.
//!
//! The file also compares every two lines of the same side on the same
//! deals (criterion 8 decides between the variants by that interval).
//!
//! The deals are played in blocks and kept in `OUT.rows`. The same command
//! started again goes on after the last whole block. Nothing is counted or
//! printed before the last deal, so no one can stop at a good moment.

use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::json;
use tarok_bots::Model;
use tarok_bots::arena::interval;
use tarok_bots::side_table::{Counted, Mode, Rows, Style, measure, pairings, play};

const USAGE: &str = "usage: side_table BASE MODE DEALS SEED THREADS OUT [other=STYLE] LINE...";
const GROUPS: [&str; 5] = ["with a partner", "alone", "berac", "klop", "all"];

/// Is a deal of group `x`, against one of group `y`, counted in line `g`?
/// The last line holds every deal (criterion 8 decides by it).
fn counted(g: usize, x: usize, y: usize) -> bool {
    x == y && (x == g || g + 1 == GROUPS.len())
}

/// Deals per block.
const BLOCK: u64 = 2_000;

/// FNV-1a: a short name for the content of a file.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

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
    // Who plays the side that no line is about.
    let other_name = args[6].strip_prefix("other=");
    let other = match other_name {
        Some(style) => Style::parse(style).expect("a style"),
        None => net.clone(),
    };
    let named = &args[6 + usize::from(other_name.is_some())..];
    let lines: Vec<(&str, Style)> = named
        .iter()
        .map(|line| {
            let (side, style) = line.split_once('=').expect("LINE is side=STYLE");
            (side, Style::parse(style).expect("a style"))
        })
        .collect();
    let first_side = lines.first().expect(USAGE).0;
    let styles = pairings(&net, &other, other_name.is_some(), &lines).expect(USAGE);
    let run = |deals: std::ops::Range<u64>, declarer: &Style, defence: &Style| -> Vec<Counted> {
        deals
            .into_par_iter()
            .map(|d| measure(&play(&base, seed, d, mode, declarer, defence), d))
            .collect()
    };
    let started = std::time::Instant::now();
    // The program itself is part of the name: a new build starts anew.
    let program = std::fs::read(std::env::current_exe().expect("this program")).expect("its file");
    let build = fnv(&program);
    let nets: Vec<u64> = args[6..]
        .iter()
        .map(|line| {
            line.split_once(':').map_or(0, |(_, files)| {
                files.split('+').fold(0u64, |h, path| {
                    h.rotate_left(7) ^ fnv(&std::fs::read(path).expect("a model"))
                })
            })
        })
        .collect();
    let base_net = fnv(&std::fs::read(&base_path).expect("the base model"));
    let head = json!([
        base_path,
        args[1],
        deals,
        seed,
        args[6..],
        build,
        base_net,
        nets
    ]);
    let path = std::path::PathBuf::from(format!("{out}.rows"));
    let mut rows = Rows::open(&path, &head.to_string(), styles.len()).expect("the rows file");
    while rows.deals() < deals {
        let from = rows.deals();
        let to = deals.min(from + BLOCK);
        let block: Vec<Vec<Counted>> = styles.iter().map(|(a, b)| run(from..to, a, b)).collect();
        rows.add(block).expect("the rows file");
        eprintln!(
            "{to} of {deals} deals, {:.0} s",
            started.elapsed().as_secs_f64()
        );
    }
    assert_eq!(rows.deals(), deals);
    let all = rows.into_lines();
    let mut all = all.into_iter();
    let reference = all.next().expect("the base");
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
    emit(
        &other_name.map_or("base on both sides".into(), |o| {
            format!("{first_side}=base against {o}")
        }),
        &reference,
    );
    let mut played: Vec<(&str, &String, Vec<Counted>)> = Vec::new();
    for line in named {
        let (side, _) = line.split_once('=').expect("LINE is side=STYLE");
        let rows = all.next().expect("a line's rows");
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
        "other_side": other_name.unwrap_or("the base network"),
        "seconds": started.elapsed().as_secs_f64(), "lines": lines,
        "comparisons": comparisons,
        "note": "the declarer's mean entry (in klop the style seat's); the other side plays as other_side says",
    });
    std::fs::write(&out, serde_json::to_string_pretty(&file).expect("json")).expect("the out file");
    ExitCode::SUCCESS
}
