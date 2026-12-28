//! Spec 028, criteria 1, 3 and 4: the tool that finds the steps of the
//! lessons, and the check of a lesson file. Written from the criteria
//! before the code (D73).

mod common;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::view_of;
use serde_json::{Value, json};
use tarok_bots::lessons::{
    Candidate, FORMAT, Finder, LEARNER, Lesson, SHIPPED, Topic, agent_gain, choice_of, read_lesson,
    support,
};
use tarok_bots::{Model, OneDecision};
use tarok_engine::record::Record;
use tarok_engine::{Action, Bonus, Card, CardSet, Game, Phase, Rules};

fn load(name: &str) -> Arc<Model> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../models/{name}/model.safetensors"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
}

/// The shipped model and the two of reading 8.
const MODELS: [&str; 3] = [SHIPPED, "tarok-c1", "tarok-c3"];

fn models() -> &'static Vec<Arc<Model>> {
    static LOADED: OnceLock<Vec<Arc<Model>>> = OnceLock::new();
    LOADED.get_or_init(|| MODELS.map(load).to_vec())
}

const SEED: u64 = 9_028;

/// Few draws in the self-play: the test asks for the rules of the tool, not
/// for good lessons.
fn finder(topics: &[Topic]) -> Finder {
    Finder {
        shipped: Arc::clone(&models()[0]),
        also: models()[1..].to_vec(),
        topics: topics.to_vec(),
        seed: SEED,
        play_draws: 8,
        check_draws: 128,
        agent_draws: 4,
    }
}

fn found() -> &'static Vec<Candidate> {
    static FOUND: OnceLock<Vec<Candidate>> = OnceLock::new();
    FOUND.get_or_init(|| finder(&Topic::ALL).run(0..60).candidates)
}

/// The game of a record before its decision `k`.
fn at(record: &Record, k: usize) -> Game {
    let whole = record.replay().unwrap();
    let public = whole.public();
    let mut game = Game::with_rules(
        &record.deal().unwrap(),
        public.dealer(),
        public.radelci(),
        public.rules(),
    );
    for action in whole.full().actions().take(k) {
        game.apply(action).unwrap();
    }
    game
}

/// Criterion 1: the same file twice.
#[test]
fn a_seeded_run_gives_the_same_file_twice() {
    let topics = Topic::ALL;
    let one = finder(&topics).run(0..12);
    let two = finder(&topics).run(0..12);
    assert_eq!(one.to_json().to_string(), two.to_json().to_string());
    // The parts of a run are the run: no deal depends on another.
    let mut parts = finder(&topics).run(0..5).candidates;
    parts.extend(finder(&topics).run(5..12).candidates);
    assert_eq!(parts, one.candidates);
}

/// Criterion 1 and readings 3 and 8.
#[test]
fn every_candidate_is_a_clear_move_of_the_learner() {
    assert!(!found().is_empty(), "no candidate in 60 deals");
    for c in found() {
        let record = Record::from_json(&c.record).unwrap();
        let game = at(&record, c.decision);
        assert_eq!(game.to_act(), Some(LEARNER));
        let legal = game.legal_actions();
        assert!(legal.contains(c.taught) && legal.contains(c.wrong) && c.taught != c.wrong);
        assert_eq!(
            usize::from(record.decisions[c.decision].chosen),
            c.taught.slot(),
            "the stored move is the taught one"
        );
        assert!(c.share >= 0.5);
        assert!(c.gain - 1.96 * c.error > 0.0, "{c:?}");
        let view = view_of(&game);
        for model in models() {
            assert_eq!(choice_of(model, &view), c.taught, "a model plays another");
        }
        let p = OneDecision::whole(&models()[0], &view)
            .unwrap()
            .probabilities()
            .into_iter()
            .find(|(a, _)| *a == c.taught)
            .unwrap()
            .1;
        assert!((p - c.share).abs() < 1e-9);
    }
}

/// Reading 3 for the pagat: the rule bot throws the pagat away, so its
/// playouts call every announcement a loss. The agent's own play must judge
/// it. Here the learner holds eleven taroks.
#[test]
fn an_announced_pagat_is_judged_by_the_agents_own_play() {
    let model = &models()[0];
    let (_, deal, dealer) = tarok_bots::arena::deal_of(28_001, 149);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
    let announce = Action::Announce(Bonus::PagatUltimo);
    while !(game.phase() == Phase::Announcements && game.to_act() == Some(LEARNER)) {
        let action = choice_of(model, &view_of(&game));
        game.apply(action).unwrap();
    }
    let view = view_of(&game);
    assert!((view.own().hand() & CardSet::TAROKS).len() == 11);
    assert!(view.own().hand().contains(Card::PAGAT));
    assert_eq!(choice_of(model, &view), announce);

    let rule = tarok_bots::search::evaluate(&view, &[announce, Action::Done], 64, 1).means();
    assert!(
        rule[0] < rule[1],
        "the reason for the agent's play: {rule:?}"
    );
    let (gain, error) = agent_gain(model, &view, announce, Action::Done, 12, 1).unwrap();
    assert!(gain - 1.96 * error > 0.0, "{gain} ± {error}");
    // The same stream gives the same number.
    assert_eq!(
        agent_gain(model, &view, announce, Action::Done, 12, 1),
        Some((gain, error))
    );
}

/// Each topic's candidates are about the topic, as the learner sees it.
#[test]
fn a_candidate_belongs_to_its_topic() {
    use tarok_engine::{Card, Contract, PublicPartner};
    for c in found() {
        let game = at(&Record::from_json(&c.record).unwrap(), c.decision);
        let (public, own) = (game.public(), game.private(LEARNER));
        match c.topic {
            Topic::Counting => {
                assert!(public.current_trick().is_empty() && public.tricks().len() >= 5);
                let tarok = |a: Action| matches!(a, Action::Play(card) if card.is_tarok());
                assert_ne!(tarok(c.taught), tarok(c.wrong));
            }
            Topic::King => {
                assert_eq!(public.partner(), PublicPartner::NotKnown);
                assert!(!own.is_called_partner());
                assert!(!own.hand().contains(public.called_king().unwrap()));
            }
            Topic::Mond => {
                assert!(own.hand().contains(Card::MOND) && !own.hand().contains(Card::SKIS));
                let mond = Action::Play(Card::MOND);
                assert!((c.taught == mond) != (c.wrong == mond));
            }
            Topic::Klop => {
                assert_eq!(public.contract(), Some(Contract::Klop));
                assert_eq!(game.phase(), Phase::Play);
            }
            Topic::Pagat => {
                let announce = Action::Announce(Bonus::PagatUltimo);
                let holds = own.hand().contains(Card::PAGAT);
                if game.phase() == Phase::Announcements {
                    assert!(holds);
                    assert!((c.taught == announce) != (c.wrong == announce));
                } else {
                    assert!(public.announced(Bonus::PagatUltimo).is_some());
                    assert!(public.current_trick().is_empty());
                    assert_eq!(c.kind == "defends", holds);
                }
            }
            Topic::CalledSuit => {
                assert!(public.current_trick().is_empty());
                assert!(public.declarer() != Some(LEARNER) && !own.is_called_partner());
                let suit = public.called_suit();
                let called = |a: Action| matches!(a, Action::Play(card) if suit.is_some() && card.suit() == suit);
                assert!(called(c.taught) != called(c.wrong));
            }
        }
    }
}

#[test]
fn the_topics_have_names_and_come_back_from_them() {
    for topic in Topic::ALL {
        assert_eq!(Topic::from_name(topic.name()), Some(topic));
    }
    assert_eq!(Topic::from_name("berac"), None);
}

/// A lesson file made of the first candidate.
fn lesson_json() -> Value {
    let c = &found()[0];
    let record: Value = serde_json::from_str(&c.record).unwrap();
    json!({
        "format": FORMAT,
        "id": "test",
        "engine_version": tarok_engine::VERSION,
        "model": SHIPPED,
        "rules": "default",
        "deals": [{
            "record": record,
            "steps": [
                {"decision": c.decision, "ask": "taroksOut"},
                {"decision": c.decision, "ask": "move", "wrong": c.wrong.slot()},
            ],
        }],
    })
}

fn read(v: &Value) -> Result<Lesson, String> {
    read_lesson(&v.to_string())
}

/// Criterion 3: what the check refuses.
#[test]
fn the_check_takes_a_good_lesson_and_names_what_is_wrong() {
    let good = lesson_json();
    let lesson = read(&good).unwrap();
    assert_eq!(lesson.steps(), 2);
    let k = found()[0].decision;
    let decisions = good["deals"][0]["record"]["decisions"].as_array().unwrap();
    let other = (0..decisions.len())
        .find(|&i| decisions[i]["seat"] != json!(LEARNER.index()))
        .unwrap();

    let refuses = |what: &str, change: &dyn Fn(&mut Value)| {
        let mut bad = good.clone();
        change(&mut bad);
        let why = read(&bad).expect_err(what);
        assert!(why.contains(what), "{what}: {why}");
    };
    refuses("not the learner's decision", &|v| {
        v["deals"][0]["steps"][0]["decision"] = json!(other);
    });
    refuses("no decision", &|v| {
        v["deals"][0]["steps"][1]["decision"] = json!(9_999);
    });
    refuses("the record", &|v| {
        // A stored move that is not legal.
        v["deals"][0]["record"]["decisions"][k]["chosen"] = json!(159);
    });
    refuses("the wrong move", &|v| {
        let chosen = v["deals"][0]["record"]["decisions"][k]["chosen"].clone();
        v["deals"][0]["steps"][1]["wrong"] = chosen;
    });
    refuses("the wrong move", &|v| {
        v["deals"][0]["steps"][1]["wrong"] = json!(0);
    });
    refuses("cannot ask", &|v| {
        v["deals"][0]["steps"][0]["ask"] = json!("kings");
    });
    refuses("order", &|v| {
        v["deals"][0]["steps"].as_array_mut().unwrap().reverse();
    });
    refuses("format", &|v| v["format"] = json!("x"));
    refuses("rules", &|v| v["rules"] = json!("pagat"));
    refuses("no deal", &|v| v["deals"] = json!([]));
    refuses("no step", &|v| v["deals"][0]["steps"] = json!([]));
}

/// Criterion 4: the list of the steps that a model no longer supports.
#[test]
fn the_support_names_the_steps_a_model_plays_otherwise() {
    let lesson = read(&lesson_json()).unwrap();
    let steps = support(&lesson, &models()[0]).unwrap();
    assert_eq!(steps.len(), 1, "a number has no move to support");
    assert!(steps[0].holds());

    // The same step with another stored card: the rest of the deal is played
    // by the first legal action, so the record is a true one.
    let c = &found()[0];
    let record = Record::from_json(&c.record).unwrap();
    let mut game = at(&record, c.decision);
    game.apply(c.wrong).unwrap();
    while game.phase() != Phase::Over {
        let first = game.legal_actions().iter().next().unwrap();
        game.apply(first).unwrap();
    }
    let other = Record::of_game(record.seed.parse().unwrap(), &game).unwrap();
    let mut v = lesson_json();
    v["deals"][0]["record"] = serde_json::from_str(&other.to_json()).unwrap();
    v["deals"][0]["steps"][1]["wrong"] = json!(c.taught.slot());
    let steps = support(&read(&v).unwrap(), &models()[0]).unwrap();
    assert!(!steps[0].holds());
    assert_eq!(steps[0].plays, c.taught);
}

/// Reading 8 with the search of D384: the one step of the app's lessons that
/// an older model no longer plays, as (lesson, model, deal, decision). The
/// steps were chosen with the search before it.
const OLDER_PLAYS_OTHERWISE: [(&str, &str, usize, usize); 1] =
    [("kje-je-kralj", "tarok-c1", 0, 26)];

/// Criteria 3 and 4 on the lessons of the app. The list must be empty for
/// the shipped model.
#[test]
fn the_lessons_of_the_app_replay_and_the_shipped_model_plays_them() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src/lessons");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 6, "the six lessons of the spec");
    for file in files {
        let name = file.file_stem().unwrap().to_string_lossy().to_string();
        let lesson = read_lesson(&std::fs::read_to_string(&file).unwrap())
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(lesson.id, name);
        assert_eq!(lesson.model, SHIPPED, "{name}: made for another model");
        assert!((3..=5).contains(&lesson.steps()), "{name}: 3 to 5 steps");
        // Reading 8: the two older models play the taught moves too, but one.
        for (model, of) in models().iter().zip(MODELS) {
            for step in support(&lesson, model).unwrap() {
                let known = OLDER_PLAYS_OTHERWISE.contains(&(&name, of, step.deal, step.decision));
                assert_eq!(step.holds(), !known, "{name}, {of}: {step:?}");
            }
        }
    }
}
