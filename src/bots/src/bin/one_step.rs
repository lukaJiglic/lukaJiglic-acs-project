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
//!
//! The rows are kept in `OUT.rows` while it runs. A stopped run goes on
//! there with the same command; the file goes when the results are written.

use std::io::Write;
use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::json;
use tarok_bots::arena::{interval, read_model};
use tarok_bots::net::ChoiceRule;
use tarok_bots::one_step::{Row, Way, measure, rows_left};

const USAGE: &str =
    "usage: one_step DEALS SEED THREADS OUT ENDING RULE:FILE[+MORE] RULE:FILE[+MORE] ...";
const PART: u64 = 250;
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

/// FNV-1a over files: another network or another program is another run.
fn files_hash<'a>(files: impl Iterator<Item = &'a str>) -> String {
    let bytes = files.flat_map(|f| std::fs::read(f).expect("a file to hash"));
    let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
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
    // Two programs on the same rows would mix them up. The lock ends with the
    // process.
    let lock = std::fs::File::create(format!("{out}.lock")).expect("the lock");
    if lock.try_lock().is_err() {
        eprintln!("{out}: another run writes it");
        return ExitCode::FAILURE;
    }
    let program = std::env::current_exe().expect("this program");
    let files = names.iter().filter_map(|n| n.split_once(':'));
    let hash = files_hash(
        files
            .flat_map(|(_, files)| files.split('+'))
            .chain(program.to_str()),
    );
    let head = json!([deals, seed, args[4], names, hash]).to_string();
    let kept = format!("{out}.rows");
    let read = match std::fs::read_to_string(&kept) {
        Ok(text) => rows_left(&text, &head),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.to_string()),
    };
    let mut rows: Vec<Row> = match read {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("{kept}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let lines = |rows: &[Row], from: u64| -> String {
        (rows.iter().zip(from..))
            .map(|(r, d)| r.to_line(d) + "\n")
            .collect()
    };
    // Written anew, without a line that was cut off.
    let part = format!("{kept}.part");
    std::fs::write(&part, format!("{head}\n{}", lines(&rows, 0))).expect("the rows");
    std::fs::rename(&part, &kept).expect("the rows");
    let mut file_of_rows =
        (std::fs::OpenOptions::new().append(true).open(&kept)).expect("the rows");
    let before = rows.len();
    if before > 0 {
        eprintln!("goes on after {before} deals");
    }
    while (rows.len() as u64) < deals {
        let from = rows.len() as u64;
        let part: Vec<Row> = (from..(from + PART).min(deals))
            .into_par_iter()
            .map(|d| measure(&ways, ending, seed, d))
            .collect();
        let text = lines(&part, from);
        file_of_rows.write_all(text.as_bytes()).expect("the rows");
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
        "{deals} deals, seed {seed}, ending {}, {decisions:?} decisions, {seconds:.0} s after deal {before}; points per seat and deal",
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
    let file = json!({"deals": deals, "seed": seed, "ending": args[4], "ways": names, "decisions": decisions, "seconds": seconds, "resumed_after": before, "lines": lines});
    std::fs::write(out, serde_json::to_string_pretty(&file).expect("json")).expect("the out file");
    drop(file_of_rows);
    std::fs::remove_file(&kept).expect("the rows");
    drop(lock);
    std::fs::remove_file(format!("{out}.lock")).expect("the lock");
    ExitCode::SUCCESS
}
