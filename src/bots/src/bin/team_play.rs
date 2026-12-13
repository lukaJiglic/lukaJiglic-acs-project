//! E7 of spec 033 (criteria 13 and 14): team play in a model's self-play
//! (all four seats the model, choice rule likely-before-play), with
//! `rule-v0` and random legal play measured in the same positions; who
//! leads the called suit; and the declarer side's card points and results
//! against the same deals played from the first card on by `rule-v0` in all
//! seats. Teams in every contract with a declarer (D262), in three groups:
//! with a partner, declarer alone, berač. Deals are played until `--deals`
//! of them have a partner; every other deal with a declarer played on the
//! way is kept too. Klop is left out.
//!
//! Run (cmd, from `src\bots`, release build):
//!
//! ```text
//! target\release\team_play --model ..\..\models\tarok-c2\model.safetensors --deals 2000 --seed 33801 --out results\eval\tarok-c2\team-play.json
//! ```
//!
//! `--rules PRESET|SPEC` plays under other rules (spec 036, criterion 19;
//! default: the Default). The file names them.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::arena::{Maker, play_seating_under, rules_arg, rules_json};
use tarok_bots::net::ChoiceRule;
use tarok_bots::team_play::{Group, Outcome, TeamTable, against_rule, group, has_partner};
use tarok_bots::{Model, NetMaker};
use tarok_engine::{Game, Rules};

const USAGE: &str = "usage: team_play --model <file> --deals <n> --seed <n> --out <file.json> [--rules PRESET|SPEC]";

/// The deals with a declarer up to the `want`-th with a partner, in deal
/// order, and how many deals that took.
fn games(maker: &dyn Maker, seed: u64, want: u64, rules: Rules) -> (Vec<Game>, u64) {
    let mut out: Vec<(u64, Game)> = Vec::new();
    let mut next = 0u64;
    while (out.iter().filter(|(_, g)| has_partner(g)).count() as u64) < want {
        let chunk: Vec<(u64, Game)> = (next..next + 500)
            .into_par_iter()
            .map(|d| {
                (
                    d,
                    play_seating_under(seed, d, 0, [maker, maker], rules)
                        .expect("legal play")
                        .game,
                )
            })
            .collect();
        next += 500;
        out.extend(chunk.into_iter().filter(|(_, g)| group(g).is_some()));
    }
    // Cut after the `want`-th deal with a partner.
    let mut partners = 0;
    let cut = out
        .iter()
        .position(|(_, g)| {
            partners += u64::from(has_partner(g));
            partners == want
        })
        .map_or(out.len(), |i| i + 1);
    out.truncate(cut);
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
    let mut rules = Rules::DEFAULT;
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => model = Some(PathBuf::from(v)),
            ("--deals", Some(v)) => deals = v.parse::<u64>().ok(),
            ("--seed", Some(v)) => seed = v.parse::<u64>().ok(),
            ("--out", Some(v)) => out = Some(PathBuf::from(v)),
            ("--rules", Some(v)) => match rules_arg(&v) {
                Ok(r) => rules = r,
                Err(e) => {
                    eprintln!("--rules: {e}\n{USAGE}");
                    return ExitCode::from(2);
                }
            },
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
    let (mine, played) = games(&net, seed, deals, rules);
    let mut t = TeamTable::default();
    for g in &mine {
        t.add_game(g);
    }
    let outcomes: Vec<Outcome> = mine.par_iter().filter_map(against_rule).collect();
    let by_group: Vec<Value> = Group::ALL
        .iter()
        .map(|&g| {
            let o: Vec<&Outcome> = outcomes.iter().filter(|o| o.group == g).collect();
            let pts = |f: fn(&Outcome) -> f64| interval(&o.iter().map(|x| f(x)).collect::<Vec<_>>());
            // Card points only where they decide the game.
            let cp: Vec<(u8, u8)> = o.iter().filter_map(|x| x.points).collect();
            let cps = |f: fn(&(u8, u8)) -> f64| interval(&cp.iter().map(f).collect::<Vec<_>>());
            json!({
                "group": g.name(),
                "deals": o.len(),
                "deals_decided_by_card_points": cp.len(),
                "card_points_model_play": cps(|x| f64::from(x.0)),
                "card_points_rule_v0_play": cps(|x| f64::from(x.1)),
                "card_points_model_minus_rule_v0": cps(|x| f64::from(x.0) - f64::from(x.1)),
                "declarer_won_model_play": pts(|x| f64::from(u8::from(x.won.0))),
                "declarer_won_rule_v0_play": pts(|x| f64::from(u8::from(x.won.1))),
                "declarer_won_model_minus_rule_v0": pts(|x| f64::from(u8::from(x.won.0)) - f64::from(u8::from(x.won.1))),
            })
        })
        .collect();
    let seconds = start.elapsed().as_secs_f64();
    let doc = json!({
        "rules": rules_json(rules),
        "model_self_play": t.to_json(&net.name, seed),
        "against_rule_v0_play": {
            "model": net.name,
            "seed": seed,
            "engine_version": tarok_engine::VERSION,
            "rules": rules_json(rules),
            "what": "the model's deal, and the same deal from the first card on with rule-v0 in all seats; card points only in the deals they decide (not valat, barvni valat, berac)",
            "by_group": by_group,
        },
        "deals_with_a_partner": t.deals[Group::Partner as usize],
        "deals_with_a_declarer": mine.len(),
        "deals_played": played,
        "seconds": seconds,
    });
    println!(
        "E7: {} deals with a declarer ({} with a partner) of {played} played, seed {seed}, engine {}, {seconds:.1} s",
        mine.len(),
        t.deals[Group::Partner as usize],
        tarok_engine::VERSION
    );
    println!("\nWhen a teammate wins the trick so far (model's self-play):");
    println!(
        "{:<8} {:<15} {:<16} {:<8} {:>6} {:>7} {:>8} {:>6} {:>9}",
        "chooser", "group", "side", "public", "spots", "points", "highest", "choice", "overtake"
    );
    for row in doc["model_self_play"]["smearing"].as_array().unwrap() {
        let f = |k: &str, s: f64| {
            row[k]
                .as_f64()
                .map_or("n/a".into(), |x| format!("{:.2}", x * s))
        };
        println!(
            "{:<8} {:<15} {:<16} {:<8} {:>6} {:>7} {:>7}% {:>6} {:>8}%",
            row["chooser"].as_str().unwrap(),
            row["group"].as_str().unwrap(),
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
    println!("\nAgainst the same deals played out by rule-v0 (model minus rule-v0):");
    for row in doc["against_rule_v0_play"]["by_group"].as_array().unwrap() {
        let m = |k: &str, s: f64| {
            let v = &row[k];
            v["mean"].as_f64().map_or("n/a".into(), |x| {
                format!(
                    "{:+.2} ({:+.2} to {:+.2})",
                    x * s,
                    v["low"].as_f64().unwrap() * s,
                    v["high"].as_f64().unwrap() * s
                )
            })
        };
        println!(
            "  {:<15} {:>5} deals: card points {} (in {} deals they decide), declarer won {} points of 100",
            row["group"].as_str().unwrap(),
            row["deals"],
            m("card_points_model_minus_rule_v0", 1.0),
            row["deals_decided_by_card_points"],
            m("declarer_won_model_minus_rule_v0", 100.0)
        );
    }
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
