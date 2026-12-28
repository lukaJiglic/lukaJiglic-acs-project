//! The network that ends drawn deals (spec 045, criterion 4).

use std::path::Path;

use tarok_bots::finisher::{FEATURES, Finisher, features, rule_result};
use tarok_bots::rule_v0::RuleBot;
use tarok_bots::search::rule_playout;
use tarok_bots::{Bot, BotView};
use tarok_engine::{Deal, Game, Phase, Seat};

fn net() -> Finisher {
    Finisher::from_bytes(&read("net.safetensors")).unwrap()
}

fn read(name: &str) -> Vec<u8> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/open-value");
    std::fs::read(folder.join(name)).unwrap()
}

/// The positions of the card play of some deals of `rule-v0`.
fn positions(mut each: impl FnMut(&Game)) {
    for d in 0..60 {
        let mut game = Game::new(&Deal::from_seed(4_409_100 + d), Seat::ALL[(d % 4) as usize]);
        let mut bot = RuleBot::new();
        while let Some(seat) = game.to_act() {
            if game.phase() == Phase::Play {
                each(&game);
            }
            let v = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let action = bot.act(&v).action;
            game.apply(action).unwrap();
        }
    }
}

#[test]
fn rust_answers_as_pytorch_does() {
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&read("answers.json")).unwrap();
    let net = net();
    let numbers = |v: &serde_json::Value| -> Vec<f64> {
        (v.as_array().unwrap().iter())
            .map(|x| x.as_f64().unwrap())
            .collect()
    };
    for row in &rows {
        let on: Vec<u16> = numbers(&row["numbers"]).iter().map(|&x| x as u16).collect();
        let rule = numbers(&row["rule"]);
        let answer = net.answer(&on, std::array::from_fn(|i| rule[i] as f32));
        for (a, b) in answer.iter().zip(numbers(&row["answer"])) {
            assert!((f64::from(*a) - b).abs() < 0.01, "{a} {b}");
        }
    }
}

/// Every card is in one place; the numbers stay in their range and fit the
/// 72 places of the trainer.
#[test]
fn a_position_names_every_card_once() {
    let mut seen = 0;
    let mut on = Vec::new();
    positions(|game| {
        if game.public().contract().is_some_and(|c| !c.is_negative()) {
            features(game, &mut on);
            let mut cards: Vec<u16> = on.iter().filter(|&&x| x < 540).map(|x| x % 54).collect();
            cards.sort_unstable();
            cards.dedup();
            assert_eq!(cards.len(), on.iter().filter(|&&x| x < 540).count());
            assert!(cards.len() >= 48);
            assert!(on.len() <= 72 && on.iter().all(|&x| usize::from(x) < FEATURES));
            seen += 1;
        }
    });
    assert!(seen > 500);
}

/// Klop and berač stay with `rule-v0`; elsewhere the four results are the
/// playout's.
#[test]
fn the_network_answers_only_where_it_learned() {
    let net = net();
    let (mut with, mut without) = (0, 0);
    positions(|game| {
        let seat = game.to_act().unwrap();
        if game.public().contract().is_some_and(|c| !c.is_negative()) {
            assert!(net.value(game, seat).unwrap().is_finite());
            let at = tarok_bots::finisher::from_declarer(game, seat).unwrap();
            assert!((f64::from(rule_result(game)[at]) - rule_playout(game, seat)).abs() < 1e-3);
            with += 1;
        } else {
            assert_eq!(net.value(game, seat), None);
            without += 1;
        }
    });
    assert!(with > 0 && without > 0, "{with} {without}");
}

#[test]
fn a_wrong_file_is_refused() {
    let model =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c5/model.safetensors");
    assert!(Finisher::from_bytes(&std::fs::read(model).unwrap()).is_err());
}
