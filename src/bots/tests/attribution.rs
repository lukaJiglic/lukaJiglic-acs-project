//! Spec 027, criteria 1 to 4: changed hands, the attribution of the
//! network's choice and the counterfactual.

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::view_of;
use tarok_bots::attribution::{
    REPLACEMENTS, Swap, agent_action, attribution, candidates, changed_hand, changed_hands,
    counterfactual,
};
use tarok_bots::likely_hands::Likely;
use tarok_bots::play_choice::{REDRAWS, agent_card, choose_card_likely, view_stream};
use tarok_bots::redraw::Redrawer;
use tarok_bots::search::{evaluate, evaluate_likely};
use tarok_bots::{Bot, BotView, Model, OneDecision, RuleBot};
use tarok_engine::{Action, CardSet, Deal, Game, Phase, Seat};

/// The app's network.
fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
    }))
}

/// Every position with a choice of `deals` deals played by `rule-v0`.
fn positions(first: u64, deals: u64) -> Vec<Game> {
    let mut out = Vec::new();
    for n in first..first + deals {
        let mut game = Game::new(&Deal::from_seed(n), Seat::ALL[(n % 4) as usize]);
        let mut bot = RuleBot::new();
        while game.phase() != Phase::Over {
            if game.legal_actions().len() > 1 {
                out.push(game.clone());
            }
            let action = bot.act(&view_of(&game)).action;
            game.apply(action).unwrap();
        }
    }
    out
}

/// The same point with the cards hidden from the seat dealt again, or None
/// if the redraw gives the same hands.
fn other_hidden(game: &Game, stream: u64) -> Option<Game> {
    let seat = game.to_act().unwrap();
    let other = Redrawer::from_view(game.public(), game.private(seat))
        .draw(stream)
        .ok()?;
    (other.game.full().hands() != game.full().hands()).then_some(other.game)
}

fn hand_of(game: &Game) -> CardSet {
    game.private(game.to_act().unwrap()).hand()
}

/// Criterion 1: every changed hand replays, with the same public events.
#[test]
fn c01_every_changed_hand_replays() {
    let mut checked = 0;
    for game in positions(27_000, 6) {
        let view = view_of(&game);
        let seat = view.seat();
        let hand = hand_of(&game);
        let taken = game.public().taken_cards();
        let swaps = changed_hands(&view);
        let unique: BTreeSet<(u8, u8)> = swaps
            .iter()
            .map(|s| (s.out.index(), s.into.index()))
            .collect();
        assert_eq!(unique.len(), swaps.len(), "no change twice");
        for swap in &swaps {
            assert!(
                hand.contains(swap.out) && !taken.contains(swap.out),
                "{swap:?}"
            );
            assert!(
                !hand.contains(swap.into) && !taken.contains(swap.into),
                "{swap:?}"
            );
            let changed = changed_hand(&view, &[*swap]).expect("replays");
            let mut want = hand - CardSet::single(swap.out);
            want.insert(swap.into);
            assert_eq!(changed.private(seat).hand(), want, "{swap:?}");
            assert_eq!(
                changed.public().events(),
                game.public().events(),
                "{swap:?}"
            );
            assert_eq!(changed.to_act(), game.to_act());
            checked += 1;
        }
    }
    assert!(checked > 5_000, "{checked}");
}

/// Criterion 1: a suit that the seat did not follow cannot come into the hand.
#[test]
fn c01_a_void_suit_does_not_come_in() {
    let mut seen = 0;
    for game in positions(27_100, 8) {
        if game.phase() != Phase::Play {
            continue;
        }
        let seat = game.to_act().unwrap();
        let mut voids = Vec::new();
        let tricks = game.public().tricks();
        for trick in tricks {
            let Some(suit) = trick.cards[0].suit() else {
                continue;
            };
            for (i, card) in trick.cards.iter().enumerate() {
                if trick.leader.plus(i) == seat && card.suit() != Some(suit) {
                    voids.push(suit);
                }
            }
        }
        if voids.is_empty() {
            continue;
        }
        for swap in changed_hands(&view_of(&game)) {
            assert!(
                swap.into.suit().is_none_or(|s| !voids.contains(&s)),
                "{swap:?} {voids:?}"
            );
            seen += 1;
        }
    }
    assert!(seen > 0);
}

/// True if `of` gives the same answer for two deals with the same view.
fn blind<T: PartialEq>(games: &[Game], of: impl Fn(&Game) -> T) -> bool {
    let (mut compared, mut differ) = (0, 0);
    for game in games {
        let Some(other) = other_hidden(game, 7) else {
            continue;
        };
        compared += 1;
        differ += usize::from(of(game) != of(&other));
    }
    assert!(compared > 20, "{compared}");
    differ == 0
}

/// Criteria 1 and 2, the information rule, and its planted fault: changes
/// made from the cards the next seat really holds are caught.
#[test]
fn c02_other_hidden_cards_change_nothing() {
    let games: Vec<Game> = positions(27_200, 3).into_iter().step_by(3).collect();
    assert!(blind(&games, |g| changed_hands(&view_of(g))));
    assert!(blind(&games, |g| {
        let view = view_of(g);
        let choice = agent_action(&model(), &view);
        attribution(&model(), &view, choice)
    }));
    // The fault: it reads the real hidden hands.
    let leaking = |g: &Game| {
        let next = g.to_act().unwrap().plus(1);
        let theirs = g.full().hands()[next.index()];
        hand_of(g)
            .iter()
            .flat_map(|out| theirs.iter().map(move |into| (out.index(), into.index())))
            .take(40)
            .collect::<Vec<_>>()
    };
    assert!(!blind(&games, leaking));
}

/// Criterion 2: the same view, the same numbers; the card of the choice is
/// not tested; each number is the policy against the mean over the changed
/// hands it names.
#[test]
fn c02_attribution_is_the_policy_against_the_replacements() {
    let model = model();
    let pi = |game: &Game, choice: Action| {
        let view = view_of(game);
        OneDecision::whole(&model, &view)
            .unwrap()
            .probabilities()
            .into_iter()
            .find(|(a, _)| *a == choice)
            .map_or(0.0, |(_, p)| p)
    };
    let mut rows = 0;
    for game in positions(27_300, 2).into_iter().step_by(4) {
        let view = view_of(&game);
        let choice = agent_action(&model, &view);
        let got = attribution(&model, &view, choice);
        assert_eq!(got, attribution(&model, &view, choice), "repeats");
        let valid = changed_hands(&view);
        for row in &got {
            assert_ne!(Action::Play(row.card), choice);
            assert_ne!(Action::Discard(row.card), choice);
            let of_card = valid.iter().filter(|s| s.out == row.card).count();
            assert_eq!(row.replacements.len(), of_card.min(REPLACEMENTS));
            assert!((row.with - pi(&game, choice)).abs() < 1e-6);
            let mean: f64 = row
                .replacements
                .iter()
                .map(|&into| {
                    let swap = Swap {
                        out: row.card,
                        into,
                    };
                    assert!(valid.contains(&swap), "{swap:?}");
                    pi(&changed_hand(&view, &[swap]).unwrap(), choice)
                })
                .sum::<f64>()
                / row.replacements.len() as f64;
            assert!((row.without - mean).abs() < 1e-6, "{row:?} {mean}");
            rows += 1;
        }
    }
    assert!(rows > 100, "{rows}");
}

/// The draws of the app's agent, written out (spec 044, D384).
const DRAWS: Likely = Likely {
    pool: 512,
    hundredths: 50,
};

/// The agent's action found apart from the search for the hand: a new seat
/// reads the whole deal, then the bot's own card choice (reading 6).
fn apart(model: &Model, game: &Game) -> Action {
    let view = view_of(game);
    let decision = OneDecision::whole(model, &view).unwrap();
    choose_card_likely(&decision, &view, REDRAWS, DRAWS)
        .map_or_else(|| decision.most_likely(), |c| c.action)
}

/// What the agent does on the changed hand.
fn plays(model: &Model, view: &BotView<'_>, swap: Swap) -> Action {
    let game = changed_hand(view, &[swap]).expect("a valid change");
    agent_action(model, &view_of(&game))
}

/// 200 decisions with a move of the learner that is not the agent's.
fn contrasts() -> Vec<(Game, Action)> {
    let model = model();
    let mut out = Vec::new();
    for (i, game) in positions(27_400, 40).into_iter().enumerate() {
        if i % 3 != 0 {
            continue;
        }
        let view = view_of(&game);
        let agent = agent_action(&model, &view);
        let others: Vec<Action> = view.legal().iter().filter(|&a| a != agent).collect();
        out.push((game.clone(), others[i % others.len()]));
        if out.len() == 200 {
            break;
        }
    }
    assert_eq!(out.len(), 200);
    out
}

/// Criterion 3: on every returned state the agent plays the learner's move.
/// The planted fault, a first candidate that was not verified, does not.
#[test]
fn c03_the_counterfactual_is_verified() {
    let model = model();
    let (mut found, mut unverified, mut unverified_ok) = (0, 0, 0);
    for (game, wanted) in contrasts() {
        let view = view_of(&game);
        if let Some(swap) = counterfactual(&model, &view, wanted) {
            found += 1;
            let changed = changed_hand(&view, &[swap]).expect("a valid change");
            assert_eq!(apart(&model, &changed), wanted, "{swap:?}");
            assert!(candidates(&view, wanted).contains(&swap));
        }
        if let Some(&first) = candidates(&view, wanted).first() {
            unverified += 1;
            unverified_ok += usize::from(plays(&model, &view, first) == wanted);
        }
    }
    eprintln!("counterfactual: found and verified apart for {found} of 200 decisions");
    assert!(found >= 10, "{found}");
    assert!(
        unverified_ok * 100 < unverified * 95,
        "{unverified_ok} of {unverified}"
    );
}

/// Reading 5: the same suit or taroks first, then by the distance in rank;
/// the card of the move never leaves the hand.
#[test]
fn c03_candidates_are_nearest_first() {
    let near = |s: &Swap| {
        let same = s.out.suit() == s.into.suit();
        (
            !same,
            (i16::from(s.out.index()) - i16::from(s.into.index())).abs(),
        )
    };
    let mut seen = 0;
    for game in positions(27_500, 2).into_iter().step_by(5) {
        let view = view_of(&game);
        for wanted in view.legal().iter().take(3) {
            let list = candidates(&view, wanted);
            assert!(
                list.windows(2).all(|w| near(&w[0]) <= near(&w[1])),
                "{list:?}"
            );
            for swap in &list {
                assert_ne!(Action::Play(swap.out), wanted);
                assert_ne!(Action::Discard(swap.out), wanted);
            }
            seen += list.len();
        }
    }
    assert!(seen > 1_000, "{seen}");
}

/// Criterion 4: the search says on how many draws each card did better, and
/// worse, than the chosen one.
#[test]
fn c04_each_card_is_counted_against_the_choice() {
    let model = model();
    let mut checked = 0;
    for game in positions(27_600, 3)
        .into_iter()
        .filter(|g| g.phase() == Phase::Play)
        .step_by(4)
    {
        let view = view_of(&game);
        let decision = OneDecision::whole(&model, &view).unwrap();
        let Some(choice) = agent_card(&decision, &view) else {
            continue;
        };
        if choice.draws == 0 {
            continue;
        }
        let actions: Vec<Action> = choice.cards.iter().map(|c| c.action).collect();
        let stream = view_stream(&view);
        let eval = if view.public().contract().unwrap().is_negative() {
            evaluate(&view, &actions, REDRAWS, stream)
        } else {
            evaluate_likely(&decision, &view, &actions, REDRAWS, stream, DRAWS).0
        };
        let chosen = actions.iter().position(|&a| a == choice.action).unwrap();
        for (i, card) in choice.cards.iter().enumerate() {
            let pairs = || eval.values[i].iter().zip(&eval.values[chosen]);
            assert_eq!(card.better, pairs().filter(|(a, b)| a > b).count());
            assert_eq!(card.worse, pairs().filter(|(a, b)| a < b).count());
            checked += 1;
        }
    }
    assert!(checked > 30, "{checked}");
}
