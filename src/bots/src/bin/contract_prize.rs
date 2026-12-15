//! What the contracts a model never plays could be worth: at a seat's first
//! bid every legal bid is played out by `rule-v0` on redraws
//! (`tarok_bots::contract_prize`).
//!
//! Run (cmd, from `src\bots`, release build):
//!
//! ```text
//! target\release\contract_prize <model.safetensors> <label> <rules> <deals> <draws> <seed> <out.json> [<budget> <spots per bid> <draws>] [--spots <spots.jsonl>]
//! ```
//!
//! `<rules>`: as the arena's `--rules`, for example `S6=a` or `default`. The
//! last three arguments ask for the second look with the playout bot, for
//! example `search:16:6 400 8`. `--spots` also writes every spot's hand, the
//! model's bid and each bid's value on the two halves, one JSON line per spot
//! (spec 039, criterion 1).

use std::process::ExitCode;
use std::sync::Arc;

use tarok_bots::Model;
use tarok_bots::contract_prize::{SecondLook, report_of, spots_of};
use tarok_bots::new_action_value::ModelPlayer;
use tarok_bots::search::Budget;
use tarok_engine::Rules;

const USAGE: &str = "usage: contract_prize <model.safetensors> <label> <rules> <deals> <draws> <seed> <out.json> [<budget> <spots per bid> <draws>] [--spots <spots.jsonl>]";

fn second(args: &[String]) -> Option<SecondLook> {
    let [budget, per_bid, draws] = args else {
        return None;
    };
    Some(SecondLook {
        budget: Budget::from_name(budget)?,
        per_bid: per_bid.parse().ok()?,
        draws: draws.parse().ok()?,
    })
}

/// A preset by name, or a rule set as `Rules::parse` reads it.
fn rules_of(text: &str) -> Option<Rules> {
    Rules::preset(text).or_else(|| Rules::parse(text).ok())
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let spots_file = match args.iter().position(|a| a == "--spots") {
        Some(at) if at + 1 < args.len() => {
            let file = args.remove(at + 1);
            args.remove(at);
            Some(file)
        }
        Some(_) => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        None => None,
    };
    if args.len() != 7 && args.len() != 10 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let (path, label, out) = (&args[0], &args[1], &args[6]);
    let look = second(&args[7..]);
    let (Some(rules), Ok(deals), Ok(draws), Ok(seed)) = (
        rules_of(&args[2]),
        args[3].parse(),
        args[4].parse(),
        args[5].parse(),
    ) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if args.len() == 10 && look.is_none() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::from(1);
        }
    };
    let model = match Model::from_bytes(&bytes) {
        Ok(m) => Arc::new(m),
        Err(e) => {
            eprintln!("{e:?}");
            return ExitCode::from(1);
        }
    };
    let start = std::time::Instant::now();
    let player = ModelPlayer(model);
    let spots = spots_of(&player, rules, seed, deals, draws);
    if let Some(file) = spots_file {
        let text: String = spots.iter().map(|s| format!("{}\n", s.line())).collect();
        if let Err(e) = std::fs::write(&file, text) {
            eprintln!("{file}: {e}");
            return ExitCode::from(1);
        }
    }
    let f = report_of(&player, label, rules, seed, deals, draws, look, &spots);
    eprintln!(
        "{} spots in {:.0} s",
        f["spots"],
        start.elapsed().as_secs_f64()
    );
    if let Err(e) = std::fs::write(out, serde_json::to_string_pretty(&f).expect("json")) {
        eprintln!("{out}: {e}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
