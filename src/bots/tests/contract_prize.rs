//! The contract-prize tool (spec 039, draft): the cross-fitted pick does not
//! invent a gain out of noise, finds a planted one, and a seeded run repeats.

use std::sync::Arc;

use tarok_bots::Model;
use tarok_bots::contract_prize::{SecondLook, picks, report};
use tarok_bots::decision_loss::Values;
use tarok_bots::new_action_value::{ModelPlayer, switch_on};
use tarok_bots::search::Budget;
use tarok_engine::{Action, Contract};

const BIDS: [Action; 3] = [
    Action::Bid(Contract::Ena),
    Action::Bid(Contract::SoloTri),
    Action::Bid(Contract::Berac),
];

/// A small fixed generator: the values must not depend on a crate's version.
fn noise(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    ((*state >> 33) as f64 / (1u64 << 31) as f64 - 0.5) * 100.0
}

fn values(state: &mut u64, plus: f64) -> Values {
    Values {
        actions: BIDS.to_vec(),
        values: (0..3)
            .map(|a| {
                (0..32)
                    .map(|_| noise(state) + if a == 2 { plus } else { 0.0 })
                    .collect()
            })
            .collect(),
    }
}

#[test]
fn the_pick_invents_no_gain_out_of_noise() {
    let mut state = 39;
    let n = 4000;
    let total: f64 = (0..n)
        .map(|_| {
            let p = picks(&values(&mut state, 0.0), 0);
            (p[0].1 + p[1].1) / 2.0
        })
        .sum();
    // One spot's gain has a spread of about 7 points; the mean's is 0.11.
    assert!(
        (total / f64::from(n)).abs() < 0.45,
        "{}",
        total / f64::from(n)
    );
}

#[test]
fn a_planted_better_bid_is_picked_and_valued() {
    let mut state = 40;
    let mut total = 0.0;
    for _ in 0..1000 {
        let p = picks(&values(&mut state, 60.0), 0);
        assert_eq!(p[0].0, BIDS[2]);
        total += (p[0].1 + p[1].1) / 2.0;
    }
    assert!((total / 1000.0 - 60.0).abs() < 1.0, "{}", total / 1000.0);
}

#[test]
fn a_seeded_run_repeats_and_lists_the_switch_contracts() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/tarok-c2/model.safetensors"
    );
    let model =
        Arc::new(Model::from_bytes(&std::fs::read(path).expect("the model")).expect("a model"));
    let look = SecondLook {
        budget: Budget { redraws: 2, cap: 3 },
        per_bid: 3,
        draws: 2,
    };
    let run = || {
        report(
            &ModelPlayer(Arc::clone(&model)),
            "c2",
            switch_on(),
            3,
            48,
            4,
            Some(look),
        )
    };
    let a = run();
    assert_eq!(a, run());
    assert!(a["spots"].as_u64().expect("a count") > 20);
    let share: f64 = a["bids"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| r["picked"].as_f64().expect("a share"))
        .sum();
    assert!((share - 1.0).abs() < 1e-9, "{share}");
    let second = a["second_look"]["bids"].as_array().expect("rows");
    assert!(!second.is_empty());
    assert!(second.iter().all(|r| r["spots_played"].as_u64() <= Some(3)));
}
