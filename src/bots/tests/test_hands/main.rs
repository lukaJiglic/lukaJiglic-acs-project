//! Spec 033, criterion 8 (E4, D257): the fixed test hands in
//! `hands.txt`. Written from the criterion: at least 20 positions, each
//! with a source or a reason, each checked by playouts on at least 64
//! redraws that the named action is best by at least 2 points per deal.
//! Criterion 16's last part: the playout bot passes more of them than
//! `rule-v0`.

use std::collections::BTreeMap;

use tarok_bots::decision_loss::{Kind, action_values, paired_se};
use tarok_bots::search::{Budget, SearchBot};
use tarok_bots::team_cost::playout_value;
use tarok_bots::test_hands::{TestHand, build, load, parse};
use tarok_bots::{Bot, BotView, Key, Letter, RuleBot};
use tarok_engine::{Action, Game, Seat};

const HANDS: &str = include_str!("hands.txt");

/// Redraws per check with `rule-v0` finishing (criterion 8: at least 64).
/// 1,024: a smearing gain is about 3 card points, so fewer redraws leave
/// too much noise near the bar. `rule-v0` playouts are cheap.
const REDRAWS: usize = 1_024;

/// Redraws per check with the model finishing.
const MODEL_REDRAWS: usize = 128;

fn hands() -> Vec<TestHand> {
    let only = std::env::var("E4_ONLY").unwrap_or_default();
    load(HANDS)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .filter(|h| only.is_empty() || only.split(',').any(|id| id == h.id))
        .collect()
}

/// Redraws of a check: `base`, or more with `E4_REDRAWS` (by hand).
fn redraws(base: usize) -> usize {
    std::env::var("E4_REDRAWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(base)
        .max(base)
}

fn rule_finish(g: &Game, seat: Seat) -> f64 {
    playout_value(g, seat, &mut |_| Box::new(RuleBot::new()))
}

/// The stream of a hand's redraws: its id hashed (FNV-1a), so every hand
/// has its own.
fn stream(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    }) ^ 0xE4_0000
}

/// The named action's mean minus the best other legal action's mean, on
/// the same redraws; with every action's mean.
pub fn margin(
    h: &TestHand,
    redraws: usize,
    finish: &(dyn Fn(&Game, Seat) -> f64 + Sync),
) -> (f64, f64, Vec<(Action, f64)>) {
    let legal: Vec<Action> = h.game.legal_actions().iter().collect();
    let v = action_values(&h.game, h.seat, &legal, redraws, stream(&h.id), finish)
        .unwrap_or_else(|| panic!("{}: no redraws", h.id));
    let means: Vec<(Action, f64)> = legal
        .iter()
        .zip(&v.values)
        .map(|(a, x)| (*a, x.iter().sum::<f64>() / x.len() as f64))
        .collect();
    let named = means
        .iter()
        .find(|m| m.0 == h.best)
        .expect("named is legal")
        .1;
    let n = legal
        .iter()
        .position(|&a| a == h.best)
        .expect("named is legal");
    let o = (0..legal.len())
        .filter(|&i| i != n)
        .max_by(|&a, &b| means[a].1.total_cmp(&means[b].1))
        .expect("two legal actions");
    // The playout noise of the margin: the paired standard error.
    (named - means[o].1, paired_se(&v, n, o), means)
}

/// Criterion 8: at least 20 hands, every one with a source or a reason,
/// built into a game where the seat is to act and the named action is
/// legal; at least five kinds of position.
#[test]
fn c08_twenty_hands_or_more_each_with_its_reason() {
    let hands = hands();
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    for h in &hands {
        assert!(h.source.len() >= 20, "{}", h.id);
        assert_eq!(h.game.to_act(), Some(h.seat), "{}", h.id);
        assert!(h.game.legal_actions().contains(h.best), "{}", h.id);
        assert_eq!(Kind::of(h.game.phase()), Some(h.kind), "{}", h.id);
        *kinds.entry(h.kind.name()).or_default() += 1;
    }
    eprintln!("{} hands: {kinds:?}", hands.len());
    assert!(hands.len() >= 20, "{} hands", hands.len());
    assert!(kinds.len() >= 5, "{kinds:?}");
    let mut ids: Vec<&str> = hands.iter().map(|h| h.id.as_str()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), hands.len(), "ids must differ");
}

/// The builder refuses a hand without a reason, with an illegal action or
/// with a named action that is not legal.
#[test]
fn c08_the_builder_refuses_a_bad_hand() {
    let good = parse(HANDS).unwrap()[0].clone();
    assert!(build(&good).is_ok());
    let mut no_source = good.clone();
    no_source.source = String::new();
    assert!(build(&no_source).unwrap_err().contains("source"));
    let mut illegal = good.clone();
    illegal.actions.insert(0, "bid tri".into());
    assert!(build(&illegal).is_err());
    let mut short = good.clone();
    let seat = short.seat.unwrap();
    short.hands[seat].pop();
    assert!(build(&short).unwrap_err().contains("twelve"));
    // Twelve names, one card twice: eleven cards.
    let mut twice = good.clone();
    let first = twice.hands[seat][0].clone();
    twice.hands[seat][1] = first;
    assert!(build(&twice).unwrap_err().contains("twelve"));
    let mut not_legal = good.clone();
    not_legal.best = "play 0: XXI".into();
    assert!(build(&not_legal).is_err());
}

/// Criterion 8: each named action is best by at least 2 points per deal
/// on 1,024 redraws, the deal finished by `rule-v0` in all seats.
#[test]
fn c08_each_named_action_is_best_by_two_points_with_rule_v0_playouts() {
    let mut low = Vec::new();
    for h in hands() {
        let (m, se, means) = margin(&h, redraws(REDRAWS), &rule_finish);
        eprintln!("{} margin {m:+.2} (se {se:.2}): {means:?}", h.id);
        if m < 2.0 {
            low.push(format!("{} {m:+.2}", h.id));
        }
    }
    assert!(low.is_empty(), "named action not best by 2: {low:?}");
}

/// Criterion 8 with the model as finisher (`tarok-c2`, the release file):
/// the same check on 128 redraws. Slower; run by hand with --ignored.
#[test]
#[ignore]
fn c08_each_named_action_is_best_by_two_points_with_the_models_playouts() {
    use std::sync::Arc;
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/tarok-c2/model.safetensors"
    );
    let model = Arc::new(tarok_bots::Model::from_bytes(&std::fs::read(path).unwrap()).unwrap());
    use rayon::prelude::*;
    let finish = |g: &Game, s: Seat| tarok_bots::decision_loss::model_finish(&model, g, s);
    type Row = (String, f64, f64, Vec<(Action, f64)>);
    let results: Vec<Row> = hands()
        .par_iter()
        .map(|h| {
            let (m, se, means) = margin(h, redraws(MODEL_REDRAWS), &finish);
            (h.id.clone(), m, se, means)
        })
        .collect();
    let mut low = Vec::new();
    for (id, m, se, means) in results {
        eprintln!("{id} margin {m:+.2} (se {se:.2}): {means:?}");
        if m < 2.0 {
            low.push(format!("{id} {m:+.2}"));
        }
    }
    assert!(low.is_empty(), "named action not best by 2: {low:?}");
}

fn choice(bot: &mut dyn Bot, h: &TestHand) -> Action {
    let g = &h.game;
    bot.act(&BotView::new(
        g.public(),
        g.private(h.seat),
        g.legal_actions(),
    ))
    .action
}

/// Criterion 16: the playout bot (32 redraws, cap 8) passes more test hands
/// than `rule-v0`.
#[test]
fn c16_the_playout_bot_passes_more_hands_than_rule_v0() {
    let budget = Budget {
        redraws: 32,
        cap: 8,
    };
    let (mut search, mut rule) = (0, 0);
    for (i, h) in hands().iter().enumerate() {
        let key = Key {
            seed: 16,
            deal: i as u64,
            seat: h.seat.index() as u8,
            letter: Letter::B,
        };
        search += u32::from(choice(&mut SearchBot::new(budget, key), h) == h.best);
        rule += u32::from(choice(&mut RuleBot::new(), h) == h.best);
    }
    eprintln!("passes: playout bot {search}, rule-v0 {rule}");
    assert!(search > rule, "playout bot {search}, rule-v0 {rule}");
}
