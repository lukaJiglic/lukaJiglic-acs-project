//! Compares ways to pick a card on the same positions, one changed card at a
//! time ([`tarok_bots::one_step`]). From `src\bots`:
//!
//! ```text
//! cargo run --release --bin one_step -- DEALS SEED THREADS OUT ENDING RULE:FILE[+MORE] RULE:FILE[+MORE] ...
//! ```
//!
//! ENDING is the rule by which the first network finishes a deal:
//! `likely-everywhere` (quick) or a search. The first way plays the deals. The number is the gain per seat and deal,
//! in relative points, with a 95% interval by deal: each way against the
//! first, and every two others against each other.

use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::json;
use tarok_bots::arena::{interval, read_model};
use tarok_bots::net::ChoiceRule;
use tarok_bots::one_step::{Row, Way, measure};

const USAGE: &str =
    "usage: one_step DEALS SEED THREADS OUT ENDING RULE:FILE[+MORE] RULE:FILE[+MORE] ...";
const PART: u64 = 500;
const PARTS: [&str; 6] = [
    "the declarer's side",
    "the defence",
    "all",
    "tricks 1 to 4",
    "tricks 5 to 8",
    "tricks 9 to 12",
];

fn way(text: &str) -> Result<Way, String> {
    let (rule, files) = text.split_once(':').ok_or(USAGE)?;
    let rule = ChoiceRule::from_name(rule).ok_or(format!("unknown rule '{rule}'"))?;
    let model = Arc::new(read_model(files)?.with_home_suits());
    Ok(Way { model, rule })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 7 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let number = |i: usize| -> u64 { args[i].parse().expect(USAGE) };
    let (deals, seed, threads, out) = (number(0), number(1), number(2), &args[3]);
    let ending = ChoiceRule::from_name(&args[4]).expect("a choice rule as the ending");
    let names = &args[5..];
    let ways: Vec<Way> = names.iter().map(|n| way(n).expect("a way")).collect();
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads as usize)
        .build_global()
        .expect("the threads");
    let started = std::time::Instant::now();
    // Part by part, to show how far it is. The numbers are shown at the end
    // only: a run that stops when they look good would deceive.
    let mut rows: Vec<Row> = Vec::new();
    while (rows.len() as u64) < deals {
        let from = rows.len() as u64;
        let part: Vec<Row> = (from..(from + PART).min(deals))
            .into_par_iter()
            .map(|d| measure(&ways, ending, seed, d))
            .collect();
        rows.extend(part);
        let seconds = started.elapsed().as_secs_f64();
        eprintln!("{} of {deals} deals, {seconds:.0} s", rows.len());
    }
    let seconds = started.elapsed().as_secs_f64();
    let of = |row: &Row, way: usize, side: usize| -> f64 {
        let gain = match (way, side) {
            (0, _) => 0.0,
            (w, 2) => row.gain[w - 1].iter().sum(),
            (w, 0 | 1) => row.gain[w - 1][side],
            (w, _) => row.thirds[w - 1][side - 3],
        };
        gain / 4.0
    };
    let decisions: Vec<u32> = (0..2)
        .map(|s| rows.iter().map(|r| r.decisions[s]).sum())
        .collect();
    println!(
        "{deals} deals, seed {seed}, ending {}, {decisions:?} decisions, {seconds:.0} s; points per seat and deal",
        args[4]
    );
    let mut lines = Vec::new();
    for b in 1..ways.len() {
        let changed: Vec<u32> = (0..2)
            .map(|s| rows.iter().map(|r| r.changed[b - 1][s]).sum())
            .collect();
        for a in 0..b {
            for (side, name) in PARTS.iter().enumerate() {
                let i = interval(
                    &rows
                        .iter()
                        .map(|r| of(r, b, side) - of(r, a, side))
                        .collect::<Vec<_>>(),
                );
                println!(
                    "{} minus {}, {name}: {:+.3} ({:+.3} to {:+.3})",
                    names[b], names[a], i.mean, i.low, i.high
                );
                lines.push(json!({"way": names[b], "minus": names[a], "side": name, "mean": i.mean, "low": i.low, "high": i.high}));
            }
        }
        println!("  {} changes {changed:?} cards", names[b]);
        lines.push(json!({"way": names[b], "changed": changed}));
    }
    let file = json!({"deals": deals, "seed": seed, "ending": args[4], "ways": names, "decisions": decisions, "seconds": seconds, "lines": lines});
    std::fs::write(out, serde_json::to_string_pretty(&file).expect("json")).expect("the out file");
    ExitCode::SUCCESS
}
