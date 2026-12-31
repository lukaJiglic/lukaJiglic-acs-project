//! Spec 040, criteria 2, 7 and 9 (native half): the bots, the hint, the
//! coach, the adviser, the grades and the review choose the same card for
//! the same view, and the panel says how it was found. Since D384 that card
//! comes from draws that fit the network's guess (spec 044).

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::net::ChoiceRule;
use tarok_bots::{Bot, BotView, Key, Letter, Model, NetBot};
use tarok_engine::{Contract, Phase, Rules, Seat};
use tarok_wasm::explain::{Explanation, explain_game, explain_record};
use tarok_wasm::judge::judge_record;
use tarok_wasm::table::Net;
use tarok_wasm::{Level, LoadedModel, Session, USER};

/// As `NetModel` loads it in the module.
fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
    }))
}

fn session(seed: u64, temperature: u16) -> Session {
    let loaded = LoadedModel {
        model: model(),
        name: "tarok-c6".into(),
        sha256: "test".into(),
    };
    Session::new_under(seed, Level::Net, Some(loaded), temperature, Rules::DEFAULT).unwrap()
}

#[test]
fn c07_only_the_strongest_step_searches() {
    let rule = |temperature| {
        Net {
            model: model(),
            temperature,
        }
        .rule()
    };
    assert_eq!(rule(0), ChoiceRule::AGENT);
    assert_eq!(ChoiceRule::agent_of(&model()).name(), "likely-512-0.5");
    assert_eq!(rule(150), ChoiceRule::Tempered(150));
    assert_eq!(rule(300), ChoiceRule::Tempered(300));
}

/// What `play` says must fit the choice it belongs to.
fn check(e: &Explanation) {
    let several = e.phase == "play" && e.actions.len() > 1;
    assert_eq!(e.play.is_some(), several);
    let Some(play) = &e.play else { return };
    assert!(e.actions.iter().any(|a| a.slot == e.choice));
    assert_eq!(play.decider == "network", play.network == e.choice);
    assert!(play.better + play.worse <= play.draws);
    // Spec 044: the guess is used outside klop and berač, where a hand was dealt.
    let contract = Contract::ALL[usize::from(e.contract.unwrap())];
    assert_eq!(play.guessed, play.draws > 0 && !contract.is_negative());
    if play.draws > 0 {
        assert_eq!(play.cards.len(), e.actions.len());
        assert!(
            play.cards
                .iter()
                .zip(&e.actions)
                .all(|(c, a)| c.slot == a.slot)
        );
        let own = play.cards.iter().find(|c| c.slot == e.choice).unwrap();
        assert_eq!((own.loss, own.error), (0.0, 0.0));
    }
    if play.network == e.choice {
        assert_eq!((play.better, play.worse), (0, 0));
    }
}

/// Criterion 9: at every card of 30 deals of the level, the bot that sits
/// there, the hint on the same view and the review give one card. The user
/// plays the hint, so the coach and the grades agree with every move.
fn one_view_one_card(deals: u64) {
    let (mut cards, mut changed, mut points) = (0u64, 0u64, 0u64);
    for seed in 0..deals {
        let mut s = session(40_900 + seed, 0);
        let m = model();
        let mut seen: Vec<Explanation> = Vec::new();
        while !s.table().is_over() {
            let game = s.table().game().clone();
            let k = game.full().action_slots().len();
            let seat = game.to_act().unwrap();
            let name = (seat == USER).then_some("user");
            let e = explain_game(&m, &mut m.new_seat(), &game, k, name).unwrap();
            check(&e);
            if seat == USER {
                let hint = s.explain(&m).unwrap();
                assert_eq!(hint.to_json(), e.to_json(), "the hint");
                let mut fresh = NetBot::with_rule(
                    Arc::clone(&m),
                    Key {
                        seed: 1,
                        deal: 2,
                        seat: 3,
                        letter: Letter::B,
                    },
                    ChoiceRule::AGENT,
                );
                let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
                // Another key: the draws come from the view alone.
                assert_eq!(fresh.act(&view).action.slot() as u16, hint.choice);
                let j = s.judge(&m, &[hint.choice]);
                if game.phase() != Phase::Discard {
                    assert_eq!(j.unwrap().explanation.choice, hint.choice);
                }
                s.apply_user(hint.choice).unwrap();
            } else {
                assert_eq!(s.bot_step().unwrap().slot, e.choice, "the bot");
            }
            if let Some(p) = &e.play {
                cards += 1;
                changed += u64::from(p.decider == "search");
                points += u64::from(p.decider == "points");
            }
            seen.push(e);
        }
        if seed < 2 {
            let record = s.table().result().unwrap().record;
            for (k, live) in seen.iter().enumerate() {
                let again = explain_record(&m, &record, k, None).unwrap();
                assert_eq!(again.choice, live.choice);
                assert_eq!(again.play, live.play, "the review");
            }
            for seat in Seat::ALL {
                for j in judge_record(&m, &record, seat).unwrap() {
                    let live = &seen[j.explanation.decision as usize];
                    assert_eq!(j.explanation.play, live.play, "the grades");
                    assert_eq!(Some(live.choice), j.explanation.taken);
                }
            }
        }
    }
    println!("{cards} cards, the search changed {changed}, the points rule {points}");
    assert!(
        cards > 25 * deals && changed > deals,
        "{cards} {changed} {points}"
    );
}

#[test]
fn c02_c09_one_view_one_card() {
    one_view_one_card(4);
}

#[test]
#[ignore = "the 30 deals of the criterion; run by hand, in the spec's results"]
fn c02_c09_one_view_one_card_over_30_deals() {
    one_view_one_card(30);
}
