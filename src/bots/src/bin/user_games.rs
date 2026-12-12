//! E5 (spec 033, criterion 11; D258): E2's loss for every move in the
//! user's games. The input is the app's export ("Izvozi zapise iger" in
//! Settings). Two tables per kind: the agent's moves (the bot seats of
//! sessions at the level "net") and the user's own moves (seat 0, all
//! levels). The bot seats of the levels "rules" and "random" get tables of
//! their own, and so does the user per level. The loss of a move is that of the
//! recorded action among it and the model's most likely others, the deal
//! finished by the model in all four seats (`tarok_bots::user_games`).
//!
//! The model given should be the one the sessions of the level "net" were
//! played with (`models_in_sessions` in the output; the app plays
//! `tarok-c1` today). Run (cmd, from `src\bots`, release build; half the
//! cores, D232):
//!
//! ```text
//! set RAYON_NUM_THREADS=6
//! target\release\user_games --model ..\..\models\tarok-c1\model.safetensors --label tarok-c1 --records zapisi-iger.json --draws 16 --cap 8 --seed 33501 --out results\eval\tarok-c1\user-games.json
//! ```

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::Model;
use tarok_bots::decision_loss::{Kind, PositionLoss, kind_block, model_finish};
use tarok_bots::user_games::{measure_move, moves, read_export};
use tarok_engine::{Game, Seat, VERSION as ENGINE_VERSION};

const USAGE: &str = "usage: user_games --model <file> --label <name> --records <export.json> --draws <even n> --cap <n> --seed <n> --out <file.json>";

fn table(losses: &[&PositionLoss]) -> Value {
    let kinds: Vec<Value> = Kind::ALL
        .iter()
        .map(|&k| {
            let of: Vec<&PositionLoss> = losses.iter().copied().filter(|l| l.kind == k).collect();
            kind_block(k, &of)
        })
        .collect();
    json!({"positions": losses.len(), "kinds": kinds})
}

fn print(name: &str, t: &Value) {
    println!("{name}: {} moves", t["positions"]);
    for k in t["kinds"].as_array().cloned().unwrap_or_default() {
        println!(
            "  {:<20} n {:>4}  loss {:>6.2}  cross {:>6.2}  over 5: {:>5.1}%",
            k["kind"].as_str().unwrap_or(""),
            k["positions"],
            k["loss"]["mean"].as_f64().unwrap_or(f64::NAN),
            k["loss_cross_fitted"]["mean"].as_f64().unwrap_or(f64::NAN),
            100.0 * k["share_over_5"].as_f64().unwrap_or(f64::NAN),
        );
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut label, mut records, mut draws, mut cap, mut seed, mut out) =
        (None, None, None, None, None, None, None);
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => model = Some(PathBuf::from(v)),
            ("--label", Some(v)) => label = Some(v),
            ("--records", Some(v)) => records = Some(PathBuf::from(v)),
            ("--draws", Some(v)) => {
                draws = v.parse::<usize>().ok().filter(|d| d % 2 == 0 && *d >= 2)
            }
            ("--cap", Some(v)) => cap = v.parse::<usize>().ok().filter(|c| *c >= 2),
            ("--seed", Some(v)) => seed = v.parse::<u64>().ok(),
            ("--out", Some(v)) => out = Some(PathBuf::from(v)),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let (
        Some(model_path),
        Some(label),
        Some(records),
        Some(draws),
        Some(cap),
        Some(seed),
        Some(out),
    ) = (model, label, records, draws, cap, seed, out)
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
    let read = match std::fs::read_to_string(&records)
        .map_err(|e| e.to_string())
        .and_then(|t| read_export(&t))
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{}: {e}", records.display());
            return ExitCode::from(2);
        }
    };
    for s in &read.skipped {
        eprintln!("left out: {s}");
    }
    let start = Instant::now();
    let all = moves(&read.deals);
    let total = all.len();
    eprintln!(
        "{} sessions, {} finished deals, {total} moves",
        read.sessions,
        read.deals.len()
    );
    let done = AtomicUsize::new(0);
    let finish = |g: &Game, s: Seat| model_finish(&model, g, s);
    let results: Vec<(String, bool, Option<PositionLoss>)> = all
        .par_iter()
        .enumerate()
        .map(|(i, m)| {
            let stream = seed ^ (0xE5 << 56) ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let r = measure_move(&model, m, draws, cap, stream, &finish);
            let n = done.fetch_add(1, Ordering::Relaxed) + 1;
            if n.is_multiple_of(50) || n == total {
                let t = start.elapsed().as_secs_f64();
                eprintln!(
                    "{n}/{total} moves, {t:.0} s, about {:.0} s left",
                    t / n as f64 * (total - n) as f64
                );
            }
            (m.player(), m.user, r)
        })
        .collect();
    let failed = results.iter().filter(|r| r.2.is_none()).count();
    let pick = |player: &str| -> Vec<&PositionLoss> {
        results
            .iter()
            .filter(|r| r.0 == player)
            .filter_map(|r| r.2.as_ref())
            .collect()
    };
    let agent = table(&pick("agent"));
    let user = table(&pick("user"));
    let mut level_names: Vec<&str> = read.deals.iter().map(|d| d.level.as_str()).collect();
    level_names.sort();
    level_names.dedup();
    let other_bots: serde_json::Map<String, Value> = level_names
        .iter()
        .filter(|&&l| l != "net")
        .map(|l| (format!("{l} bots"), table(&pick(&format!("{l} bots")))))
        .collect();
    let user_by_level: serde_json::Map<String, Value> = level_names
        .iter()
        .map(|&l| {
            let of: Vec<&PositionLoss> = all
                .iter()
                .zip(&results)
                .filter(|(m, r)| r.1 && m.level == l)
                .filter_map(|(_, r)| r.2.as_ref())
                .collect();
            (l.to_string(), table(&of))
        })
        .collect();
    // Who played the level "net": the model and temperature per session.
    let mut models: Vec<Value> = Vec::new();
    for d in &read.deals {
        let v = json!({"session": d.session, "level": d.level, "model": d.model, "temperature_hundredths": d.temperature});
        if !models.contains(&v) {
            models.push(v);
        }
    }
    let deal_ids: Vec<Value> = read
        .deals
        .iter()
        .map(|d| json!({"id": d.id, "session": d.session, "deal": d.deal, "level": d.level, "engine_version": d.engine_version}))
        .collect();
    let seconds = start.elapsed().as_secs_f64();
    let levels: std::collections::BTreeMap<&str, usize> =
        read.deals.iter().fold(Default::default(), |mut m, d| {
            *m.entry(d.level.as_str()).or_default() += 1;
            m
        });
    let file = json!({
        "part": "E5, spec 033 criterion 11",
        "records": records.display().to_string(),
        "model": model_path.display().to_string(),
        "model_label": label,
        "seed": seed,
        "engine_version": ENGINE_VERSION,
        "bots_version": tarok_bots::VERSION,
        "redraws_per_action": draws,
        "cap_on_actions": cap,
        "sessions": read.sessions,
        "deals": read.deals.len(),
        "deals_by_level": levels,
        "models_in_sessions": models,
        "deal_ids": deal_ids,
        "unfinished_deals_without_a_record": read.unfinished,
        "left_out": read.skipped,
        "moves_without_enough_redraws": failed,
        "chosen": "the recorded action",
        "candidates": "the recorded action and the model's most likely others",
        "finisher": "the model in all four seats, most likely action",
        "unit": "the seat's paper reward x 50: points per deal, E1's unit",
        "seconds": seconds,
        "agent": agent,
        "user": user,
        "other_bots": other_bots,
        "user_by_level": user_by_level,
    });
    if let Err(e) = std::fs::write(&out, serde_json::to_string_pretty(&file).expect("json")) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(1);
    }
    println!(
        "{label}: {} deals, {total} moves in {seconds:.0} s; {failed} without enough redraws",
        read.deals.len()
    );
    print("the agent (bot seats at the level net)", &file["agent"]);
    print("the user (seat 0, all levels)", &file["user"]);
    for (name, t) in file["other_bots"].as_object().cloned().unwrap_or_default() {
        print(&name, &t);
    }
    ExitCode::SUCCESS
}
