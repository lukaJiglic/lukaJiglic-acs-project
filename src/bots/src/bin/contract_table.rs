//! E3 of spec 033 (criterion 7): the contract, claim and kontra table of a
//! model's self-play (all four seats the model, choice rule
//! likely-before-play) and of rule-v0's self-play, on the same deals, side
//! by side.
//!
//! Run (cmd, from `src\bots`, release build):
//!
//! ```text
//! target\release\contract_table --model ..\..\models\tarok-c2\model.safetensors --deals 10000 --seed 33701 --out results\eval\tarok-c2\contract-table.json
//! ```
//!
//! `--rules PRESET|SPEC` plays under other rules (spec 036, criterion 19;
//! default: the Default). The file names them.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::json;
use tarok_bots::arena::{Maker, play_seating_under, rules_arg, rules_json};
use tarok_bots::eval_tables::Table;
use tarok_bots::net::ChoiceRule;
use tarok_bots::{BotKind, Model, NetMaker};
use tarok_engine::Rules;

const USAGE: &str = "usage: contract_table --model <file> --deals <n> --seed <n> --out <file.json> [--rules PRESET|SPEC]";

fn table(maker: &dyn Maker, seed: u64, deals: u64, rules: Rules) -> Table {
    let games: Vec<_> = (0..deals)
        .into_par_iter()
        .map(|d| {
            play_seating_under(seed, d, 0, [maker, maker], rules)
                .expect("legal play")
                .game
        })
        .collect();
    let mut t = Table::default();
    for g in &games {
        t.add(g);
    }
    t
}

fn print(name_a: &str, a: &serde_json::Value, name_b: &str, b: &serde_json::Value) {
    let num = |v: &serde_json::Value, scale: f64, digits: usize| match v.as_f64() {
        Some(x) => format!("{:.*}", digits, x * scale),
        None => "n/a".to_string(),
    };
    println!("\nPer contract: share of deals %, declarer win rate %, declarer mean points");
    println!("{:<14} {:>28} | {:>28}", "", name_a, name_b);
    let names: std::collections::BTreeSet<String> = a["contracts"]
        .as_array()
        .unwrap()
        .iter()
        .chain(b["contracts"].as_array().unwrap())
        .map(|c| c["contract"].as_str().unwrap().to_string())
        .collect();
    let row = |v: &serde_json::Value, name: &str| -> String {
        v["contracts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["contract"] == name)
            .map_or("-".to_string(), |c| {
                format!(
                    "{:>8} {:>8} {:>10}",
                    num(&c["share"], 100.0, 2),
                    num(&c["declarer_win_rate"], 100.0, 1),
                    num(&c["declarer_mean_points"], 1.0, 1)
                )
            })
    };
    for name in &names {
        println!("{:<14} {:>28} | {:>28}", name, row(a, name), row(b, name));
    }
    println!("\nPer bonus and side: claims per 100 deals, success %");
    for (ca, cb) in a["claims"]
        .as_array()
        .unwrap()
        .iter()
        .zip(b["claims"].as_array().unwrap())
    {
        println!(
            "{:<12} {:<16} {:>8} {:>6} | {:>8} {:>6}",
            ca["bonus"].as_str().unwrap(),
            ca["side"].as_str().unwrap(),
            num(&ca["rate_per_deal"], 100.0, 2),
            num(&ca["success_rate"], 100.0, 1),
            num(&cb["rate_per_deal"], 100.0, 2),
            num(&cb["success_rate"], 100.0, 1)
        );
    }
    println!("\nPer kontra level: per 100 deals, success % of the side that said it");
    for (ka, kb) in a["kontras"]
        .as_array()
        .unwrap()
        .iter()
        .zip(b["kontras"].as_array().unwrap())
    {
        if ka["count"] == 0 && kb["count"] == 0 {
            continue;
        }
        println!(
            "{:<12} {:<7} {:>8} {:>6} | {:>8} {:>6}",
            ka["target"].as_str().unwrap(),
            ka["level"].as_str().unwrap(),
            num(&ka["rate_per_deal"], 100.0, 2),
            num(&ka["success_rate"], 100.0, 1),
            num(&kb["rate_per_deal"], 100.0, 2),
            num(&kb["success_rate"], 100.0, 1)
        );
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut deals, mut seed, mut out) = (None, None, None, None);
    let mut rules = Rules::DEFAULT;
    while let Some(flag) = args.next() {
        let value = args.next();
        match (flag.as_str(), value) {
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
    let bytes = match std::fs::read(&model) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}: {e}", model.display());
            return ExitCode::from(2);
        }
    };
    let net = match Model::from_bytes(&bytes) {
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
    let a = table(&net, seed, deals, rules).to_json(&net.name, seed);
    let b = table(&BotKind::RuleV0, seed, deals, rules).to_json("rule-v0", seed);
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "E3: self-play, {deals} deals, seed {seed}, engine {}, rules {} ({rules}), {seconds:.1} s",
        tarok_engine::VERSION,
        rules.preset_name()
    );
    print("model", &a, "rule-v0", &b);
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let doc = json!({ "model": a, "rule_v0": b, "rules": rules_json(rules), "seconds": seconds });
    if let Err(e) = std::fs::write(&out, serde_json::to_string_pretty(&doc).unwrap()) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(1);
    }
    println!("\nwritten: {}", out.display());
    ExitCode::SUCCESS
}
