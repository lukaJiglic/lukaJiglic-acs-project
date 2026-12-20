//! Spec 029, criteria 1, 2, 5, 6, 11 and 13 to 15 (native half): the evening
//! of the adviser. The Node and browser tests are in the app.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use tarok_bots::net::{ChoiceRule, NetBot};
use tarok_bots::{Bot, BotView, Key, Letter, Model, RuleBot};
use tarok_engine::record::Record;
use tarok_engine::{Action, Deal, EventKind, Game, Phase, Rules, Seat};
use tarok_wasm::judge::judge_game;
use tarok_wasm::{Adviser, AdviserError, EntryJson, TurnView, USER, judge_record, review};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c5/model.safetensors");
        Arc::new(
            Model::from_bytes(&std::fs::read(path).unwrap())
                .unwrap()
                .with_home_suits(),
        )
    }))
}

/// A deal by the rule bots; with `wild`, their bids are drawn instead.
fn deal(seed: u64, dealer: Seat, radelci: [u8; 4], rules: Rules, wild: bool) -> (Game, Game) {
    let start = Game::with_rules(&Deal::from_seed(seed), dealer, radelci, rules);
    let mut game = start.clone();
    let mut bots: Vec<_> = (0..4).map(|_| RuleBot::new()).collect();
    let mut x = seed;
    while let Some(seat) = game.to_act() {
        let legal = game.legal_actions();
        let view = BotView::new(game.public(), game.private(seat), legal);
        let mut action = bots[seat.index()].act(&view).action;
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        if wild && matches!(game.phase(), Phase::Bidding | Phase::ContractChoice) {
            action = legal.nth((x >> 33) as u32 % legal.len()).unwrap();
        }
        game.apply(action).unwrap();
    }
    (start, game)
}

/// The entries of one action, as the learner at [`USER`] sees them.
fn entries(before: &Game, action: Action, after: &Game) -> Vec<EntryJson> {
    let seat = before.to_act().unwrap();
    let mut out = Vec::new();
    match action {
        Action::Discard(card) if seat != USER => {
            if card.is_tarok() {
                out.push(EntryJson::Shown { card: card.index() });
            }
            let public = after.public();
            let shown = public.shown_discards().len() as usize;
            if after.phase() != Phase::Discard && shown < public.discards_made() {
                out.push(EntryJson::NoMoreShown);
            }
        }
        _ => out.push(EntryJson::Act {
            seat: seat.index() as u8,
            slot: action.slot() as u16,
        }),
    }
    for event in &after.public().events()[before.public().events().len()..] {
        match event.kind {
            EventKind::TalonShown(c) | EventKind::KlopTalon(c) => {
                out.push(EntryJson::Talon { card: c.index() });
            }
            EventKind::HandShown if after.public().declarer() != Some(USER) => {
                let open = after.public().shown_hand().unwrap();
                out.extend(open.iter().map(|c| EntryJson::Open { card: c.index() }));
            }
            _ => {}
        }
    }
    out
}

fn hand(start: &Game) -> Vec<u8> {
    let own = start.private(USER);
    own.hand().iter().map(|c| c.index()).collect()
}

/// Enters a deal. `at` runs after every entry, with the true game once all
/// its cards are in, and with `None` between.
fn enter(
    adviser: &mut Adviser,
    start: &Game,
    end: &Game,
    mut at: impl FnMut(&mut Adviser, Option<&Game>),
) {
    adviser.set_hand(&hand(start)).unwrap();
    let mut game = start.clone();
    at(adviser, Some(&game));
    for action in end.full().actions() {
        let before = game.clone();
        game.apply(action).unwrap();
        let entries = entries(&before, action, &game);
        let last = entries.len();
        for (i, entry) in entries.into_iter().enumerate() {
            adviser.enter(entry).unwrap();
            at(adviser, (i + 1 == last).then_some(&game));
        }
    }
}

/// Every card an adviser's view names, but for the lists of what may be
/// entered.
fn named(adviser: &Adviser) -> BTreeSet<u8> {
    let view = adviser.view().view.unwrap();
    let mut out: BTreeSet<u8> = view.hand.iter().copied().collect();
    out.extend(view.talon.iter().flatten());
    out.extend(view.shown_hand.iter().flatten());
    out.extend(view.shown_discards.iter().chain(&view.own_discards));
    out.extend(view.current.iter().map(|p| p.card));
    for t in &view.tricks {
        out.extend(t.cards);
        out.extend(t.gift);
    }
    let cards = ["talonShown", "discardShown", "klopTalon", "play"];
    let events = view.events.iter().filter(|e| cards.contains(&e.kind));
    out.extend(events.filter_map(|e| e.value));
    out
}

#[test]
fn c01_the_view_never_shows_a_card_that_was_not_entered() {
    let mut turns = BTreeSet::new();
    for seed in 0..120u64 {
        let rules = Rules {
            extra_contracts: true,
            ..Rules::DEFAULT
        };
        let dealer = Seat::ALL[(seed % 4) as usize];
        let (start, end) = deal(seed, dealer, [0; 4], rules, seed % 3 != 0);
        let mut adviser = Adviser::new(dealer, [0; 4], rules);
        enter(&mut adviser, &start, &end, |adviser, _| {
            let view = adviser.view();
            let turn = serde_json::to_value(view.turn).unwrap();
            turns.insert(turn["kind"].as_str().unwrap().to_string());
            let mut known: BTreeSet<u8> = hand(&start).into_iter().collect();
            for e in &view.entries {
                match *e {
                    EntryJson::Act { slot, .. } => {
                        if let Some(Action::Play(c) | Action::Discard(c)) =
                            Action::from_slot(usize::from(slot))
                        {
                            known.insert(c.index());
                        }
                    }
                    EntryJson::Talon { card }
                    | EntryJson::Shown { card }
                    | EntryJson::Open { card } => {
                        known.insert(card);
                    }
                    EntryJson::NoMoreShown => {}
                }
            }
            let shown = named(adviser);
            let made_up: Vec<_> = shown.difference(&known).collect();
            assert!(made_up.is_empty(), "seed {seed}: {made_up:?}");
        });
    }
    let all = ["act", "open", "over", "shown", "talon"];
    assert_eq!(turns.iter().collect::<Vec<_>>(), all);
}

#[test]
fn c02_the_advice_is_that_of_the_true_deal() {
    let model = model();
    let (mut judged, mut searched) = (0, 0);
    for seed in 0..12u64 {
        let dealer = Seat::ALL[(seed % 4) as usize];
        let radelci = [0, 1, 0, 0];
        let (start, end) = deal(700 + seed, dealer, radelci, Rules::DEFAULT, false);
        let mut adviser = Adviser::new(dealer, radelci, Rules::DEFAULT);
        enter(&mut adviser, &start, &end, |adviser, game| {
            let Some(game) = game.filter(|g| g.to_act() == Some(USER)) else {
                return;
            };
            if game.phase() == Phase::Discard {
                return;
            }
            let slot = game.legal_actions().iter().last().unwrap().slot() as u16;
            let k = game.full().actions().count();
            let mut fresh = model.new_seat();
            let truth = judge_game(&model, &mut fresh, game, k, Some("user"), &[slot]).unwrap();
            let said = adviser.judge(&model, &[slot]).unwrap();
            assert_eq!(said, truth, "seed {seed}, decision {k}");
            // Spec 040, criterion 9: the card is the agent's, also when the
            // draws changed the network's.
            let key = Key {
                seed: 1,
                deal: seed,
                seat: 0,
                letter: Letter::B,
            };
            let mut bot = NetBot::with_rule(Arc::clone(&model), key, ChoiceRule::Search);
            let view = BotView::new(game.public(), game.private(USER), game.legal_actions());
            let card = bot.act(&view).action.slot() as u16;
            assert_eq!(said.explanation.choice, card, "seed {seed}, decision {k}");
            let play = said.explanation.play.as_ref();
            searched += u32::from(play.is_some_and(|p| p.network != card));
            judged += 1;
        });
    }
    assert!(judged > 120 && searched > 5, "{judged} {searched}");
}

#[test]
fn c05_undo_goes_back_to_the_hand_and_the_advice_stays_right() {
    let model = model();
    let dealer = Seat::ALL[3];
    let (start, end) = deal(41, dealer, [0; 4], Rules::DEFAULT, false);
    let mut adviser = Adviser::new(dealer, [0; 4], Rules::DEFAULT);
    enter(&mut adviser, &start, &end, |_, _| {});
    let mut asked = 0;
    while adviser.view().turn != TurnView::Hand {
        assert!(adviser.undo());
        let view = adviser.view();
        let discards = view.view.is_some_and(|v| v.phase == "discard");
        if view.turn == (TurnView::Act { seat: 0 }) && !discards {
            let slot = [view.slots[0]];
            let text = serde_json::to_string(&adviser.snapshot()).unwrap();
            let mut again = Adviser::restore(&text).unwrap();
            assert_eq!(
                adviser.judge(&model, &slot).unwrap(),
                again.judge(&model, &slot).unwrap()
            );
            asked += 1;
        }
    }
    assert!(asked >= 12);
    assert_eq!(adviser.view().up, hand(&start), "the hand to start from");
    assert!(!adviser.undo());
}

#[test]
fn c11_a_stored_session_comes_back_to_the_same_point() {
    for seed in 0..40u64 {
        let dealer = Seat::ALL[(seed % 4) as usize];
        let (start, end) = deal(90 + seed, dealer, [0; 4], Rules::DEFAULT, seed % 2 == 0);
        let mut adviser = Adviser::new(dealer, [0; 4], Rules::DEFAULT);
        let mut n = 0;
        enter(&mut adviser, &start, &end, |adviser, _| {
            n += 1;
            if n % 9 == 0 || !adviser.view().up.is_empty() {
                let text = serde_json::to_string(&adviser.snapshot()).unwrap();
                assert_eq!(Adviser::restore(&text).unwrap().view(), adviser.view());
            }
        });
    }
    let refused = |text: &str| matches!(Adviser::restore(text), Err(AdviserError::Snapshot(_)));
    assert!(refused("{}"));
    let mut adviser = Adviser::new(USER, [0; 4], Rules::DEFAULT);
    adviser.set_hand(&(0..12).collect::<Vec<_>>()).unwrap();
    let good = serde_json::to_string(&adviser.snapshot()).unwrap();
    assert!(!refused(&good));
    assert!(refused(&good.replace("[0,1,2,", "[0,0,2,")));
    assert!(refused(
        &good.replace("\"adviserVersion\":1", "\"adviserVersion\":9")
    ));
    assert!(refused(&good.replace(
        "\"entries\":[]",
        "\"entries\":[{\"kind\":\"noMoreShown\"}]"
    )));
}

#[test]
fn c13_c15_an_evening_keeps_the_score_the_radelci_and_the_dealer() {
    let (mut totals, mut radelci, mut dealer) = ([0; 4], [0, 2, 0, 0], Seat::ALL[1]);
    let mut adviser = Adviser::new(dealer, radelci, Rules::DEFAULT);
    for seed in 0..30u64 {
        let (start, end) = deal(300 + seed, dealer, radelci, Rules::DEFAULT, seed % 2 == 0);
        assert_eq!(adviser.next_deal(), Err(AdviserError::NotOver));
        enter(&mut adviser, &start, &end, |_, _| {});
        let score = end.score().unwrap();
        let view = adviser.view();
        assert_eq!(view.result.unwrap().entries, score.entries());
        // A last entry typed wrong can still be taken back.
        let last = *view.entries.last().unwrap();
        assert!(adviser.undo());
        assert!(adviser.view().result.is_none());
        assert_eq!(adviser.view().totals, totals);
        adviser.enter(last).unwrap();
        for (t, e) in totals.iter_mut().zip(score.entries()) {
            *t += e;
        }
        assert_eq!(adviser.view().totals, totals);
        radelci = score.radelci_after();
        dealer = dealer.next();
        adviser.next_deal().unwrap();
        let view = adviser.view();
        assert_eq!(view.deal, seed + 2);
        assert_eq!((view.dealer, view.radelci), (dealer.index() as u8, radelci));
        assert_eq!((view.totals, view.rows.len() as u64), (totals, seed + 1));
        assert!(view.up.is_empty(), "the old hand is gone");
    }
    // A deal without a score: the dealer moves on, nothing else.
    adviser.drop_deal().unwrap();
    let view = adviser.view();
    assert_eq!(view.dealer, dealer.next().index() as u8);
    assert_eq!((view.totals, view.radelci), (totals, radelci));
    let text = serde_json::to_string(&adviser.snapshot()).unwrap();
    assert_eq!(Adviser::restore(&text).unwrap().view(), adviser.view());

    // The settlement.
    let s = adviser.end().unwrap();
    assert!(radelci.iter().any(|&r| r > 0), "a radelc must be left");
    for i in 0..4 {
        assert_eq!(s.penalty[i], -70 * i32::from(radelci[i]));
        assert_eq!(s.totals[i], totals[i] + s.penalty[i]);
    }
    let hand: Vec<u8> = (0..12).collect();
    assert_eq!(adviser.set_hand(&hand), Err(AdviserError::Ended));
    let text = serde_json::to_string(&adviser.snapshot()).unwrap();
    assert_eq!(Adviser::restore(&text).unwrap().view(), adviser.view());
}

#[test]
fn c14_the_review_and_the_grades_read_an_entered_deal() {
    let model = model();
    let (mut early, mut whole) = (0, 0);
    for seed in 0..60u64 {
        let dealer = Seat::ALL[(seed % 4) as usize];
        let (start, end) = deal(500 + seed, dealer, [0; 4], Rules::DEFAULT, seed % 3 != 0);
        let mut adviser = Adviser::new(dealer, [0; 4], Rules::DEFAULT);
        enter(&mut adviser, &start, &end, |_, _| {});
        let result = adviser.view().result.unwrap();
        let r = review(&result.record).unwrap();
        assert_eq!(r.result, result);
        let unseen = r.entered.unwrap().unseen;
        let truth = start.full().hands();
        for (s, cards) in r.hands.iter().enumerate() {
            let held = |c: &u8| truth[s].iter().any(|t| t.index() == *c);
            assert!(cards.iter().all(held), "seed {seed}");
        }
        if end.public().tricks().len() == 12 {
            assert!(unseen.is_empty() && r.hands.iter().all(|h| h.len() == 12));
            whole += 1;
        } else {
            assert!(!unseen.is_empty());
            early += 1;
        }
        // The grades of the learner's moves: those of the true deal.
        if seed % 6 == 0 {
            let truth = Record::of_game(500 + seed, &end).unwrap().to_json();
            assert_eq!(
                judge_record(&model, &result.record, USER).unwrap(),
                judge_record(&model, &truth, USER).unwrap()
            );
        }
    }
    assert!(early >= 5 && whole >= 20, "{early} {whole}");
}

/// Criterion 6, natively. The browser has its own measurement.
#[test]
fn c06_an_entry_is_quick() {
    let mut times = Vec::new();
    for seed in 0..100u64 {
        let dealer = Seat::ALL[(seed % 4) as usize];
        let (start, end) = deal(800 + seed, dealer, [0; 4], Rules::DEFAULT, seed % 2 == 0);
        let mut adviser = Adviser::new(dealer, [0; 4], Rules::DEFAULT);
        let mut last = Instant::now();
        enter(&mut adviser, &start, &end, |adviser, _| {
            let _ = adviser.view();
            times.push(last.elapsed());
            last = Instant::now();
        });
    }
    times.sort();
    let p95 = times[times.len() * 95 / 100];
    eprintln!(
        "{} entries with their view: p50 {:?}, p95 {p95:?}, most {:?}",
        times.len(),
        times[times.len() / 2],
        times.last().unwrap()
    );
    assert!(p95.as_millis() < 100);
}
