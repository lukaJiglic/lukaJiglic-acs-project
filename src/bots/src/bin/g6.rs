//! G6 (spec 033, criterion 17; D251, D259): a model against the playout
//! bot at a fixed budget, in the arena's eight seatings. The model is A
//! with the choice rule `likely-before-play` (as E1); the playout bot is B.
//! The summary is the arena's, with a block `search`: the budget, the
//! decisions searched and forced, the redraws and playouts, and the time
//! per searched decision. No pass or fail (G6).
//!
//! Run (cmd, from `src\bots`, release build; half the cores, D232):
//!
//! ```text
//! set RAYON_NUM_THREADS=6
//! target\release\g6 --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --label tarok-c2 --budget search:32:8 --deals 1000 --seed 33601 --threads 6 --out results\eval\tarok-c2\g6-search-32-8
//! target\release\g6 --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --label tarok-c2 --budget search:128:8 --deals 1000 --seed 33602 --threads 6 --out results\eval\tarok-c2\g6-search-128-8
//! ```

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use serde_json::{Value, json};
use tarok_bots::arena;
use tarok_bots::net::ChoiceRule;
use tarok_bots::search::{Budget, SearchMaker};
use tarok_bots::{Model, NetMaker};

const USAGE: &str = "usage: g6 --model <file> --label <name> --budget search:<redraws>:<cap> --deals <n> --seed <n> --out <path> [--threads <n>] [--overwrite]";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut label, mut budget, mut deals, mut seed, mut out) =
        (None, None, None, None, None, None);
    let mut threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut overwrite = false;
    while let Some(flag) = args.next() {
        if flag == "--overwrite" {
            overwrite = true;
            continue;
        }
        match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => model = Some(PathBuf::from(v)),
            ("--label", Some(v)) => label = Some(v),
            ("--budget", Some(v)) => budget = Budget::from_name(&v),
            ("--deals", Some(v)) => deals = v.parse::<u64>().ok(),
            ("--seed", Some(v)) => seed = v.parse::<u64>().ok(),
            ("--out", Some(v)) => out = Some(PathBuf::from(v)),
            ("--threads", Some(v)) => match v.parse::<usize>() {
                Ok(n) => threads = n,
                Err(_) => {
                    eprintln!("{USAGE}");
                    return ExitCode::from(2);
                }
            },
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let (Some(model), Some(label), Some(budget), Some(deals), Some(seed), Some(out)) =
        (model, label, budget, deals, seed, out)
    else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let summary_path = PathBuf::from(format!("{}.json", out.display()));
    if summary_path.exists() && !overwrite {
        eprintln!("{} exists; pass --overwrite", summary_path.display());
        return ExitCode::from(1);
    }
    let net = match std::fs::read(&model)
        .map_err(|e| e.to_string())
        .and_then(|b| Model::from_bytes(&b).map_err(|e| e.to_string()))
    {
        Ok(m) => Arc::new(m),
        Err(e) => {
            eprintln!("{}: {e}", model.display());
            return ExitCode::from(2);
        }
    };
    let rule = ChoiceRule::LikelyBeforePlay;
    let a = NetMaker {
        model: net,
        name: format!("net:{}:{}", model.display(), rule.name()),
        rule,
    };
    let b = SearchMaker::new(budget);
    let t = match arena::run(&a, &b, seed, deals, threads) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let written = match t.write(&out, overwrite) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let s = &b.stats;
    let searched = s.searched.load(Ordering::Relaxed);
    let nanos = s.nanos.load(Ordering::Relaxed) as f64;
    let per_decision = nanos / 1e9 / searched.max(1) as f64;
    let mut summary: Value = match std::fs::read_to_string(&summary_path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
    {
        Some(v) => v,
        None => {
            eprintln!("cannot read back {}", summary_path.display());
            return ExitCode::from(1);
        }
    };
    summary["model_label"] = json!(label);
    summary["search"] = json!({
        "budget": {"redraws_per_action": budget.redraws, "cap_on_actions": budget.cap},
        "finisher": "rule-v0 in all four seats",
        "decisions_searched": searched,
        "decisions_forced": s.forced.load(Ordering::Relaxed),
        "fallbacks_without_a_redraw": s.fallbacks.load(Ordering::Relaxed),
        "redraws": s.redraws.load(Ordering::Relaxed),
        "playouts": s.playouts.load(Ordering::Relaxed),
        "seconds_per_searched_decision": per_decision,
        "note": "time per decision is wall time on one thread; threads ran in parallel",
    });
    if let Err(e) = std::fs::write(
        &summary_path,
        serde_json::to_string_pretty(&summary).expect("json"),
    ) {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    let st = t.statistics();
    println!(
        "{label} (A) against {} (B), {} deals x 8 seatings, seed {seed}, {threads} threads, {:.1} s",
        budget.name(),
        t.deals.len(),
        t.seconds
    );
    println!(
        "  h {:+.4} ({:+.4} to {:+.4}); points per deal {:+.2} ({:+.2} to {:+.2})",
        st.h.mean,
        st.h.low,
        st.h.high,
        st.h.mean * 50.0,
        st.h.low * 50.0,
        st.h.high * 50.0
    );
    println!(
        "  {searched} searched decisions, {:.4} s each; {} playouts; {} fallbacks",
        per_decision,
        s.playouts.load(Ordering::Relaxed),
        s.fallbacks.load(Ordering::Relaxed)
    );
    println!(
        "  records: {} exported, {} replay to the same entries",
        written.records_exported, written.records_replayed_equal
    );
    ExitCode::SUCCESS
}
