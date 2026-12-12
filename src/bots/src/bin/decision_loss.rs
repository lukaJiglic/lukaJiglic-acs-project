//! E2 (spec 033, criteria 5 and 6; D256): the loss of the model's
//! decisions per kind. Positions come from the model's self-play (all four
//! seats the model, choice rule likely-before-play, as E1), one per deal
//! and kind, seed fixed. At each the hidden cards are redrawn `--draws`
//! times; the chosen action (the model's most likely) and the most likely
//! others, at most `--cap`, are played on the same redraws and the deal
//! finished by the model in all seats by its most likely choice
//! (`tarok_bots::decision_loss`).
//!
//! Run (cmd, from `src\bots`, release build; half the cores, D232). A
//! timing sample first:
//!
//! ```text
//! set RAYON_NUM_THREADS=6
//! target\release\decision_loss --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --label tarok-c2 --per-kind 5 --draws 16 --cap 8 --seed 33201 --out results\eval\tarok-c2\decision-loss-timing.json
//! target\release\decision_loss --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --label tarok-c2 --per-kind 500 --draws 16 --cap 8 --seed 33201 --out results\eval\tarok-c2\decision-loss.json
//! ```

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::arena::play_seating;
use tarok_bots::decision_loss::{
    Kind, PositionLoss, candidates, kind_block, measure, model_choice, model_finish,
    sample_positions,
};
use tarok_bots::net::ChoiceRule;
use tarok_bots::{Model, NetMaker};
use tarok_engine::{Game, VERSION as ENGINE_VERSION};

const USAGE: &str = "usage: decision_loss --model <file> --label <name> --per-kind <n> --draws <even n> --cap <n> --seed <n> --out <file.json> [--deals <max self-play deals, default 4000>]";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut label, mut per_kind, mut draws, mut cap, mut seed, mut out) =
        (None, None, None, None, None, None, None);
    let mut max_deals = 4_000u64;
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => model = Some(PathBuf::from(v)),
            ("--label", Some(v)) => label = Some(v),
            ("--per-kind", Some(v)) => per_kind = v.parse::<usize>().ok(),
            ("--draws", Some(v)) => {
                draws = v.parse::<usize>().ok().filter(|d| d % 2 == 0 && *d >= 2)
            }
            ("--cap", Some(v)) => cap = v.parse::<usize>().ok().filter(|c| *c >= 2),
            ("--seed", Some(v)) => seed = v.parse::<u64>().ok(),
            ("--out", Some(v)) => out = Some(PathBuf::from(v)),
            ("--deals", Some(v)) => match v.parse() {
                Ok(n) => max_deals = n,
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
    let (
        Some(model_path),
        Some(label),
        Some(per_kind),
        Some(draws),
        Some(cap),
        Some(seed),
        Some(out),
    ) = (model, label, per_kind, draws, cap, seed, out)
    else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let model = match std::fs::read(&model_path)
        .map_err(|e| e.to_string())
        .and_then(|b| Model::from_bytes(&b).map_err(|e| e.to_string()))
    {
        Ok(m) => Arc::new(m),
        Err(e) => {
            eprintln!("{}: {e}", model_path.display());
            return ExitCode::from(2);
        }
    };
    let start = Instant::now();
    // Self-play in batches until every kind has its positions.
    let maker = NetMaker {
        model: Arc::clone(&model),
        name: "self".into(),
        rule: ChoiceRule::LikelyBeforePlay,
    };
    let mut games: Vec<(u64, Game)> = Vec::new();
    let mut positions = Vec::new();
    let batch = (per_kind as u64 * 2).clamp(50, 1_000);
    while (games.len() as u64) < max_deals {
        let from = games.len() as u64;
        let to = (from + batch).min(max_deals);
        let mut more: Vec<(u64, Game)> = (from..to)
            .into_par_iter()
            .map(|d| {
                (
                    d,
                    play_seating(seed, d, 0, [&maker, &maker])
                        .expect("legal play")
                        .game,
                )
            })
            .collect();
        more.sort_by_key(|g| g.0);
        games.extend(more);
        positions = sample_positions(&games, per_kind, seed);
        let full = Kind::ALL
            .iter()
            .all(|k| positions.iter().filter(|p| p.kind == *k).count() >= per_kind);
        if full {
            break;
        }
    }
    let self_play_seconds = start.elapsed().as_secs_f64();
    eprintln!(
        "{} positions from {} deals of self-play in {self_play_seconds:.0} s",
        positions.len(),
        games.len()
    );
    let done = AtomicUsize::new(0);
    let total = positions.len();
    let measure_start = Instant::now();
    let finish = |g: &Game, s: tarok_engine::Seat| model_finish(&model, g, s);
    let results: Vec<Option<PositionLoss>> = positions
        .par_iter()
        .enumerate()
        .map(|(i, p)| {
            let (chosen, policy) = model_choice(&model, p);
            let actions = candidates(chosen, &policy, cap);
            let stream = seed ^ (0xE2 << 56) ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let r = measure(p, chosen, &actions, draws, stream, &finish);
            let n = done.fetch_add(1, Ordering::Relaxed) + 1;
            if n.is_multiple_of(50) || n == total {
                let t = measure_start.elapsed().as_secs_f64();
                eprintln!(
                    "{n}/{total} positions, {t:.0} s, about {:.0} s left",
                    t / n as f64 * (total - n) as f64
                );
            }
            r
        })
        .collect();
    let failed = results.iter().filter(|r| r.is_none()).count();
    let losses: Vec<PositionLoss> = results.into_iter().flatten().collect();
    let seconds = start.elapsed().as_secs_f64();
    let kinds: Vec<Value> = Kind::ALL
        .iter()
        .map(|&k| {
            let of: Vec<&PositionLoss> = losses.iter().filter(|l| l.kind == k).collect();
            kind_block(k, &of)
        })
        .collect();
    let file = json!({
        "part": "E2, spec 033 criteria 5 and 6",
        "model": model_path.display().to_string(),
        "model_label": label,
        "seed": seed,
        "engine_version": ENGINE_VERSION,
        "bots_version": tarok_bots::VERSION,
        "per_kind": per_kind,
        "redraws_per_action": draws,
        "cap_on_actions": cap,
        "self_play": {"deals": games.len(), "choice_rule": "likely-before-play", "seconds": self_play_seconds},
        "chosen": "the model's most likely action in the true view",
        "finisher": "the model in all four seats, most likely action",
        "unit": "the seat's paper reward x 50: points per deal, E1's unit",
        "loss": "best mean minus chosen mean on all redraws (reading 2), never below zero; biased up by picking the best on the same redraws",
        "loss_cross_fitted": "best picked on one half of the redraws, measured on the other, both ways averaged; biased down",
        "noise": "standard error of best minus chosen over the redraws",
        "positions_without_enough_redraws": failed,
        "seconds": seconds,
        "kinds": kinds,
    });
    if let Err(e) = std::fs::write(&out, serde_json::to_string_pretty(&file).expect("json")) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(1);
    }
    println!(
        "{label}: {} positions in {seconds:.0} s; {failed} without enough redraws",
        losses.len()
    );
    for k in &file["kinds"].as_array().cloned().unwrap_or_default() {
        println!(
            "  {:<20} n {:>4}  loss {:>6.2}  cross {:>6.2}  over 5: {:>5.1}%  chosen best {:>5.1}%",
            k["kind"].as_str().unwrap_or(""),
            k["positions"],
            k["loss"]["mean"].as_f64().unwrap_or(f64::NAN),
            k["loss_cross_fitted"]["mean"].as_f64().unwrap_or(f64::NAN),
            100.0 * k["share_over_5"].as_f64().unwrap_or(f64::NAN),
            100.0 * k["share_chosen_is_best"].as_f64().unwrap_or(f64::NAN),
        );
    }
    ExitCode::SUCCESS
}
