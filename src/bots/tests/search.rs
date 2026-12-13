//! Spec 033, criterion 16: the playout bot (D251, reading 4). Written from
//! the criterion: it never chooses an illegal action in 1,000 seeded deals;
//! it is deterministic with a seed; it takes the action with the best mean
//! of `rule-v0` playouts for its seat on redrawn deals; it reads only its
//! seat's view. The part "passes more than `rule-v0` on the fixed test
//! hands" is in `tests/test_hands/main.rs` (criterion 8).

mod common;

use std::collections::BTreeMap;

use common::{play, view_of};
use tarok_bots::redraw::{Redrawer, hidden};
use tarok_bots::search::{Budget, SearchBot, candidates, decide, draw_stream};
use tarok_bots::team_cost::playout_value;
use tarok_bots::{Bot, BotKind, Key, Letter, RuleBot};
use tarok_engine::{Action, Card, CardSet, Deal, Game, Phase, Rules, Seat};

const SMALL: Budget = Budget { redraws: 2, cap: 3 };

fn key(seed: u64, deal: u64, seat: usize) -> Key {
    Key {
        seed,
        deal,
        seat: seat as u8,
        letter: Letter::A,
    }
}

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn phase_name(game: &Game) -> String {
    match game.phase() {
        Phase::Play => format!("play {}", game.public().contract().unwrap()),
        other => format!("{other:?}"),
    }
}

/// Plays one deal with the playout bot in seat `d % 4` and `others` in the
/// other seats; every action of the playout bot is checked against the
/// legal set. Returns the decisions of the playout bot by phase.
fn deal_with_search(
    d: u64,
    budget: Budget,
    others: BotKind,
    rules: Rules,
    counts: &mut BTreeMap<String, u32>,
) -> Vec<Action> {
    let seed = splitmix(16_033_000 + d);
    let deal = Deal::from_seed(seed);
    let dealer = Seat::ALL[(d % 4) as usize];
    let search_seat = ((d / 4) % 4) as usize;
    let mut bots: Vec<Box<dyn Bot>> = (0..4)
        .map(|s| -> Box<dyn Bot> {
            if s == search_seat {
                Box::new(SearchBot::new(budget, key(seed, d, s)))
            } else {
                others.make(key(seed, d, s))
            }
        })
        .collect();
    let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
    let mut actions = Vec::new();
    while game.phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let legal = game.legal_actions();
        let action = bots[seat.index()].act(&view_of(&game)).action;
        if seat.index() == search_seat {
            assert!(
                legal.contains(action),
                "deal {d}: illegal {action:?} in {:?}",
                game.phase()
            );
            if legal.len() > 1 {
                *counts.entry(phase_name(&game)).or_default() += 1;
            }
            actions.push(action);
        }
        game.apply(action).unwrap();
    }
    actions
}

/// Criterion 16: never an illegal action in 1,000 seeded deals: 500 with
/// `rule-v0` in the other seats, 500 with random play (berač, solo brez,
/// valat), half of those with odprti berač and barvni valat on.
#[test]
fn c16_the_playout_bot_never_chooses_an_illegal_action() {
    let extra = Rules {
        extra_contracts: true,
        ..Rules::DEFAULT
    };
    let mut counts = BTreeMap::new();
    for d in 0..1_000u64 {
        let (others, rules) = match d % 4 {
            0 | 2 => (BotKind::RuleV0, Rules::DEFAULT),
            1 => (BotKind::Random, Rules::DEFAULT),
            _ => (BotKind::Random, extra),
        };
        deal_with_search(d, SMALL, others, rules, &mut counts);
    }
    eprintln!("searched decisions by phase: {counts:?}");
    let total: u32 = counts.values().sum();
    assert!(total >= 5_000, "{total}");
    for phase in [
        "Bidding",
        "KingCall",
        "TalonPick",
        "Discard",
        "Announcements",
        "play ena",
        "play klop",
    ] {
        assert!(
            counts.get(phase).copied().unwrap_or(0) >= 20,
            "{phase}: {counts:?}"
        );
    }
    assert!(
        counts.keys().filter(|k| k.starts_with("play")).count() >= 6,
        "{counts:?}"
    );
}

/// Criterion 16: deterministic with a seed.
#[test]
fn c16_the_same_seed_gives_the_same_play() {
    let budget = Budget { redraws: 4, cap: 4 };
    let mut differ = 0;
    for d in 0..12u64 {
        let mut c = BTreeMap::new();
        let a = deal_with_search(d, budget, BotKind::RuleV0, Rules::DEFAULT, &mut c);
        let b = deal_with_search(d, budget, BotKind::RuleV0, Rules::DEFAULT, &mut c);
        assert_eq!(a, b, "deal {d}");
        // Another seed for the bot (the deal and the others stay).
        let seed = splitmix(16_033_000 + d);
        let deal = Deal::from_seed(seed);
        let s = ((d / 4) % 4) as usize;
        let mut bots: Vec<Box<dyn Bot>> = (0..4)
            .map(|x| -> Box<dyn Bot> {
                if x == s {
                    Box::new(SearchBot::new(budget, key(seed ^ 1, d, x)))
                } else {
                    Box::new(RuleBot::new())
                }
            })
            .collect();
        let (_, steps) = play(&deal, Seat::ALL[(d % 4) as usize], &mut bots);
        let other: Vec<Action> = steps
            .iter()
            .filter(|st| st.seat.index() == s)
            .map(|st| st.action)
            .collect();
        differ += u32::from(other != a);
    }
    assert!(differ >= 1, "another seed never changed the play");
}

/// Positions from `rule-v0` and random games, at decisions with a choice.
fn positions(n: usize) -> Vec<Game> {
    let mut out = Vec::new();
    let mut d = 0u64;
    while out.len() < n {
        let seed = splitmix(16_034_000 + d);
        let deal = Deal::from_seed(seed);
        let kind = if d % 3 == 2 {
            BotKind::Random
        } else {
            BotKind::RuleV0
        };
        let mut bots: Vec<Box<dyn Bot>> = (0..4).map(|s| kind.make(key(seed, d, s))).collect();
        let (_, steps) = play(&deal, Seat::ALL[(d % 4) as usize], &mut bots);
        let mut game = Game::new(&deal, Seat::ALL[(d % 4) as usize]);
        for (t, step) in steps.iter().enumerate() {
            if step.legal_len > 1 && (t as u64 + d).is_multiple_of(5) && out.len() < n {
                out.push(game.clone());
            }
            game.apply(step.action).unwrap();
        }
        d += 1;
    }
    out
}

/// Reading 4: the bot takes the action with the best mean; each value is
/// the seat's paper reward × 50 of a `rule-v0` playout of the action on a
/// redraw of the seat's hidden cards, the same redraws for every action.
/// Checked against the referee's own playout (`team_cost::playout_value`)
/// on the redraws made from the true game.
#[test]
fn c16_it_takes_the_best_mean_of_rule_v0_playouts_for_its_seat() {
    let budget = Budget { redraws: 6, cap: 4 };
    let mut not_first = 0;
    for (i, game) in positions(300).iter().enumerate() {
        let view = view_of(game);
        let seat = view.seat();
        let stream = splitmix(77 + i as u64);
        let (chosen, eval) = decide(&view, budget, stream);
        assert!(eval.draws() >= 1, "position {i}: no draw");
        // The best mean, the earliest on a tie.
        let means = eval.means();
        let top = means.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let first_best = eval.actions[means.iter().position(|&m| m == top).unwrap()];
        assert_eq!(chosen, first_best, "position {i}: {means:?}");
        not_first += u32::from(chosen != eval.actions[0]);
        // Each value, recomputed by the referee: the same redraws, played out
        // again with `rule-v0` (the redraw itself is checked by the swap test).
        let mut redrawer = Redrawer::new(game, seat);
        let mut k = 0;
        let mut tries = 0;
        while k < eval.draws() {
            let r = redrawer.draw(draw_stream(stream, tries));
            tries += 1;
            let Ok(r) = r else { continue };
            for (a, &action) in eval.actions.iter().enumerate() {
                let mut g = r.game.clone();
                g.apply(action).unwrap();
                let v = playout_value(&g, seat, &mut |_| Box::new(RuleBot::new()));
                assert_eq!(
                    eval.values[a][k], v,
                    "position {i}, action {action:?}, draw {k}"
                );
            }
            k += 1;
        }
    }
    // The search does not just repeat rule-v0's choice.
    assert!(not_first >= 15, "{not_first} of 300 differ from rule-v0");
}

/// The cap: at most `cap` candidates, all legal and distinct, `rule-v0`'s
/// choice first; all legal actions when they fit.
#[test]
fn c16_the_candidates_follow_rule_v0_within_the_cap() {
    let mut capped = 0;
    for game in positions(2_000) {
        let view = view_of(&game);
        let legal = view.legal();
        let rule = RuleBot::new().act(&view).action;
        for cap in [1usize, 3, 8] {
            let c = candidates(&view, cap);
            assert_eq!(c[0], rule);
            assert_eq!(c.len(), cap.min(legal.len() as usize));
            let mut seen = Vec::new();
            for &a in &c {
                assert!(legal.contains(a), "{a:?}");
                assert!(!seen.contains(&a), "{a:?} twice");
                seen.push(a);
            }
            capped += u32::from(cap == 8 && legal.len() > 8);
        }
    }
    assert!(capped >= 50, "{capped} positions over the cap of 8");
}

/// Reading 4 and spec 011, criterion 5: swapping two cards the seat cannot
/// see does not change the playout bot's choice.
#[test]
fn c16_the_choice_does_not_depend_on_cards_the_seat_cannot_see() {
    let budget = Budget { redraws: 4, cap: 4 };
    let mut compared = 0;
    for (i, game) in positions(600).iter().enumerate() {
        let seat = game.to_act().unwrap();
        let deal = tarok_bots::team_play::start_deal(game);
        let hide: Vec<Card> = hidden(game, seat).iter().collect();
        if hide.len() < 2 {
            continue;
        }
        let x = hide[i % hide.len()];
        let y = hide[(i * 7 + 3) % hide.len()];
        if x == y {
            continue;
        }
        let swap = |c: Card| {
            if c == x {
                y
            } else if c == y {
                x
            } else {
                c
            }
        };
        let hands = deal
            .hands()
            .map(|h| h.iter().map(swap).collect::<CardSet>());
        let Ok(other_deal) = Deal::new(hands, deal.talon().map(swap)) else {
            continue;
        };
        let p = game.public();
        let mut other = Game::with_rules(&other_deal, p.dealer(), p.radelci(), p.rules());
        if !game.full().actions().all(|a| other.apply(a).is_ok())
            || other.public().events() != p.events()
            || other.legal_actions() != game.legal_actions()
        {
            continue;
        }
        let k = key(5, i as u64, seat.index());
        let a = SearchBot::new(budget, k).act(&view_of(game)).action;
        let b = SearchBot::new(budget, k).act(&view_of(&other)).action;
        assert_eq!(
            a, b,
            "position {i}: swapping {x} and {y} changed the choice"
        );
        compared += 1;
    }
    assert!(compared >= 300, "{compared}");
}

#[test]
fn c16_the_budget_reads_its_name() {
    let b = Budget {
        redraws: 32,
        cap: 8,
    };
    assert_eq!(b.name(), "search:32:8");
    assert_eq!(Budget::from_name("search:32:8"), Some(b));
    assert_eq!(Budget::from_name("search:0:8"), None);
    assert_eq!(Budget::from_name("search:32"), None);
    assert_eq!(Budget::from_name("rule-v0"), None);
}
