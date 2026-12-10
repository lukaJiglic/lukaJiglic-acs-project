//! E7 of spec 033 (criteria 13 and 14): team play in a model's self-play
//! (all four seats the model, choice rule likely-before-play), with
//! `rule-v0` and random legal play measured in the same positions; who
//! leads the called suit; and the declarer side's card points against the
//! same deals played from the first card on by `rule-v0` in all seats.
//! Deals are played until `--deals` of them have a partner (tri, dve or
//! ena, the declarer not alone); the rest are left out.
//!
//! Run (cmd, from `src\bots`, release build):
//!
//! ```text
//! target\release\team_play --model ..\..\models\tarok-c2\model.safetensors --deals 2000 --seed 33801 --out results\eval\tarok-c2\team-play.json
//! ```

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::arena::{Maker, play_seating};
use tarok_bots::net::ChoiceRule;
use tarok_bots::team_play::{TeamTable, card_points_against_rule, has_partner};
use tarok_bots::{Model, NetMaker};
use tarok_engine::Game;

const USAGE: &str = "usage: team_play --model <file> --deals <n> --seed <n> --out <file.json>";

/// The first `want` deals with a partner, in deal order, and how many
/// deals that took.
fn games(maker: &dyn Maker, seed: u64, want: u64) -> (Vec<Game>, u64) {
    let mut out: Vec<(u64, Game)> = Vec::new();
    let mut next = 0u64;
    while (out.len() as u64) < want {
        let chunk: Vec<(u64, Game)> = (next..next + 500)
            .into_par_iter()
            .map(|d| {
                (
                    d,
                    play_seating(seed, d, 0, [maker, maker])
                        .expect("legal play")
                        .game,
                )
            })
            .collect();
        next += 500;
        out.extend(chunk.into_iter().filter(|(_, g)| has_partner(g)));
    }
    out.truncate(want as usize);
    let played = out.last().map_or(0, |(d, _)| d + 1);
    (out.into_iter().map(|(_, g)| g).collect(), played)
}

fn interval(v: &[f64]) -> Value {
    let n = v.len() as f64;
    if v.len() < 2 {
        return Value::Null;
    }
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    let se = sd / n.sqrt();
    json!({"n": v.len(), "mean": m, "low": m - 1.96 * se, "high": m + 1.96 * se})
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut deals, mut seed, mut out) = (None, None, None, None);
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => model = Some(PathBuf::from(v)),
            ("--deals", Some(v)) => deals = v.parse::<u64>().ok(),
            ("--seed", Some(v)) => seed = v.parse::<u64>().ok(),
            ("--out", Some(v)) => out = Some(PathBuf::from(v)),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let (Some(model), Some(deals), Some(seed), Some(out)) = (model, deals, seed, out) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let net = match std::fs::read(&model)
        .map_err(|e| e.to_string())
        .and_then(|b| Model::from_bytes(&b).map_err(|e| e.to_string()))
    {
        Ok(m) => NetMaker {
            model: Arc::new(m),
            name: format!("net:{}:likely-before-play", model.display()),
            rule: ChoiceRule::LikelyBeforePlay,
        },
        Err(e) => {
            eprintln!("{}: {e}", model.display());
            return ExitCode::from(2);
        }
    };
    let start = std::time::Instant::now();
    let (mine, played) = games(&net, seed, deals);
    let mut t = TeamTable::default();
    for g in &mine {
        t.add_game(g);
    }
    let pairs: Vec<(u8, u8)> = mine
        .par_iter()
        .filter_map(card_points_against_rule)
        .collect();
    let own: Vec<f64> = pairs.iter().map(|p| f64::from(p.0)).collect();
    let theirs: Vec<f64> = pairs.iter().map(|p| f64::from(p.1)).collect();
    let paired: Vec<f64> = pairs
        .iter()
        .map(|p| f64::from(p.0) - f64::from(p.1))
        .collect();
    let seconds = start.elapsed().as_secs_f64();
    let doc = json!({
        "model_self_play": t.to_json(&net.name, seed),
        "declarer_side_card_points": {
            "model": net.name,
            "seed": seed,
            "engine_version": tarok_engine::VERSION,
            "what": "the model's deal, and the same deal from the first card on with rule-v0 in all seats",
            "model_play": interval(&own),
            "rule_v0_play": interval(&theirs),
            "model_minus_rule_v0": interval(&paired),
        },
        "deals_with_a_partner": deals,
        "deals_played": played,
        "seconds": seconds,
    });
    println!(
        "E7: {deals} deals with a partner of {played} played, seed {seed}, engine {}, {seconds:.1} s",
        tarok_engine::VERSION
    );
    println!("\nWhen a teammate wins the trick so far (model's self-play):");
    println!(
        "{:<8} {:<16} {:<8} {:>6} {:>7} {:>8} {:>6} {:>9}",
        "chooser", "side", "public", "spots", "points", "highest", "choice", "overtake"
    );
    for row in doc["model_self_play"]["smearing"].as_array().unwrap() {
        let f = |k: &str, s: f64| {
            row[k]
                .as_f64()
                .map_or("n/a".into(), |x| format!("{:.2}", x * s))
        };
        println!(
            "{:<8} {:<16} {:<8} {:>6} {:>7} {:>7}% {:>6} {:>8}%",
            row["chooser"].as_str().unwrap(),
            row["side"].as_str().unwrap(),
            row["partner_public"],
            row["spots"],
            f("mean_points", 1.0),
            f("highest_share", 100.0),
            row["take_or_keep_spots"],
            f("overtake_share", 100.0)
        );
    }
    println!("\nLeads of the called suit (model's self-play), by leader and trick:");
    for row in doc["model_self_play"]["called_leads"].as_array().unwrap() {
        println!(
            "  {:<9} trick {:>2}: {}",
            row["leader"].as_str().unwrap(),
            row["trick"],
            row["count"]
        );
    }
    println!(
        "\nDeclarer side's card points: {}",
        doc["declarer_side_card_points"]
    );
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&out, serde_json::to_string_pretty(&doc).unwrap()) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(1);
    }
    println!("\nwritten: {}", out.display());
    ExitCode::SUCCESS
}
