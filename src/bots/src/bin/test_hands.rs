//! E4 (spec 033, criterion 9; D257): the pass rate of a model on the fixed
//! test hands, per kind of position. A hand is passed if the model's most
//! likely action is the named one. The same for `rule-v0` and for the
//! playout bot at the two budgets of G6 (criterion 16), and for the model
//! as the app's strongest step plays it (`app`: its search in card play,
//! `ChoiceRule::Agent`, and the called suit read as pik, specs 040, 044 and
//! 046). The hands are in
//! `tests/test_hands/hands.txt`; their check by playouts is the test
//! `tests/test_hands/main.rs`. `--choice` names another search for `app`,
//! such as `search`, the one before D384.
//!
//! Run (cmd, from `src\bots`, release build):
//!
//! ```text
//! target\release\test_hands --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --label tarok-c2 --out results\eval\tarok-c2\test-hands.json
//! ```

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::decision_loss::Kind;
use tarok_bots::net::{ChoiceRule, probabilities};
use tarok_bots::search::{Budget, SearchBot};
use tarok_bots::test_hands::{TestHand, load};
use tarok_bots::{Bot, BotView, Key, Letter, Model, NetBot, RuleBot};
use tarok_engine::encode::N_ACTIONS;
use tarok_engine::{Action, VERSION as ENGINE_VERSION};

const USAGE: &str = "usage: test_hands --model <file>[+<belief file>] --label <name> --out <file.json> [--hands <hands.txt>] [--choice <rule>]";

const BUDGETS: [Budget; 2] = [
    Budget {
        redraws: 32,
        cap: 8,
    },
    Budget {
        redraws: 128,
        cap: 8,
    },
];

fn view(h: &TestHand) -> BotView<'_> {
    let g = &h.game;
    BotView::new(g.public(), g.private(h.seat), g.legal_actions())
}

/// The seed of the playout bot's keys (spec 033, E4).
const SEED: u64 = 33_400;

fn key(i: usize, h: &TestHand) -> Key {
    Key {
        seed: SEED,
        deal: i as u64,
        seat: h.seat.index() as u8,
        letter: Letter::B,
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut label, mut out) = (None, None, None);
    let mut choice = ChoiceRule::AGENT;
    let mut hands_path = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/test_hands/hands.txt"
    ));
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => model = Some(PathBuf::from(v)),
            ("--label", Some(v)) => label = Some(v),
            ("--out", Some(v)) => out = Some(PathBuf::from(v)),
            ("--hands", Some(v)) => hands_path = PathBuf::from(v),
            ("--choice", Some(v)) if ChoiceRule::from_name(&v).is_some() => {
                choice = ChoiceRule::from_name(&v).expect("just read");
            }
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let (Some(model_path), Some(label), Some(out)) = (model, label, out) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    // `FILE+BELIEF` adds a belief network for the search of the app.
    let files = model_path.to_string_lossy().into_owned();
    let (file, belief) = match files.split_once('+') {
        Some((file, belief)) => (file, Some(belief)),
        None => (files.as_str(), None),
    };
    let bytes = |path: &str| std::fs::read(path).map_err(|e| e.to_string());
    let (net, in_app) = match bytes(file).and_then(|b| {
        let read = || Model::from_bytes(&b).map_err(|e| e.to_string());
        let (net, mut in_app) = (read()?, read()?);
        if let Some(belief) = belief {
            in_app = (in_app.with_belief(&bytes(belief)?)).map_err(|e| e.to_string())?;
        }
        Ok((net, in_app))
    }) {
        Ok((m, in_app)) => (Arc::new(m), Arc::new(in_app.with_home_suits())),
        Err(e) => {
            eprintln!("{}: {e}", model_path.display());
            return ExitCode::from(2);
        }
    };
    if choice == ChoiceRule::AGENT {
        choice = ChoiceRule::agent_of(&in_app);
    }
    let hands = match std::fs::read_to_string(&hands_path)
        .map_err(|e| e.to_string())
        .and_then(|t| load(&t))
    {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{}: {e}", hands_path.display());
            return ExitCode::from(2);
        }
    };
    let start = std::time::Instant::now();
    let rows: Vec<Value> = hands
        .par_iter()
        .enumerate()
        .map(|(i, h)| {
            let v = view(h);
            let mut bot =
                NetBot::with_rule(Arc::clone(&net), key(i, h), ChoiceRule::LikelyEverywhere);
            let model_choice = bot.act(&v).action;
            let outputs =
                NetBot::with_rule(Arc::clone(&net), key(i, h), ChoiceRule::LikelyEverywhere)
                    .outputs(&v)
                    .expect("the network reads the engine's encoding");
            let p_named = probabilities(&outputs[..N_ACTIONS], v.legal())
                .into_iter()
                .find(|(slot, _)| *slot == h.best.slot())
                .map_or(0.0, |x| x.1);
            let rule_choice = RuleBot::new().act(&v).action;
            let app_choice = NetBot::with_rule(Arc::clone(&in_app), key(i, h), choice)
                .act(&v)
                .action;
            let search: Vec<Action> = BUDGETS
                .iter()
                .map(|&b| SearchBot::new(b, key(i, h)).act(&v).action)
                .collect();
            json!({
                "id": h.id,
                "title": h.title,
                "kind": h.kind.name(),
                "named": format!("{:?}", h.best),
                "model": format!("{model_choice:?}"),
                "model_passes": model_choice == h.best,
                "model_probability_of_named": p_named,
                "app": format!("{app_choice:?}"),
                "app_passes": app_choice == h.best,
                "rule_v0": format!("{rule_choice:?}"),
                "rule_v0_passes": rule_choice == h.best,
                "search_32_8": format!("{:?}", search[0]),
                "search_32_8_passes": search[0] == h.best,
                "search_128_8": format!("{:?}", search[1]),
                "search_128_8_passes": search[1] == h.best,
            })
        })
        .collect();
    let seconds = start.elapsed().as_secs_f64();
    let mut by_kind: BTreeMap<&str, [u32; 6]> = BTreeMap::new();
    for r in &rows {
        let kind = Kind::ALL
            .iter()
            .find(|k| k.name() == r["kind"].as_str().unwrap_or(""))
            .map_or("?", |k| k.name());
        let e = by_kind.entry(kind).or_default();
        e[0] += 1;
        for (i, f) in [
            "model_passes",
            "rule_v0_passes",
            "search_32_8_passes",
            "search_128_8_passes",
            "app_passes",
        ]
        .iter()
        .enumerate()
        {
            e[i + 1] += u32::from(r[*f].as_bool().unwrap_or(false));
        }
    }
    let total = by_kind.values().fold([0u32; 6], |mut a, e| {
        for i in 0..6 {
            a[i] += e[i];
        }
        a
    });
    let kinds: Vec<Value> = by_kind
        .iter()
        .map(|(k, e)| json!({"kind": k, "hands": e[0], "model": e[1], "rule_v0": e[2], "search_32_8": e[3], "search_128_8": e[4], "app": e[5]}))
        .collect();
    let file = json!({
        "part": "E4, spec 033 criteria 8, 9 and 16",
        "model": model_path.display().to_string(),
        "model_label": label,
        "engine_version": ENGINE_VERSION,
        "bots_version": tarok_bots::VERSION,
        "hands_file": "src/bots/tests/test_hands/hands.txt",
        "seed": SEED,
        "app_choice": choice.name(),
        "pass": "the bot's choice is the named action; the model by its most likely action",
        "seconds": seconds,
        "total": {"hands": total[0], "model": total[1], "rule_v0": total[2], "search_32_8": total[3], "search_128_8": total[4], "app": total[5]},
        "kinds": kinds,
        "hands": rows,
    });
    if let Err(e) = std::fs::write(&out, serde_json::to_string_pretty(&file).expect("json")) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(1);
    }
    println!("{label}: {} hands, {seconds:.1} s", total[0]);
    println!(
        "  {:<20} {:>5} {:>6} {:>8} {:>10} {:>11} {:>4}",
        "kind", "hands", "model", "rule-v0", "search:32", "search:128", "app"
    );
    for (k, e) in by_kind.iter().chain(std::iter::once((&"all", &total))) {
        println!(
            "  {:<20} {:>5} {:>6} {:>8} {:>10} {:>11} {:>4}",
            k, e[0], e[1], e[2], e[3], e[4], e[5]
        );
    }
    ExitCode::SUCCESS
}
