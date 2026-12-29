//! The scan for the seeds of docs/demo.md (spec 030, criterion 5), after a
//! change of the agent (docs/final-agent.md). It checks nothing. From
//! `src/app/engine-wasm` (cmd):
//!
//! ```text
//! cargo test --release --test demo_seeds play_seed -- --ignored --nocapture
//! cargo test --release --test demo_seeds coached_seed -- --ignored --nocapture
//! ```
//!
//! Cards are engine indices (0 is tarok I), bids are slots (4 is ena, 5 solo
//! tri).

use std::path::PathBuf;
use std::sync::Arc;

use tarok_bots::Model;
use tarok_engine::Rules;
use tarok_wasm::{Level, LoadedModel, Session, USER};

/// The seeds of docs/demo.md, play and coached. They are tried first: a seed
/// that still fits is the first line, one that no longer fits is not listed.
const TODAY: (u64, u64) = (92, 18);

fn model() -> Arc<Model> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../models/tarok-c6/model.safetensors");
    let bytes = std::fs::read(path).unwrap();
    Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
}

/// The session of a seed at the step "Težko", at the learner's first turn.
fn to_the_learner(model: &Arc<Model>, seed: u64) -> Session {
    let loaded = LoadedModel {
        model: Arc::clone(model),
        name: "tarok-c6".into(),
        sha256: "scan".into(),
    };
    let mut s = Session::new_under(seed, Level::Net, Some(loaded), 0, Rules::DEFAULT).unwrap();
    while s.table().to_act().is_some_and(|x| x != USER) {
        s.bot_step().unwrap();
    }
    s
}

/// For `#/igra?seme=N`: the agent bids with a share of 45 to 93 %, and the
/// learner who follows it is the declarer. For docs/demo.md take one with the
/// bid 4 (ena; the contract is printed as 3), some attribution rows and a win
/// for seat 0.
#[test]
#[ignore = "a scan for docs/demo.md, no check"]
fn play_seed() {
    let model = model();
    let mut found = 0;
    for seed in std::iter::once(TODAY.0).chain(1..=300) {
        let mut s = to_the_learner(&model, seed);
        let e = s.explain(&model).unwrap();
        if e.phase != "bidding" || e.choice == 0 {
            continue;
        }
        let pi = e.actions.iter().find(|a| a.slot == e.choice).unwrap().pi;
        if !(0.45..0.93).contains(&pi) {
            continue;
        }
        let why = s.why(&model, e.choice, None).unwrap();
        // Play the deal as the agent would.
        let mut mine = vec![(e.phase, e.choice, (pi * 100.0) as u32)];
        s.apply_user(e.choice).unwrap();
        let mut declarer = None;
        let mut contract = None;
        let mut open_play = 0;
        while let Some(x) = s.table().to_act() {
            if x != USER {
                s.bot_step().unwrap();
                continue;
            }
            let e = s.explain(&model).unwrap();
            declarer = e.declarer;
            contract = e.contract;
            if declarer != Some(USER.index() as u8) {
                break;
            }
            if e.phase != "play" {
                mine.push((
                    e.phase,
                    e.choice,
                    (e.actions.iter().find(|a| a.slot == e.choice).unwrap().pi * 100.0) as u32,
                ));
            } else if e.actions.len() > 1 {
                open_play += 1;
            }
            s.apply_user(e.choice).unwrap();
        }
        if declarer != Some(USER.index() as u8) {
            println!("seed {seed}: bid {} but declarer {:?}", e.choice, declarer);
            continue;
        }
        s.book();
        let row = s.rows().last();
        println!(
            "seed {seed}: contract {contract:?} decisions {mine:?} open play {open_play} attribution rows {:?} totals {:?} {}",
            why.attribution
                .iter()
                .map(|r| (r.card, ((r.with - r.without) * 100.0) as i32))
                .collect::<Vec<_>>(),
            s.totals(),
            row.is_some(),
        );
        found += 1;
        if found == 8 {
            break;
        }
    }
}

/// For `#/vodena-igra?seme=N`: the agent's bid is at least 13 points over a
/// pass (the coach stops from 9), and one changed card would make it pass.
#[test]
#[ignore = "a scan for docs/demo.md, no check"]
fn coached_seed() {
    let model = model();
    let mut found = 0;
    for seed in std::iter::once(TODAY.1).chain(1..=600) {
        let mut s = to_the_learner(&model, seed);
        let e = s.explain(&model).unwrap();
        if e.phase != "bidding" || e.choice == 0 {
            continue;
        }
        let Some(pass) = e.actions.iter().find(|a| a.slot == 0) else {
            continue;
        };
        let best = e.actions.iter().find(|a| a.slot == e.choice).unwrap();
        if best.q - pass.q < 13.0 {
            continue;
        }
        let why = s.why(&model, e.choice, Some(0)).unwrap();
        let Some(c) = why.counterfactual else {
            continue;
        };
        println!(
            "seed {seed}: choice {} pi {:.2} gap {:.0} pass pi {:.3} swap {} -> {}",
            e.choice,
            best.pi,
            best.q - pass.q,
            pass.pi,
            c.out,
            c.into
        );
        found += 1;
        if found == 5 {
            break;
        }
    }
}
