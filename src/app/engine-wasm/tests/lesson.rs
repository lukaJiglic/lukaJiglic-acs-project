//! Spec 028, criteria 5 to 7, the engine's part: a lesson's deal goes on
//! with the stored moves, and tells the learner nothing hidden.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::redraw::Redrawer;
use tarok_bots::{BotKind, BotView, Key, Letter, Model};
use tarok_engine::record::Record;
use tarok_engine::{Action, CardSet, Deal, Game, Phase, Rules, Seat};
use tarok_wasm::lesson::LessonDeal;
use tarok_wasm::{LoadedModel, TableError, USER};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
    }))
}

fn finish(game: &mut Game) {
    let mut bots = Seat::ALL.map(|seat| {
        BotKind::RuleV0.make(Key {
            seed: 0,
            deal: 0,
            seat: seat.index() as u8,
            letter: Letter::A,
        })
    });
    while game.phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let action = bots[seat.index()].act(&view).action;
        game.apply(action).unwrap();
    }
}

fn played(seed: u64) -> (Game, String) {
    let dealer = Seat::ALL[(seed % 4) as usize];
    let mut game = Game::with_rules(&Deal::from_seed(seed), dealer, [0; 4], Rules::DEFAULT);
    finish(&mut game);
    let record = Record::of_game(seed, &game).unwrap().to_json();
    (game, record)
}

fn slot(action: Action) -> u16 {
    action.slot() as u16
}

/// D320: whatever the learner answers, the stored move is made.
#[test]
fn the_deal_goes_on_with_the_stored_moves() {
    let (game, record) = played(28_001);
    let actions: Vec<Action> = game.full().actions().collect();
    let mut deal = LessonDeal::new(&record).unwrap();
    let mut asked = 0;
    for (k, &stored) in actions.iter().enumerate() {
        let state = deal.state();
        assert_eq!(state.decision as usize, k);
        assert!(!state.is_over);
        if state.view.to_act != Some(USER.index() as u8) {
            assert!(state.legal.is_empty());
            assert_eq!(
                deal.judge(&model(), &[slot(stored)]),
                Err(TableError::NotYourTurn)
            );
        } else if state.view.phase == "play" && state.legal.len() > 1 && asked < 3 {
            asked += 1;
            let other = *state.legal.iter().find(|&&s| s != slot(stored)).unwrap();
            let answer = deal.judge(&model(), &[other]).unwrap();
            assert_eq!(answer.stored, Some(slot(stored)));
            assert_eq!(answer.judgement.steps[0].slot, other);
            assert_eq!(answer.judgement.explanation.facts, state.facts);
            assert_eq!(deal.state(), state, "an answer moves nothing");
        }
        deal.step().unwrap();
    }
    assert_eq!(asked, 3);
    assert!(deal.state().is_over);
    assert_eq!(deal.step(), Err(TableError::Over));
}

/// Criterion 7: two deals that differ only in the hidden cards give the same
/// text up to the first difference.
#[test]
fn hidden_cards_change_nothing_the_learner_is_told() {
    let mut compared = 0;
    for seed in 28_010..28_016 {
        let (whole, record) = played(seed);
        let actions: Vec<Action> = whole.full().actions().collect();
        // The learner's decision in the middle of the card play.
        let mut game = Game::with_rules(
            &Deal::from_seed(seed),
            whole.public().dealer(),
            [0; 4],
            Rules::DEFAULT,
        );
        let mut k = 0;
        while game.to_act() != Some(USER)
            || game.public().tricks().len() < 4
            || game.legal_actions().len() < 2
        {
            game.apply(actions[k]).unwrap();
            k += 1;
            if k == actions.len() {
                break;
            }
        }
        if k == actions.len() {
            continue;
        }
        let redrawn = Redrawer::from_view(game.public(), game.private(USER))
            .draw(seed)
            .unwrap();
        let mut other = redrawn.game;
        assert_ne!(other.full().hands(), game.full().hands());
        other.apply(actions[k]).unwrap();
        finish(&mut other);
        let twin = Record::of_entered(&redrawn.deal, USER, CardSet::EMPTY, &other)
            .unwrap()
            .to_json();
        let (mut a, mut b) = (
            LessonDeal::new(&record).unwrap(),
            LessonDeal::new(&twin).unwrap(),
        );
        for _ in 0..k {
            assert_eq!(a.state(), b.state());
            a.step().unwrap();
            b.step().unwrap();
        }
        assert_eq!(a.state(), b.state());
        let thought = [slot(actions[k])];
        assert_eq!(a.judge(&model(), &thought), b.judge(&model(), &thought));
        compared += 1;
    }
    assert!(compared >= 3, "only {compared} deals");
}

#[test]
fn a_record_that_does_not_replay_is_refused() {
    let (_, record) = played(28_001);
    let broken = record.replacen("\"chosen\":", "\"chosen\":15", 1);
    assert!(LessonDeal::new(&broken).is_err());
    assert!(LessonDeal::new("{}").is_err());
}

/// The twin of the app's lesson "varovanje-monda" for its own test: the same
/// first deal up to and with the first step, other hidden cards after it.
/// Run with `TAROK_WRITE_TWIN=1` to write it anew.
#[test]
fn the_twin_deal_of_the_app_test_is_fresh() {
    let app = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let lesson = std::fs::read_to_string(app.join("src/lessons/varovanje-monda.json")).unwrap();
    let lesson: serde_json::Value = serde_json::from_str(&lesson).unwrap();
    let first = &lesson["deals"][0];
    let k = first["steps"][0]["decision"].as_u64().unwrap() as usize;
    let record = Record::from_json(&first["record"].to_string()).unwrap();
    let whole = record.replay().unwrap();
    let actions: Vec<Action> = whole.full().actions().collect();
    let public = whole.public();
    let mut game = Game::with_rules(
        &record.deal().unwrap(),
        public.dealer(),
        public.radelci(),
        public.rules(),
    );
    for &a in &actions[..k] {
        game.apply(a).unwrap();
    }
    let redrawn = Redrawer::from_view(game.public(), game.private(USER))
        .draw(28_001)
        .unwrap();
    let mut other = redrawn.game;
    assert_ne!(other.full().hands(), game.full().hands());
    other.apply(actions[k]).unwrap();
    finish(&mut other);
    let twin = Record::of_entered(&redrawn.deal, USER, CardSet::EMPTY, &other)
        .unwrap()
        .to_json();
    let path = app.join("tests/unit/lesson-twin.json");
    if std::env::var_os("TAROK_WRITE_TWIN").is_some() {
        std::fs::write(&path, format!("{twin}\n")).unwrap();
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(kept.trim_end(), twin, "run with TAROK_WRITE_TWIN=1");
}

fn loaded() -> LoadedModel {
    LoadedModel {
        model: model(),
        name: "tarok-c6".into(),
        sha256: "test".into(),
    }
}

/// Spec 051, criterion 5: ten fresh hands, each at the learner's first bid
/// with a choice, after the bids of the seats before them.
#[test]
fn a_bidding_hand_waits_for_the_learners_first_bid() {
    let mut hands = Vec::new();
    let mut before = [0usize; 4];
    for n in 0..10 {
        let mut deal = LessonDeal::bidding(51_005, n, loaded()).unwrap();
        let state = deal.state();
        assert_eq!(state.view.phase, "bidding");
        assert_eq!(state.view.to_act, Some(USER.index() as u8));
        assert!(state.legal.len() > 1);
        assert!(state.decision < 4, "one bid at most of each seat before");
        assert!(!state.is_over);
        before[state.decision as usize] += 1;
        // Nothing goes on from here; the agent's word is as at the table.
        let answer = deal.judge(&model(), &[state.legal[0]]).unwrap();
        assert_eq!(answer.stored, None);
        assert_eq!(answer.judgement.explanation.level, Some("user"));
        assert_eq!(deal.step(), Err(TableError::Over));
        assert_eq!(deal.state(), state);
        let e = &answer.judgement.explanation;
        let why = deal.why(&model(), e.choice, Some(state.legal[0])).unwrap();
        assert_eq!(why.decision, state.decision);
        // The same hand again, on every device.
        assert_eq!(
            LessonDeal::bidding(51_005, n, loaded()).unwrap().state(),
            state
        );
        hands.push(state.view.hand.clone());
    }
    assert!(before.iter().filter(|&&n| n > 0).count() >= 3, "{before:?}");
    hands.sort();
    hands.dedup();
    assert_eq!(hands.len(), 10);
}
