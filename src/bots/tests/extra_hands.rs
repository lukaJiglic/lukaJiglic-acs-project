//! Spec 037 part 1, criterion 9 (E4, open point E): six fixed test hands
//! per new contract in `test_hands/extra.txt`. Odprti berač: three hands
//! that win against best defence and three berač hands that lose with the
//! hand open. The raise: three hands of sure winners and three solo hands
//! that miss. Each is checked by playouts: the named action beats every
//! other legal action by at least 2 points per deal.

use tarok_bots::decision_loss::{action_values, paired_se};
use tarok_bots::rule_v0::is_sure_odprti_berac;
use tarok_bots::search::{Budget, SearchBot};
use tarok_bots::team_cost::playout_value;
use tarok_bots::test_hands::{TestHand, load};
use tarok_bots::{Bot, Key, Letter, RuleBot};
use tarok_engine::{Action, Contract, Game, Seat};

/// A hand's id, margin, its standard error and every action's mean.
type Row = (String, f64, f64, Vec<(Action, f64)>);

const HANDS: &str = include_str!("test_hands/extra.txt");

fn hands() -> Vec<TestHand> {
    let only = std::env::var("E4_ONLY").unwrap_or_default();
    load(HANDS)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .filter(|h| only.is_empty() || only.split(',').any(|id| id == h.id))
        .collect()
}

fn stream(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    }) ^ 0xE4_0037
}

/// The named action's mean minus the best other legal action's mean, on
/// the same redraws, with its paired standard error and every mean.
fn margin(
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
    let n = legal
        .iter()
        .position(|&a| a == h.best)
        .expect("named is legal");
    let o = (0..legal.len())
        .filter(|&i| i != n)
        .max_by(|&a, &b| means[a].1.total_cmp(&means[b].1))
        .expect("two legal actions");
    (means[n].1 - means[o].1, paired_se(&v, n, o), means)
}

#[test]
fn c9_six_hands_per_contract_each_with_its_reason() {
    let hands = hands();
    let count = |best: &[Action]| hands.iter().filter(|h| best.contains(&h.best)).count();
    let odprti = Action::Bid(Contract::OdprtiBerac);
    let berac = Action::Bid(Contract::Berac);
    assert_eq!(count(&[odprti]), 3);
    assert_eq!(count(&[berac]), 3);
    assert_eq!(count(&[Action::BarvniValat]), 3);
    assert_eq!(count(&[Action::Done]), 3);
    for h in &hands {
        assert!(h.source.len() >= 20, "{}", h.id);
        assert!(h.game.public().rules().extra_contracts, "{}", h.id);
        assert_eq!(h.game.to_act(), Some(h.seat), "{}", h.id);
        assert!(h.game.legal_actions().contains(h.best), "{}", h.id);
        // Each position offers the new action, named or not.
        let offered = if h.best == odprti || h.best == berac {
            odprti
        } else {
            Action::BarvniValat
        };
        assert!(h.game.legal_actions().contains(offered), "{}", h.id);
        // A hand that wins odprti berač is sure by line 35's own test.
        let hand = h.game.private(h.seat).hand();
        assert_eq!(is_sure_odprti_berac(hand), h.best == odprti, "{}", h.id);
    }
}

#[test]
fn c9_the_named_actions_but_b2_are_best_by_two_points_with_rule_v0_playouts() {
    let finish = |g: &Game, s: Seat| playout_value(g, s, &mut |_| Box::new(RuleBot::new()));
    let mut low = Vec::new();
    // B2 needs a defence that sets its trap: the playout bot's check below.
    for h in hands().into_iter().filter(|h| h.id != "B2") {
        let (m, se, means) = margin(&h, 1_024, &finish);
        eprintln!("{} margin {m:+.2} (se {se:.2}): {means:?}", h.id);
        if m < 2.0 {
            low.push(format!("{} {m:+.2}", h.id));
        }
    }
    assert!(low.is_empty(), "named action not best by 2: {low:?}");
}

/// The check of criterion 9: the playout bot of D251 (32 redraws, cap 8)
/// in the three other seats, rule-v0 in the hand's seat, on 64 redraws.
/// Slow; run by hand with --ignored.
#[test]
#[ignore = "the playout bot in three seats; run by hand with --ignored --nocapture"]
fn c9_each_named_action_is_best_with_the_playout_bot_defending() {
    use rayon::prelude::*;
    let budget = Budget {
        redraws: 32,
        cap: 8,
    };
    let results: Vec<Row> = hands()
        .par_iter()
        .map(|h| {
            let me = h.seat;
            let finish = |g: &Game, s: Seat| {
                let mut n = 0u64;
                playout_value(g, s, &mut |seat| -> Box<dyn Bot> {
                    n += 1;
                    if seat == me {
                        Box::new(RuleBot::new())
                    } else {
                        Box::new(SearchBot::new(
                            budget,
                            Key {
                                seed: 37_009,
                                deal: n,
                                seat: seat.index() as u8,
                                letter: Letter::B,
                            },
                        ))
                    }
                })
            };
            let (m, se, means) = margin(h, 64, &finish);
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
