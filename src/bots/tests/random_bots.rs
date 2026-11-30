//! Spec 011, criteria 8 to 10: the random bots.

mod common;

use std::collections::BTreeMap;

use common::{play, view_of};
use tarok_bots::{Bot, Key, Letter, RandomBot, RuleBot};
use tarok_engine::{Action, Deal, Game, Phase, Seat};

fn key(seed: u64, deal: u64, seat: usize, letter: Letter) -> Key {
    Key {
        seed,
        deal,
        seat: seat as u8,
        letter,
    }
}

fn randoms(seed: u64, d: u64, silent: bool) -> Vec<Box<dyn Bot>> {
    (0..4)
        .map(|s| -> Box<dyn Bot> {
            let k = key(seed, d, s, Letter::A);
            if silent {
                Box::new(RandomBot::silent(k))
            } else {
                Box::new(RandomBot::new(k))
            }
        })
        .collect()
}

/// Criterion 8: every legal action has the same chance. In each phase,
/// 20,000 decisions with at least two legal actions; the count of each
/// position in the legal set is within four standard errors of n / k.
#[test]
fn c08_random_chooses_every_legal_action_with_the_same_chance() {
    let phases = [
        Phase::Bidding,
        Phase::ContractChoice,
        Phase::KingCall,
        Phase::TalonPick,
        Phase::Discard,
        Phase::Announcements,
        Phase::Play,
    ];
    // (phase, k) -> count per position
    let mut counts: BTreeMap<(usize, u32), Vec<u64>> = BTreeMap::new();
    let mut per_phase = [0u64; 7];
    let mut d = 0u64;
    // Random play in all four seats rarely reaches a king call (162 in
    // 400,000 deals: the random auction goes high). So the positions come
    // from games of the rule bot in all four seats; at each decision a
    // random bot of that seat, with its own key, chooses too, and its
    // choice is counted. The game goes on with the rule bot's action.
    while per_phase.iter().any(|&n| n < 20_000) {
        assert!(d < 400_000, "too few decisions: {per_phase:?}");
        let deal = Deal::from_seed(8_011_000 + d);
        let mut game = Game::new(&deal, Seat::ALL[(d % 4) as usize]);
        let mut shadows = randoms(8011, d, false);
        let mut rule = RuleBot::new();
        while game.phase() != Phase::Over {
            let s = game.to_act().unwrap().index();
            let view = view_of(&game);
            let legal = game.legal_actions();
            let drawn = shadows[s].act(&view).action;
            if legal.len() >= 2 {
                let p = phases.iter().position(|&p| p == game.phase()).unwrap();
                let position = legal.iter().position(|a| a == drawn).unwrap();
                per_phase[p] += 1;
                let row = counts
                    .entry((p, legal.len()))
                    .or_insert_with(|| vec![0; legal.len() as usize]);
                row[position] += 1;
            }
            let action = rule.act(&view).action;
            game.apply(action).unwrap();
        }
        d += 1;
    }
    println!("{d} deals; decisions with two or more legal actions per phase: {per_phase:?}");
    let mut cells = 0;
    for ((p, k), row) in &counts {
        let n: u64 = row.iter().sum();
        let share = 1.0 / f64::from(*k);
        let error = (n as f64 * share * (1.0 - share)).sqrt();
        for (position, &count) in row.iter().enumerate() {
            let off = (count as f64 - n as f64 * share).abs();
            assert!(
                off <= 4.0 * error,
                "{:?}, k = {k}, position {position}: {count} of {n}",
                phases[*p]
            );
            cells += 1;
        }
    }
    assert!(cells > 0);
}

/// Criterion 9: the draws depend only on the key and the number of the
/// seat's decisions so far. Two bots with the same key draw the same
/// numbers; another seat, deal, seed or letter draws others.
#[test]
fn c09_a_random_choice_depends_only_on_the_key_and_the_decision_count() {
    let base = key(9, 3, 2, Letter::B);
    let draws = |k: Key| {
        (0..64)
            .map(|n| RandomBot::new(k).draw(n, 7))
            .collect::<Vec<_>>()
    };
    assert_eq!(draws(base), draws(base));
    for other in [
        key(10, 3, 2, Letter::B),
        key(9, 4, 2, Letter::B),
        key(9, 3, 1, Letter::B),
        key(9, 3, 2, Letter::A),
    ] {
        assert_ne!(draws(base), draws(other), "{other:?}");
    }
    // In a game, the n-th decision of the seat uses draw n.
    let deal = Deal::from_seed(99);
    let mut bots = randoms(99, 0, false);
    let (_, steps) = play(&deal, Seat::ALL[0], &mut bots);
    let mut count = [0u64; 4];
    for step in &steps {
        let s = step.seat.index();
        let k = key(99, 0, s, Letter::A);
        assert_eq!(
            RandomBot::new(k).draw(count[s], step.legal_len),
            step.position
        );
        count[s] += 1;
    }
}

/// Criterion 10: `silent-random` says "done" at every turn of the round of
/// announcements; outside the round it plays as `random` with the same
/// key, decision by decision.
#[test]
fn c10_silent_random_is_silent_in_the_round_and_random_elsewhere() {
    let mut round = 0;
    let mut elsewhere = 0;
    for d in 0..2_000u64 {
        let deal = Deal::from_seed(10_011_000 + d);
        let dealer = Seat::ALL[(d % 4) as usize];
        let mut silent = randoms(1011, d, true);
        let mut loud = randoms(1011, d, false);
        let mut game = Game::new(&deal, dealer);
        while game.phase() != Phase::Over {
            let s = game.to_act().unwrap().index();
            let view = view_of(&game);
            let quiet = silent[s].act(&view);
            let other = loud[s].act(&view);
            if game.phase() == Phase::Announcements {
                assert_eq!(quiet.action, Action::Done);
                round += 1;
            } else {
                assert_eq!(quiet.action, other.action);
                elsewhere += 1;
            }
            game.apply(quiet.action).unwrap();
            if game.phase() == Phase::Over {
                break;
            }
        }
    }
    assert!(round > 1_000 && elsewhere > 10_000, "{round} {elsewhere}");
}
