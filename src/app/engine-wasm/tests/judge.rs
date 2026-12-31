//! Spec 026, criteria 4 to 7 (native half): `judge` at the live session and
//! `judgeRecord` on a finished deal. The model is the release
//! `models/tarok-c6`. The Node test is `tests/unit/judge-engine.test.ts`.

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::swapped;
use tarok_bots::{Bot, BotView, Model, RuleBot};
use tarok_engine::{Action, Game, Phase, Rules, Seat};
use tarok_wasm::explain::{Explanation, explain_game};
use tarok_wasm::judge::{Judgement, RecordJudge, judge_game, judge_record};
use tarok_wasm::parity::Picker;
use tarok_wasm::{
    Level, LoadedModel, Session, SessionError, TableError, USER, deal_seed, first_dealer,
};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        // As `NetModel` loads it in the module.
        Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
    }))
}

fn session(seed: u64, level: Level, rules: Rules) -> Session {
    let loaded = LoadedModel {
        model: model(),
        name: "tarok-c6".into(),
        sha256: "test".into(),
    };
    Session::new_under(seed, level, Some(loaded), 0, rules).unwrap()
}

fn rule_slot(game: &Game) -> u16 {
    let seat = game.to_act().unwrap();
    let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
    RuleBot::new().act(&view).action.slot() as u16
}

fn apply(game: &mut Game, slot: u16) {
    game.apply(Action::from_slot(usize::from(slot)).unwrap())
        .unwrap();
}

/// What the rule bot would do now: one action, or its whole discard set.
fn wanted(game: &Game) -> Vec<u16> {
    let mut copy = game.clone();
    let mut slots = vec![rule_slot(&copy)];
    while game.phase() == Phase::Discard {
        apply(&mut copy, *slots.last().unwrap());
        if copy.phase() != Phase::Discard {
            break;
        }
        slots.push(rule_slot(&copy));
    }
    slots
}

fn index(game: &Game) -> usize {
    game.full().action_slots().len()
}

fn explained(game: &Game) -> Explanation {
    let m = model();
    explain_game(&m, &mut m.new_seat(), game, index(game), None).unwrap()
}

fn judged(game: &Game, slots: &[u16]) -> Result<Judgement, TableError> {
    let m = model();
    judge_game(&m, &mut m.new_seat(), game, index(game), None, slots)
}

/// Plays a deal with the rule bot's actions at the user's seat and gives
/// `see` every decision of the user before it is made, a discard set once.
fn play(s: &mut Session, mut see: impl FnMut(&mut Session, &[u16])) {
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let slots = wanted(s.table().game());
            see(s, &slots);
            for slot in slots {
                s.apply_user(slot).unwrap();
            }
        } else {
            s.bot_step().unwrap();
        }
    }
}

/// Criteria 4 and 5: one slot gives the numbers of `explain`, bit for bit.
/// The judgement changes neither the game, the snapshot nor the hints.
#[test]
fn c04_c05_one_action_equals_explain_and_changes_nothing() {
    let m = model();
    let mut phases = BTreeSet::new();
    for seed in 0..8u64 {
        let mut s = session(seed, Level::Rules, Rules::DEFAULT);
        play(&mut s, |s, slots| {
            let before = s.snapshot().to_json();
            let j = s.judge(&m, slots).unwrap();
            assert!(s.hints().is_empty());
            assert_eq!(s.snapshot().to_json(), before);
            let mut e = explained(s.table().game());
            e.level = Some("user");
            e.taken = Some(j.steps[0].slot);
            assert_eq!(j.explanation, e);
            assert_eq!(j.steps.len(), slots.len());
            let (first, of) = (j.steps[0], |slot| {
                *e.actions.iter().find(|a| a.slot == slot).unwrap()
            });
            assert_eq!(first.q.to_bits(), of(first.slot).q.to_bits());
            assert_eq!(first.pi.to_bits(), of(first.slot).pi.to_bits());
            assert_eq!(first.choosable, of(first.slot).choosable);
            assert_eq!(first.choice, e.choice);
            assert_eq!(first.choice_q.to_bits(), of(e.choice).q.to_bits());
            phases.insert(e.phase);
            // Every other legal action is judged alike, and the hint after
            // it has the bits of a first one.
            if j.own_set.is_none() {
                for a in &e.actions {
                    let other = s.judge(&m, &[a.slot]).unwrap().steps[0];
                    assert_eq!((other.slot, other.pi, other.q), (a.slot, a.pi, a.q));
                }
            }
        });
    }
    assert_eq!(phases.len(), 7, "{phases:?}");
}

/// Criterion 5: each step of a discard set equals `explain` on a copy that
/// made the earlier discards. The order of the set does not matter, and the
/// network's own set has no gap.
#[test]
fn c05_a_discard_set_equals_explain_after_each_card() {
    let (mut sets, mut other, mut own) = (0, 0, 0);
    for seed in 0..60u64 {
        let mut s = session(seed, Level::Rules, Rules::DEFAULT);
        play(&mut s, |s, slots| {
            let game = s.table().game();
            if game.phase() != Phase::Discard {
                return;
            }
            sets += 1;
            let j = judged(game, slots).unwrap();
            let mut copy = game.clone();
            let mut left: BTreeSet<u16> = slots.iter().copied().collect();
            for step in &j.steps {
                let e = explained(&copy);
                let a = *e.actions.iter().find(|a| a.slot == step.slot).unwrap();
                let choice = e.actions.iter().find(|a| a.slot == e.choice).unwrap();
                assert_eq!((step.pi, step.q), (a.pi, a.q), "seed {seed}");
                assert_eq!((step.choice, step.choice_q), (e.choice, choice.q));
                // The agent's card if it is left, else the most likely one.
                assert_eq!(step.slot == e.choice, left.contains(&e.choice));
                assert!(
                    step.slot == e.choice
                        || e.actions
                            .iter()
                            .all(|b| !left.contains(&b.slot) || b.pi <= a.pi)
                );
                assert!(left.remove(&step.slot));
                apply(&mut copy, step.slot);
            }
            assert!(left.is_empty());
            let reversed: Vec<u16> = slots.iter().rev().copied().collect();
            assert_eq!(judged(game, &reversed).unwrap(), j);
            // Its own set, in rising order.
            let chain = explained(game).discard_chain.unwrap();
            let mut cards: Vec<u8> = chain.iter().map(|l| l.card).collect();
            let agents: Vec<u16> = cards
                .iter()
                .map(|&c| {
                    let card = tarok_engine::Card::from_index(c).unwrap();
                    Action::Discard(card).slot() as u16
                })
                .collect();
            cards.sort_unstable();
            assert_eq!(j.own_set.as_ref(), Some(&cards));
            let mine = judged(game, &agents).unwrap();
            assert!(mine.steps.iter().all(|s| s.slot == s.choice));
            let set: BTreeSet<u16> = slots.iter().copied().collect();
            if agents.iter().all(|a| set.contains(a)) {
                own += 1;
            } else {
                other += 1;
            }
        });
    }
    assert!(
        sets >= 8 && other >= 4,
        "{sets} sets, {own} own, {other} other"
    );
}

/// Criterion 4: an announcement that the network makes later in the same
/// turn is marked; "naprej", and one it never makes, are not.
#[test]
fn c04_an_announcement_in_another_order() {
    let m = model();
    let (mut later, mut never) = (0, 0);
    for seed in 0..400u64 {
        let mut s = session(seed, Level::Rules, Rules::DEFAULT);
        while !s.table().is_over() && s.table().game().phase() != Phase::Play {
            if s.table().to_act() != Some(USER) {
                s.bot_step().unwrap();
                continue;
            }
            let game = s.table().game();
            if game.phase() == Phase::Announcements {
                // The network's whole turn, by `explain` on a copy.
                let mut copy = game.clone();
                let mut turn = Vec::new();
                while copy.to_act() == Some(USER) && copy.phase() == Phase::Announcements {
                    turn.push(explained(&copy).choice);
                    apply(&mut copy, *turn.last().unwrap());
                }
                let done = Action::Done.slot() as u16;
                for a in explained(game).actions {
                    let j = s.judge(&m, &[a.slot]).unwrap();
                    let expect = a.slot != done && turn[1..].contains(&a.slot);
                    assert_eq!(j.same_later, expect, "seed {seed}, slot {}", a.slot);
                    later += usize::from(expect);
                    never += usize::from(a.slot != done && !turn.contains(&a.slot));
                }
            }
            for slot in wanted(s.table().game()) {
                s.apply_user(slot).unwrap();
            }
        }
        if later >= 1 && never >= 20 {
            return;
        }
    }
    panic!("{later} later, {never} never");
}

/// Criterion 4: an illegal action and an illegal set are refused, and the
/// session goes on as before.
#[test]
fn c04_the_refusals() {
    let m = model();
    let mut s = session(11, Level::Rules, Rules::DEFAULT);
    let mut sets = 0;
    for seed in 0..60u64 {
        let mut s = session(seed, Level::Rules, Rules::DEFAULT);
        play(&mut s, |s, slots| {
            // Every decision of one deal, then the discard sets only.
            if seed > 0 && slots.len() == 1 {
                return;
            }
            let legal = s.table().legal();
            let bad = (0..160).find(|b| !legal.contains(b)).unwrap();
            let refused = |s: &mut Session, slots: &[u16]| {
                let got = s.judge(&m, slots);
                assert!(
                    matches!(got, Err(SessionError::Table(TableError::Illegal { .. }))),
                    "{slots:?}: {got:?}"
                );
            };
            let before = s.snapshot().to_json();
            refused(s, &[]);
            refused(s, &[bad]);
            if slots.len() > 1 {
                sets += 1;
                refused(s, &slots[1..]); // too few
                refused(s, &vec![slots[0]; slots.len()]); // one card twice
                let mut wrong = slots.to_vec();
                wrong[0] = bad;
                refused(s, &wrong);
            } else {
                refused(s, &[slots[0], slots[0]]);
            }
            assert_eq!(s.snapshot().to_json(), before);
            // The cache was dropped; the next answer is whole.
            let mut e = explained(s.table().game());
            (e.level, e.taken) = (Some("user"), None);
            let mut j = s.judge(&m, slots).unwrap();
            j.explanation.taken = None;
            assert_eq!(j.explanation, e);
        });
        if sets >= 3 {
            break;
        }
    }
    assert!(sets >= 3);
    while s.table().to_act() == Some(USER) {
        let slot = rule_slot(s.table().game());
        s.apply_user(slot).unwrap();
    }
    assert!(matches!(
        s.judge(&m, &[0]),
        Err(SessionError::Table(TableError::NotYourTurn))
    ));
    play(&mut s, |_, _| {});
    assert!(matches!(
        s.judge(&m, &[0]),
        Err(SessionError::Table(TableError::Over))
    ));
}

/// Criterion 6: on finished deals the record gives what the live session
/// gave, for every decision of the user, in order.
#[test]
fn c06_judge_record_equals_judge_live() {
    let m = model();
    let mut sets = 0;
    for (seed, rules) in [
        (11u64, Rules::DEFAULT),
        (12, Rules::DEFAULT),
        (13, Rules::preset("taroknet").unwrap()),
        (2, Rules::DEFAULT),
        (5, Rules::DEFAULT),
        (8, Rules::DEFAULT),
    ] {
        let mut s = session(seed, Level::Rules, rules);
        let mut live = Vec::new();
        play(&mut s, |s, slots| live.push(s.judge(&m, slots).unwrap()));
        let record = s.table().result().unwrap().record;
        let after = judge_record(&m, &record, USER).unwrap();
        assert_eq!(after, live, "seed {seed}");
        // Spec 051, criterion 12: one decision at a time gives the same.
        let mut one = RecordJudge::new(Arc::clone(&m), &record, USER).unwrap();
        for j in &after {
            assert_eq!(&one.next().unwrap().unwrap(), j);
        }
        assert!(one.next().is_none());
        assert!(one.next().is_none());
        sets += live.iter().filter(|j| j.steps.len() > 1).count();
        // Another seat: its own decisions, nobody named.
        let bot = judge_record(&m, &record, Seat::ALL[2]).unwrap();
        assert!(bot.len() >= 12);
        assert!(
            bot.iter()
                .all(|j| j.explanation.seat == 2 && j.explanation.level.is_none())
        );
    }
    assert!(sets >= 1, "no discard set in these deals");
    assert!(judge_record(&m, "{}", USER).is_err());
}

/// Criterion 7: the information rule. A game with the hidden cards dealt
/// again gives the same answer.
#[test]
fn c07_judge_does_not_depend_on_hidden_cards() {
    let mut pick = Picker::new(26_007);
    let mut differing = 0;
    let mut phases = BTreeSet::new();
    for n in 0..40u64 {
        let mut s = session(n, Level::Rules, Rules::DEFAULT);
        play(&mut s, |s, slots| {
            let game = s.table().game();
            if game.phase() == Phase::Play && !index(game).is_multiple_of(3) {
                return;
            }
            let other = swapped(game, deal_seed(n, 1), first_dealer(n), [0; 4], &mut pick);
            if let Some(alt) = other
                && alt.full().hands() != game.full().hands()
            {
                assert_eq!(judged(game, slots).unwrap(), judged(&alt, slots).unwrap());
                differing += 1;
                phases.insert(format!("{:?}", game.phase()));
            }
        });
    }
    assert!(differing >= 100, "{differing}");
    assert_eq!(phases.len(), 7, "{phases:?}");
}
