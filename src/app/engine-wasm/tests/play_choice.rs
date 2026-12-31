//! Spec 040, criteria 2, 7 and 9 (native half): the bots, the hint, the
//! coach, the adviser, the grades and the review choose the same card for
//! the same view, and the panel says how it was found. Since D384 that card
//! comes from draws that fit the network's guess (spec 044).

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::net::ChoiceRule;
use tarok_bots::{Bot, BotView, Key, Letter, Model, NetBot};
use tarok_engine::{Action, Card, Contract, Deal, Game, Phase, Rules, Seat};
use tarok_wasm::explain::{ActionView, Explanation, explain_game, explain_record};
use tarok_wasm::judge::{judge_game, judge_record};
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

/// An agent with a belief network, which searches at the talon pick and the
/// discards too (spec 047).
fn with_belief() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let at = |file: &str| {
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../models/tarok-c7");
            std::fs::read(dir.join(file)).unwrap()
        };
        let model = Model::from_bytes(&at("model.safetensors")).unwrap();
        let model = model.with_home_suits();
        Arc::new(model.with_belief(&at("belief.safetensors")).unwrap())
    }))
}

fn session(m: &Arc<Model>, seed: u64, temperature: u16) -> Session {
    let loaded = LoadedModel {
        model: Arc::clone(m),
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
fn check(e: &Explanation, belief: bool) {
    let searched = e.phase == "play" || belief && ["talonPick", "discard"].contains(&e.phase);
    assert_eq!(e.play.is_some(), searched && e.actions.len() > 1);
    let Some(play) = &e.play else { return };
    assert!(e.actions.iter().any(|a| a.slot == e.choice));
    assert_eq!(play.decider == "network", play.network == e.choice);
    assert!(play.better + play.worse <= play.draws);
    // Spec 044: the guess is used outside klop and berač, where a hand was dealt.
    let contract = Contract::ALL[usize::from(e.contract.unwrap())];
    let guess = e.phase == "play" && !contract.is_negative();
    assert_eq!(play.guessed, play.draws > 0 && guess);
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
fn one_view_one_card(m: &Arc<Model>, deals: u64) -> [u64; 2] {
    let belief = m.belief().is_some();
    // Of the talon picks and discards: searched, and changed by the search.
    let mut ahead = [0u64; 2];
    let (mut cards, mut changed, mut points) = (0u64, 0u64, 0u64);
    for seed in 0..deals {
        let mut s = session(m, 40_900 + seed, 0);
        let mut seen: Vec<Explanation> = Vec::new();
        while !s.table().is_over() {
            let game = s.table().game().clone();
            let k = game.full().action_slots().len();
            let seat = game.to_act().unwrap();
            let name = (seat == USER).then_some("user");
            let e = explain_game(m, &mut m.new_seat(), &game, k, name).unwrap();
            check(&e, belief);
            if seat == USER {
                let hint = s.explain(m).unwrap();
                assert_eq!(hint.to_json(), e.to_json(), "the hint");
                let mut fresh = NetBot::with_rule(
                    Arc::clone(m),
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
                let j = s.judge(m, &[hint.choice]);
                if game.phase() != Phase::Discard {
                    assert_eq!(j.unwrap().explanation.choice, hint.choice);
                }
                s.apply_user(hint.choice).unwrap();
            } else {
                assert_eq!(s.bot_step().unwrap().slot, e.choice, "the bot");
            }
            if let Some(p) = e.play.as_ref().filter(|_| e.phase != "play") {
                ahead[0] += 1;
                ahead[1] += u64::from(p.decider == "search");
            } else if let Some(p) = &e.play {
                cards += 1;
                changed += u64::from(p.decider == "search");
                points += u64::from(p.decider == "points");
            }
            seen.push(e);
        }
        if seed < 2 {
            let record = s.table().result().unwrap().record;
            for (k, live) in seen.iter().enumerate() {
                let again = explain_record(m, &record, k, None).unwrap();
                assert_eq!(again.choice, live.choice);
                assert_eq!(again.play, live.play, "the review");
            }
            for seat in Seat::ALL {
                for j in judge_record(m, &record, seat).unwrap() {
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
    ahead
}

/// Spec 047: with a belief network the same holds at the talon pick and the
/// discards, and a discard set is judged against the agent's own on the hands
/// that its search dealt.
#[test]
fn s047_one_view_one_move_before_the_first_card() {
    let m = with_belief();
    let [searched, changed] = one_view_one_card(&m, 6);
    assert!(searched >= 6 && changed > 0, "{searched} {changed}");

    let mut sets = 0;
    for seed in 0..40u64 {
        let mut game = Game::new(&Deal::from_seed(47_000 + seed), Seat::ALL[0]);
        while !matches!(game.phase(), Phase::Discard | Phase::Play) {
            let e = explain_game(&m, &mut m.new_seat(), &game, 0, None).unwrap();
            let action = Action::from_slot(usize::from(e.choice)).unwrap();
            game.apply(action).unwrap();
        }
        if game.phase() != Phase::Discard {
            continue;
        }
        let e = explain_game(&m, &mut m.new_seat(), &game, 0, None).unwrap();
        let own: Vec<u16> = (e.discard_chain.iter().flatten())
            .map(|link| Action::Discard(Card::from_index(link.card).unwrap()).slot() as u16)
            .collect();
        let judge = |slots: &[u16]| judge_game(&m, &mut m.new_seat(), &game, 0, None, slots);
        let mine = judge(&own).unwrap();
        // The agent's own set: its cards in its order, none charged.
        let steps: Vec<u16> = mine.steps.iter().map(|s| s.slot).collect();
        assert_eq!(steps, own);
        assert!((mine.steps.iter()).all(|s| s.slot == s.choice && s.against.is_none()));
        // Another last card: only that one differs, with its numbers.
        let next = |a: &&ActionView| a.choosable && !own.contains(&a.slot);
        let Some(other) = e.actions.iter().find(next) else {
            continue;
        };
        let mut slots = own.clone();
        *slots.last_mut().unwrap() = other.slot;
        let Ok(j) = judge(&slots) else { continue };
        sets += 1;
        let last = j.steps.last().unwrap();
        assert_eq!((last.slot, last.choice), (other.slot, *own.last().unwrap()));
        assert_eq!(last.against.unwrap().slot, other.slot);
        assert!(j.steps[..own.len() - 1].iter().all(|s| s.against.is_none()));
    }
    assert!(sets > 5, "{sets}");
}

#[test]
fn c02_c09_one_view_one_card() {
    one_view_one_card(&model(), 4);
}

#[test]
#[ignore = "the 30 deals of the criterion; run by hand, in the spec's results"]
fn c02_c09_one_view_one_card_over_30_deals() {
    one_view_one_card(&model(), 30);
}
