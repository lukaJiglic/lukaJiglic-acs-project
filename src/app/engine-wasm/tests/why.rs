//! Spec 027, criteria 4, 8 and 13 (native half): `why` at the live session
//! and on a finished deal, the information rule, the refusals, and the
//! counts of the draws per card. The model is the release `models/tarok-c6`.

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::swapped;
use tarok_bots::{Bot, BotView, Model, RuleBot};
use tarok_engine::record::Record;
use tarok_engine::{Action, CardSet, Game, Phase, Rules};
use tarok_wasm::explain::{Explanation, explain_game};
use tarok_wasm::parity::Picker;
use tarok_wasm::why::{Why, why_game, why_record};
use tarok_wasm::{
    Level, LoadedModel, Session, SessionError, TableError, USER, deal_seed, first_dealer, review,
};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
    }))
}

fn session(seed: u64, level: Level) -> Session {
    let loaded = LoadedModel {
        model: model(),
        name: "tarok-c6".into(),
        sha256: "test".into(),
    };
    Session::new_under(seed, level, Some(loaded), 0, Rules::DEFAULT).unwrap()
}

fn user_slot(game: &Game) -> u16 {
    let view = BotView::new(game.public(), game.private(USER), game.legal_actions());
    RuleBot::new().act(&view).action.slot() as u16
}

/// A legal action that is not the agent's choice, if there is one.
fn other(e: &Explanation) -> Option<u16> {
    e.actions.iter().map(|a| a.slot).find(|&s| s != e.choice)
}

fn index(game: &Game) -> usize {
    game.full().action_slots().len()
}

/// Both answers with no cache.
fn fresh(game: &Game) -> Why {
    let m = model();
    let e = explain_game(&m, &mut m.new_seat(), game, index(game), None).unwrap();
    why_game(
        &m,
        &mut m.new_seat(),
        game,
        index(game),
        e.choice,
        other(&e),
    )
    .unwrap()
}

fn card_of(slot: u16) -> Option<u8> {
    match Action::from_slot(usize::from(slot)) {
        Some(Action::Play(c) | Action::Discard(c)) => Some(c.index()),
        _ => None,
    }
}

/// What `why` must be at any decision.
fn check(e: &Explanation, why: &Why, wanted: Option<u16>, hand: CardSet) {
    assert_eq!(why.decision, e.decision);
    let held = |c: u8| hand.iter().any(|h| h.index() == c);
    let network = e.play.as_ref().map_or(e.choice, |p| p.network);
    if network != e.choice || e.actions.len() < 2 {
        assert!(why.attribution.is_empty(), "no rows: {why:?}");
    }
    for row in &why.attribution {
        assert!(held(row.card), "a card of the hand");
        assert_ne!(Some(row.card), card_of(e.choice), "not the choice itself");
        assert!((0.0..=1.0).contains(&row.with) && (0.0..=1.0).contains(&row.without));
    }
    if let Some(c) = why.counterfactual {
        let wanted = wanted.expect("asked for");
        assert!(held(c.out) && !held(c.into));
        assert_ne!(Some(c.out), card_of(wanted));
    }
}

#[test]
fn c08_why_live_equals_why_on_the_record_and_changes_nothing() {
    let m = model();
    let (mut rows, mut counter, mut asked) = (0, 0, 0);
    for seed in [21u64, 22] {
        let mut s = session(seed, Level::Net);
        let mut live = BTreeMap::new();
        while !s.table().is_over() {
            if s.table().to_act() != Some(USER) {
                s.bot_step().unwrap();
                continue;
            }
            let e = s.explain(&m).unwrap();
            let wanted = other(&e);
            let before = s.table().actions();
            let why = s.why(&m, e.choice, wanted).unwrap();
            assert_eq!(s.table().actions(), before);
            assert_eq!(s.explain(&m).unwrap(), e, "the seat's cache is as before");
            check(&e, &why, wanted, s.table().game().full().hand(USER));
            rows += why.attribution.len();
            counter += usize::from(why.counterfactual.is_some());
            asked += 1;
            live.insert(e.decision as usize, (e.choice, wanted, why));
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        }
        let record = s.table().result().unwrap().record;
        for (k, (choice, wanted, why)) in live {
            assert_eq!(why_record(&m, &record, k, choice, wanted).unwrap(), why);
        }
    }
    eprintln!("why: {asked} decisions, {rows} rows, {counter} counterfactuals");
    assert!(rows > 100 && counter >= 3, "both are exercised");
}

#[test]
fn c13_deals_that_differ_only_in_hidden_cards_give_the_same_why() {
    let mut pick = Picker::new(2_027);
    let (mut compared, mut differing) = (0, 0);
    for n in 0..6u64 {
        let seed = deal_seed(n, 1);
        let dealer = first_dealer(n);
        let mut s = session(n, Level::Rules);
        while !s.table().is_over() {
            if s.table().to_act() != Some(USER) {
                s.bot_step().unwrap();
                continue;
            }
            let game = s.table().game();
            let ask = game.phase() != Phase::Play || index(game).is_multiple_of(4);
            if ask && let Some(alt) = swapped(game, seed, dealer, [0; 4], &mut pick) {
                assert_eq!(fresh(game).to_json(), fresh(&alt).to_json(), "deal {n}");
                compared += 1;
                differing += usize::from(alt.full().hands() != game.full().hands());
            }
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        }
    }
    eprintln!("criterion 13: {compared} compared, {differing} with other hidden hands");
    assert!(differing >= 20);
}

#[test]
fn c08_why_is_refused_as_explain_is() {
    let m = model();
    let mut s = session(3, Level::Rules);
    while s.table().to_act() == Some(USER) {
        let slot = user_slot(s.table().game());
        s.apply_user(slot).unwrap();
    }
    assert_eq!(
        s.why(&m, 0, None).unwrap_err(),
        SessionError::Table(TableError::NotYourTurn)
    );
    while s.table().to_act() != Some(USER) {
        s.bot_step().unwrap();
    }
    let e = s.explain(&m).unwrap();
    let illegal = (0..160u16)
        .find(|slot| e.actions.iter().all(|a| a.slot != *slot))
        .unwrap();
    for (choice, wanted) in [(illegal, None), (e.choice, Some(illegal))] {
        assert_eq!(
            s.why(&m, choice, wanted).unwrap_err(),
            SessionError::Table(TableError::Illegal { slot: illegal })
        );
    }
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
    let record = s.table().result().unwrap().record;
    let n = Record::from_json(&record).unwrap().decisions.len();
    assert!(why_record(&m, &record, n, 0, None).is_err());
    let mut rec = Record::from_json(&record).unwrap();
    rec.entries[0] += 5;
    let broken = rec.to_json();
    assert_eq!(
        why_record(&m, &broken, 0, 0, None).unwrap_err(),
        review(&broken).unwrap_err()
    );
}

/// Criterion 4, as the panel reads it: the two counts of each card agree with
/// those of the choice against the network's card.
#[test]
fn c04_the_draws_of_every_card_count_both_ways() {
    let m = model();
    let (mut searched, mut left) = (0, 0);
    for seed in 31..37u64 {
        let mut s = session(seed, Level::Net);
        while !s.table().is_over() {
            if s.table().to_act() != Some(USER) {
                s.bot_step().unwrap();
                continue;
            }
            if s.table().game().phase() == Phase::Play {
                let e = s.explain(&m).unwrap();
                if let Some(p) = e.play.as_ref().filter(|p| p.draws > 0) {
                    let of = |slot: u16| *p.cards.iter().find(|c| c.slot == slot).unwrap();
                    assert!(p.cards.iter().all(|c| c.better + c.worse <= p.draws));
                    assert_eq!((of(e.choice).better, of(e.choice).worse), (0, 0));
                    let network = of(p.network);
                    assert_eq!((network.better, network.worse), (p.worse, p.better));
                    searched += 1;
                    left += usize::from(p.network != e.choice);
                }
            }
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        }
    }
    eprintln!("criterion 4: {searched} searched, {left} left the network's card");
    assert!(searched >= 30 && left >= 1);
}
