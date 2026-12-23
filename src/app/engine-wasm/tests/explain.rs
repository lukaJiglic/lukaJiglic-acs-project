//! Spec 025, criteria 4 to 8 (native half): `explain` at the live session,
//! `explainRecord` on a finished deal, the information rule, the refusals,
//! and the decision indices of the review. The model is the release
//! `models/tarok-c6`. The Node test is `tests/unit/explain-engine.test.ts`.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::swapped;
use tarok_bots::{Bot, BotView, Model, RuleBot};
use tarok_engine::record::Record;
use tarok_engine::{Action, Card, CardSet, Deal, Game, Phase, PublicPartner, Rules, Seat};
use tarok_wasm::explain::{Explanation, Place, Role, Teammate, explain_game, explain_record};
use tarok_wasm::parity::Picker;
use tarok_wasm::{
    Level, LoadedModel, Session, SessionError, Snapshot, Table, TableError, USER, deal_seed,
    first_dealer, review,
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

/// The rule bot's slot for the user, so the user also declares and calls
/// kings. The bot keeps nothing between decisions.
fn user_slot(game: &Game) -> u16 {
    let view = BotView::new(game.public(), game.private(USER), game.legal_actions());
    RuleBot::new().act(&view).action.slot() as u16
}

/// Plays the current deal to its end and collects `explain` at the user's
/// decisions that `ask` picks, by decision index.
fn play(s: &mut Session, ask: impl Fn(usize) -> bool) -> BTreeMap<usize, Explanation> {
    let model = model();
    let mut live = BTreeMap::new();
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let k = s.table().actions().len();
            if ask(k) {
                live.insert(k, s.explain(&model).unwrap());
            }
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
    live
}

/// The index of the next decision.
fn index(game: &Game) -> usize {
    game.full().action_slots().len()
}

/// The explanation of the seat to act in `game`, with no cache.
fn fresh(game: &Game) -> Explanation {
    let m = model();
    explain_game(&m, &mut m.new_seat(), game, index(game), None).unwrap()
}

// ---- Criterion 4: what the JSON holds. ----

/// Every user decision of seeded deals: the legal slots in rising order, a
/// policy that sums to 1, the choice with the highest probability, and the
/// facts counted again from the user's view.
#[test]
fn c04_explain_holds_the_decision() {
    let mut phases = BTreeSet::new();
    let mut roles = BTreeSet::new();
    let mut chains = 0;
    for seed in 0..12u64 {
        let mut s = session(seed, Level::Rules, Rules::DEFAULT);
        let m = model();
        while !s.table().is_over() {
            if s.table().to_act() != Some(USER) {
                s.bot_step().unwrap();
                continue;
            }
            let e = s.explain(&m).unwrap();
            let view = s.table().view();
            let at = format!("seed {seed}, decision {}", e.decision);
            assert_eq!(e.decision as usize, s.table().actions().len(), "{at}");
            assert_eq!(e.phase, view.phase, "{at}");
            assert_eq!((e.seat, e.level), (0, Some("user")), "{at}");
            assert_eq!(e.contract, view.contract, "{at}");
            assert_eq!(e.declarer, view.declarer, "{at}");
            assert_eq!(e.kontra, view.kontra, "{at}");
            assert_eq!(e.taken, None, "{at}");
            let slots: Vec<u16> = e.actions.iter().map(|a| a.slot).collect();
            assert_eq!(slots, s.table().legal(), "{at}");
            let sum: f64 = e.actions.iter().map(|a| a.pi).sum();
            assert!((sum - 1.0).abs() < 1e-9, "{at}: {sum}");
            assert!(e.actions.iter().all(|a| a.q.is_finite() && a.choosable));
            let best = e.actions.iter().map(|a| a.pi).fold(0.0, f64::max);
            let chosen = e.actions.iter().find(|a| a.slot == e.choice).unwrap();
            // In card play the draws may choose another card (spec 040); the
            // network's own card is then named beside it.
            match &e.play {
                Some(play) => {
                    let own = e.actions.iter().find(|a| a.slot == play.network).unwrap();
                    assert_eq!(own.pi, best, "{at}");
                }
                None => assert_eq!(chosen.pi, best, "{at}"),
            }
            let head: f64 = e.partner.p.iter().sum();
            assert!((head - 1.0).abs() < 1e-9, "{at}");
            // The chain: in the discard phase, all the discards still to make.
            if e.phase == "discard" {
                let left = view.packet_size.unwrap() - view.discards_made;
                let chain = e.discard_chain.as_ref().unwrap();
                assert_eq!(chain.len(), usize::from(left), "{at}");
                assert_eq!(u16::from(chain[0].card) + 23, e.choice, "{at}");
                assert_eq!(chain[0].pi, chosen.pi, "{at}");
                let cards: BTreeSet<u8> = chain.iter().map(|l| l.card).collect();
                assert_eq!(cards.len(), chain.len(), "{at}: each card once");
                assert!(cards.iter().all(|c| view.hand.contains(c)), "{at}");
                chains += 1;
            } else {
                assert!(e.discard_chain.is_none(), "{at}");
            }
            check_facts(&e, s.table().game(), &at);
            phases.insert(e.phase);
            roles.insert(e.role.map(|r| format!("{r:?}")));
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        }
    }
    assert_eq!(phases.len(), 7, "{phases:?}");
    assert!(chains >= 3, "{chains} chains");
    assert!(roles.len() >= 4, "{roles:?}");
}

/// Counts the taroks out from the whole deal: what is in the other hands,
/// and what the user cannot tell apart from that (the unseen talon).
fn check_facts(e: &Explanation, game: &Game, at: &str) {
    let (full, public) = (game.full(), game.public());
    let mut out = (1..4).fold(CardSet::EMPTY, |a, k| a | full.hand(USER.plus(k)));
    if public.talon().is_none() {
        out = out | full.talon_rest().difference(public.klop_talon());
    }
    assert_eq!(
        u32::from(e.facts.taroks_out),
        (out & CardSet::TAROKS).len(),
        "{at}"
    );
    let played: CardSet = public
        .tricks()
        .iter()
        .flat_map(|t| t.cards)
        .chain(public.current_trick().iter().copied())
        .collect();
    for (card, place) in [
        (Card::PAGAT, e.facts.pagat),
        (Card::MOND, e.facts.mond),
        (Card::SKIS, e.facts.skis),
    ] {
        let want = if full.hand(USER).contains(card) {
            Place::Hand
        } else if played.contains(card) {
            Place::Played
        } else if out.contains(card) {
            Place::Out
        } else if full.discards().contains(card) {
            Place::LaidAway
        } else {
            Place::Talon
        };
        assert_eq!(place, want, "{at}: card {}", card.index());
    }
}

/// The teammate, in each role, hidden and public: who the user's teammate
/// is, checked against the whole deal, and said only where the user knows.
#[test]
fn c04_the_teammate_is_named_only_where_the_seat_knows_it() {
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    for n in 0..400u64 {
        let mut bots: Vec<RuleBot> = (0..4).map(|_| RuleBot::new()).collect();
        let mut game = Game::from_seed(deal_seed(n, 1), Seat::ALL[(n % 4) as usize]);
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            let (public, own) = (game.public(), game.private(seat));
            let t = tarok_wasm::explain::teams(public, own);
            let full = game.full();
            let declarer = public.declarer();
            let called = public.called_king();
            let holds = called.is_some_and(|k| own.hand().contains(k));
            let at = format!("deal {n}, seat {}", seat.index());
            match t.teammate {
                Teammate::NotFixed => {
                    assert!(public.contract().is_none_or(|c| c.calls_king()) && called.is_none());
                }
                Teammate::NoTeams => assert!(declarer.is_none() && public.contract().is_some()),
                Teammate::Alone { public: known } => {
                    assert_eq!(full.partner(), None, "{at}");
                    assert_eq!(known, public.partner() == PublicPartner::Alone);
                    assert!(known || (declarer == Some(seat) && holds), "{at}");
                }
                Teammate::Seat {
                    seat: mate,
                    public: known,
                } => {
                    let mate = Seat::new(mate).unwrap();
                    assert_ne!(mate, seat, "{at}");
                    assert_eq!(
                        full.on_declarer_side(mate),
                        full.on_declarer_side(seat),
                        "{at}"
                    );
                    // Known to all, or the called partner's own knowledge.
                    assert!(known || own.is_called_partner(), "{at}");
                }
                Teammate::Hidden => {
                    assert_eq!(public.partner(), PublicPartner::NotKnown, "{at}");
                    assert!(called.is_some() && !holds, "{at}");
                }
            }
            for other in Seat::ALL {
                if let Some(side) = t.sides[other.index()] {
                    assert_eq!(
                        side,
                        full.on_declarer_side(other),
                        "{at}: side of {other:?}"
                    );
                }
            }
            let name = match t.teammate {
                Teammate::Seat { public, .. } => format!("{:?} seat {public}", t.role),
                other => format!("{:?} {other:?}", t.role),
            };
            *seen.entry(name).or_default() += 1;
            let view = BotView::new(public, own, game.legal_actions());
            let action = bots[seat.index()].act(&view).action;
            game.apply(action).unwrap();
        }
    }
    for case in [
        "None NotFixed",
        "Some(NoTeams) NoTeams",
        "Some(Declarer) NotFixed",
        "Some(Declarer) Hidden",
        "Some(Declarer) seat true",
        "Some(Declarer) Alone { public: true }",
        "Some(Partner) seat false",
        "Some(Partner) seat true",
        "Some(Opponent) Hidden",
        "Some(Opponent) seat true",
        "Some(Opponent) Alone { public: true }",
    ] {
        assert!(seen.contains_key(case), "{case} not seen: {seen:?}");
    }
}

/// The declarer who holds the called king plays alone and knows it; the
/// others do not.
#[test]
fn c04_the_declarer_who_holds_the_called_king_is_alone() {
    let mut game = calling_game(|hand, king| hand.contains(king));
    let declarer = game.public().declarer().unwrap();
    let t = tarok_wasm::explain::teams(game.public(), game.private(declarer));
    assert_eq!(t.role, Some(Role::Declarer));
    assert_eq!(t.teammate, Teammate::Alone { public: false });
    let other = declarer.next();
    let t = tarok_wasm::explain::teams(game.public(), game.private(other));
    assert_eq!(
        (t.role, t.teammate),
        (Some(Role::Opponent), Teammate::Hidden)
    );
    // Once the declarer plays the king all know it.
    while !game.public().called_king_played() {
        let legal = game.legal_actions();
        let king = Action::Play(game.public().called_king().unwrap());
        let action = if legal.contains(king) {
            king
        } else if legal.contains(Action::Done) {
            Action::Done
        } else {
            legal.nth(0).unwrap()
        };
        game.apply(action).unwrap();
    }
    if let Some(seat) = game.to_act() {
        let t = tarok_wasm::explain::teams(game.public(), game.private(seat));
        assert_eq!(t.teammate, Teammate::Alone { public: true });
    }
}

/// A seat that says kontra on the game is an opponent, and all know it
/// (D150): the other opponent then knows its teammate, the partner hidden.
#[test]
fn c04_a_kontra_names_the_other_opponent() {
    let mut game = calling_game(|hand, king| !hand.contains(king));
    while game.phase() != Phase::Announcements {
        let first = game.legal_actions().nth(0).unwrap();
        game.apply(first).unwrap();
    }
    let opponent = |g: &Game, s: Seat| !g.full().on_declarer_side(s);
    let mut kontra = None;
    while let Some(seat) = game.to_act() {
        if kontra.is_none() && opponent(&game, seat) {
            game.apply(Action::Kontra(tarok_engine::Target::Game))
                .unwrap();
            kontra = Some(seat);
            break;
        }
        game.apply(Action::Done).unwrap();
    }
    let said = kontra.unwrap();
    assert_eq!(game.public().partner(), PublicPartner::NotKnown);
    for seat in Seat::ALL.into_iter().filter(|&s| s != said) {
        let t = tarok_wasm::explain::teams(game.public(), game.private(seat));
        if opponent(&game, seat) {
            let mate = Teammate::Seat {
                seat: said.index() as u8,
                public: true,
            };
            assert_eq!(t.teammate, mate);
        }
        if t.role == Some(Role::Declarer) {
            assert_eq!(t.teammate, Teammate::Hidden);
        }
        assert_eq!(t.sides[said.index()], Some(false));
    }
}

/// A game of dve after the call of a king for which `want(declarer's hand,
/// king)` holds and which does not lie in the talon.
fn calling_game(want: impl Fn(CardSet, Card) -> bool) -> Game {
    for seed in 0..200u64 {
        let mut game = Game::from_seed(seed, Seat::ALL[0]);
        // Seat 2 speaks first; it bids dve, the others pass.
        game.apply(Action::Bid(tarok_engine::Contract::Dve))
            .unwrap();
        while game.phase() == Phase::Bidding {
            game.apply(Action::Pass).unwrap();
        }
        game.apply(Action::Bid(tarok_engine::Contract::Dve))
            .unwrap();
        let declarer = game.public().declarer().unwrap();
        for suit in tarok_engine::Suit::ALL {
            let king = Card::court(suit, tarok_engine::Rank::Kralj);
            if want(game.private(declarer).hand(), king) && !game.full().talon().contains(&king) {
                game.apply(Action::CallKing(suit)).unwrap();
                return game;
            }
        }
    }
    panic!("no such deal");
}

// ---- Criterion 5: the information rule. ----

/// Two deals that differ only in the other seats' hidden cards, with the
/// same public actions, give the same JSON. A planted fault that reads
/// another seat's private view fails here.
#[test]
fn c05_explain_does_not_depend_on_hidden_cards() {
    let mut pick = Picker::new(25_005);
    let mut compared = 0;
    let mut differing = 0;
    let mut phases = BTreeSet::new();
    for n in 0..40u64 {
        let seed = deal_seed(n, 1);
        let dealer = first_dealer(n);
        let mut s = session(n, Level::Rules, Rules::DEFAULT);
        while !s.table().is_over() {
            if s.table().to_act() != Some(USER) {
                s.bot_step().unwrap();
                continue;
            }
            let game = s.table().game();
            // Every decision before the play, a third of the card plays.
            let ask = game.phase() != Phase::Play || s.table().actions().len().is_multiple_of(3);
            if ask && let Some(alt) = swapped(game, seed, dealer, [0; 4], &mut pick) {
                let (a, b) = (fresh(game).to_json(), fresh(&alt).to_json());
                assert_eq!(a, b, "deal {n}");
                compared += 1;
                if alt.full().hands() != game.full().hands() {
                    differing += 1;
                    phases.insert(format!("{:?}", game.phase()));
                }
            }
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        }
    }
    eprintln!("criterion 5: {compared} compared, {differing} with other hidden hands, {phases:?}");
    assert!(differing >= 150 && differing * 10 >= compared * 8);
    assert_eq!(phases.len(), 7, "every phase: {phases:?}");
}

// ---- Criterion 6: the refusals. ----

#[test]
fn c06_explain_refuses_when_the_user_is_not_to_act_or_the_deal_is_over() {
    let m = model();
    let mut s = session(3, Level::Rules, Rules::DEFAULT);
    let mut bots_turn = 0;
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            assert!(s.explain(&m).is_ok());
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        } else {
            let before = s.table().actions();
            assert_eq!(
                s.explain(&m).unwrap_err(),
                SessionError::Table(TableError::NotYourTurn)
            );
            assert_eq!(s.table().actions(), before);
            bots_turn += 1;
            s.bot_step().unwrap();
        }
    }
    assert!(bots_turn > 30);
    assert_eq!(
        s.explain(&m).unwrap_err(),
        SessionError::Table(TableError::Over)
    );
    // An ended session answers nothing more, also in the middle of a deal.
    let mut s = session(3, Level::Rules, Rules::DEFAULT);
    while s.table().to_act() != Some(USER) {
        s.bot_step().unwrap();
    }
    s.end().unwrap();
    assert_eq!(s.explain(&m).unwrap_err(), SessionError::Ended);
}

// ---- Criterion 7: explainRecord. ----

/// For every user decision of three seeded deals, `explainRecord` equals
/// what `explain` gave live, under the Default and other rules. At the
/// other seats its choice is what the net bot of the table did at T = 0:
/// the explanation reads the bot's own inputs (reading 9).
#[test]
fn c07_explain_record_equals_explain_live_and_the_bots_choice() {
    let m = model();
    let mut user = 0;
    let mut others = 0;
    for (seed, rules) in [
        (11u64, Rules::DEFAULT),
        (12, Rules::DEFAULT),
        (13, Rules::preset("taroknet").unwrap()),
    ] {
        let mut s = session(seed, Level::Net, rules);
        let live = play(&mut s, |_| true);
        let record = s.table().result().unwrap().record;
        let decisions = Record::from_json(&record).unwrap().decisions;
        for (k, d) in decisions.iter().enumerate() {
            let mut e = explain_record(&m, &record, k, Some(Level::Net)).unwrap();
            let at = format!("seed {seed}, decision {k}");
            assert_eq!(e.decision as usize, k, "{at}");
            assert_eq!((e.seat, e.taken), (d.seat, Some(d.chosen)), "{at}");
            let slots: Vec<u16> = e.actions.iter().map(|a| a.slot).collect();
            assert_eq!(slots, d.legal, "{at}");
            if d.seat == 0 {
                e.taken = None;
                assert_eq!(e.to_json(), live[&k].to_json(), "{at}");
                user += 1;
            } else {
                assert_eq!(e.level, Some("net"), "{at}");
                assert_eq!(e.choice, d.chosen, "{at}");
                others += 1;
            }
        }
        assert_eq!(live.len(), decisions.iter().filter(|d| d.seat == 0).count());
    }
    assert!(user >= 40 && others >= 120, "{user} {others}");
}

/// A cache that was asked only now and then gives the same.
#[test]
fn c07_hints_at_some_decisions_only() {
    let m = model();
    let mut s = session(11, Level::Rules, Rules::DEFAULT);
    let live = play(&mut s, |k| k % 5 < 2);
    let record = s.table().result().unwrap().record;
    assert!(live.len() >= 4);
    for (k, e) in live {
        let mut r = explain_record(&m, &record, k, None).unwrap();
        r.taken = None;
        assert_eq!(r, e, "decision {k}");
    }
}

/// A later deal of a session, with radelci open: the network reads them, so
/// the record's game must start with the same.
#[test]
fn c07_a_deal_with_radelci() {
    let m = model();
    let rules = Some(Level::Rules);
    let mut t = Table::new(
        21,
        4,
        Seat::ALL[1],
        [1, 0, 2, 1],
        [None, rules, rules, rules],
    );
    let mut live = Vec::new();
    while !t.is_over() {
        if t.to_act() == Some(USER) {
            live.push(t.explain(&m).unwrap());
            let slot = user_slot(t.game());
            t.apply_user(slot).unwrap();
        } else {
            t.bot_step().unwrap();
        }
    }
    let record = t.result().unwrap().record;
    assert!(live.len() >= 12);
    for e in live {
        let mut r = explain_record(&m, &record, e.decision as usize, None).unwrap();
        r.taken = None;
        assert_eq!(r, e);
    }
}

/// The chain of a discard (open point J) reads a copy of the game. When it
/// lays a tarok down, the copy shows it to all: the cache must not keep it.
#[test]
fn c07_the_discard_chain_leaves_the_cache_at_the_real_tokens() {
    let card = |i: u8| Card::from_index(i).unwrap();
    // Seat 0: taroks II to XII and the king of srce; the first packet holds
    // three more taroks. So every discard is a tarok.
    let king = Card::court(tarok_engine::Suit::ALL[0], tarok_engine::Rank::Kralj);
    let own: CardSet = (1..12).map(card).chain([king]).collect();
    let talon: Vec<Card> = (12..18).map(card).collect();
    let rest: Vec<Card> = (0..54)
        .map(card)
        .filter(|c| !own.contains(*c) && !talon.contains(c))
        .collect();
    let hands = [
        own,
        rest[..12].iter().copied().collect(),
        rest[12..24].iter().copied().collect(),
        rest[24..].iter().copied().collect(),
    ];
    let deal = Deal::new(hands, talon.try_into().unwrap()).unwrap();
    let mut game = Game::with_rules(&deal, Seat::ALL[2], [0; 4], Rules::DEFAULT);
    let m = model();
    let mut agent = m.new_seat();
    let solo = Action::Bid(tarok_engine::Contract::SoloTri);
    while game.phase() != Phase::Discard {
        let legal = game.legal_actions();
        let action = if game.to_act() == Some(USER) && legal.contains(solo) {
            solo
        } else {
            legal.nth(0).unwrap()
        };
        game.apply(action).unwrap();
    }
    let e = explain_game(&m, &mut agent, &game, index(&game), None).unwrap();
    let chain: Vec<u8> = e.discard_chain.unwrap().iter().map(|l| l.card).collect();
    assert_eq!(chain.len(), 3);
    assert!(chain.iter().all(|&c| c < 22), "taroks: {chain:?}");
    assert_eq!(agent.len(), game.public().events().len());
    // The user lays away three others.
    let others: Vec<Action> = game
        .legal_actions()
        .iter()
        .filter(|a| !chain.contains(&((a.slot() - 23) as u8)))
        .take(3)
        .collect();
    for action in others {
        game.apply(action).unwrap();
    }
    assert_eq!(game.to_act(), Some(USER));
    let cached = explain_game(&m, &mut agent, &game, index(&game), None).unwrap();
    assert_eq!(cached, fresh(&game));
}

/// The refusals of a record: one that does not replay, as the review
/// refuses it, and a decision the deal does not have.
#[test]
fn c07_explain_record_refuses_what_does_not_replay() {
    let m = model();
    let mut s = session(14, Level::Rules, Rules::DEFAULT);
    play(&mut s, |_| false);
    let record = s.table().result().unwrap().record;
    assert!(explain_record(&m, &record, 0, None).is_ok());
    let mut rec = Record::from_json(&record).unwrap();
    let n = rec.decisions.len();
    let past = explain_record(&m, &record, n, None)
        .unwrap_err()
        .to_string();
    assert!(past.contains(&format!("no decision {n}")), "{past}");

    rec.entries[0] += 5;
    let broken = rec.to_json();
    let why = explain_record(&m, &broken, 0, None).unwrap_err();
    assert_eq!(why, review(&broken).unwrap_err());
    assert!(why.to_string().contains("does not replay"));
    assert!(explain_record(&m, "not a record", 0, None).is_err());
    // A record of another engine version that still replays is taken (D135).
    let mut other = Record::from_json(&record).unwrap();
    other.engine_version = "0.5.0".into();
    assert!(explain_record(&m, &other.to_json(), 3, None).is_ok());
    // No level given: none is claimed for a bot's seat.
    let bot = other.decisions.iter().position(|d| d.seat != 0).unwrap();
    assert_eq!(explain_record(&m, &record, bot, None).unwrap().level, None);
}

// ---- Criterion 8: the record's decision index in the review. ----

/// Every row the review lists has the index of its decision, and every
/// decision of the deal is listed once, but for the ends of a turn in the
/// round of announcements.
#[test]
fn c08_the_review_names_the_decision_of_every_row() {
    let mut silent_rows = 0;
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    for seed in 0..120u64 {
        // Random bots announce and raise; rule bots call kings.
        let level = if seed % 2 == 0 {
            Level::Random
        } else {
            Level::Rules
        };
        let mut s = Session::new(seed, level);
        let mut pick = Picker::new(seed);
        while !s.table().is_over() {
            if s.table().to_act() == Some(USER) {
                let legal = s.table().legal();
                let slot = if seed % 4 < 2 {
                    user_slot(s.table().game())
                } else {
                    legal[pick.index(legal.len())]
                };
                s.apply_user(slot).unwrap();
            } else {
                s.bot_step().unwrap();
            }
        }
        let record = s.table().result().unwrap().record;
        let decisions = Record::from_json(&record).unwrap().decisions;
        let r = review(&record).unwrap();
        let at = format!("seed {seed}");
        let mut listed = BTreeSet::new();
        let mut list = |k: u32, seat: u8, slot: u16| {
            let d = &decisions[k as usize];
            assert_eq!((d.seat, d.chosen), (seat, slot), "{at}, decision {k}");
            listed.insert(k);
        };
        assert_eq!(r.decisions.events.len(), r.events.len(), "{at}");
        for (e, k) in r.events.iter().zip(&r.decisions.events) {
            let value = e.value.map(u16::from);
            let slot = match e.kind {
                "pass" => 0,
                "bid" => 1 + value.unwrap(),
                // Klop is named by the auction, with no seat and no decision.
                "contract" if e.seat.is_none() => {
                    assert_eq!((value, *k), (Some(0), None), "{at}");
                    continue;
                }
                "contract" => 1 + value.unwrap(),
                "king" => 13 + value.unwrap(),
                "talonTaken" => 17 + value.unwrap(),
                "discardShown" => 23 + value.unwrap(),
                "announce" => 77 + value.unwrap(),
                "kontra" => 82 + value.unwrap(),
                "barvniValat" => 89,
                "play" => 90 + value.unwrap(),
                _ => {
                    assert_eq!(*k, None, "{at}: {} is no decision", e.kind);
                    continue;
                }
            };
            *kinds.entry(e.kind).or_default() += 1;
            list(k.expect("a decision"), e.seat.unwrap(), slot);
        }
        assert_eq!(r.decisions.discards.len(), r.discards.len(), "{at}");
        for (&card, &k) in r.discards.iter().zip(&r.decisions.discards) {
            list(k, r.result.declarer.unwrap(), 23 + u16::from(card));
        }
        assert_eq!(r.decisions.tricks.len(), r.tricks.len(), "{at}");
        for (t, ks) in r.tricks.iter().zip(&r.decisions.tricks) {
            for (i, (&card, &k)) in t.cards.iter().zip(ks).enumerate() {
                list(k, (t.leader + i as u8) % 4, 90 + u16::from(card));
            }
        }
        // The silent seats: those with a turn and nothing said.
        let mut want = Vec::new();
        for seat in 0..4u8 {
            let round: Vec<usize> = (0..decisions.len())
                .filter(|&k| decisions[k].seat == seat && (77..90).contains(&decisions[k].chosen))
                .collect();
            if !round.is_empty() && round.iter().all(|&k| decisions[k].chosen == 88) {
                want.push((seat, round[0] as u32));
            }
        }
        let mut got: Vec<(u8, u32)> = r
            .decisions
            .silent
            .iter()
            .map(|x| (x.seat, x.decision))
            .collect();
        for &(seat, k) in &got {
            list(k, seat, 88);
        }
        silent_rows += got.len();
        got.sort_unstable();
        assert_eq!(got, want, "{at}");
        for (k, d) in decisions.iter().enumerate() {
            assert!(
                listed.contains(&(k as u32)) || d.chosen == 88,
                "{at}: decision {k} (slot {}) is in no row",
                d.chosen
            );
        }
    }
    assert!(silent_rows > 100, "{silent_rows}");
    for kind in [
        "pass",
        "bid",
        "contract",
        "king",
        "talonTaken",
        "announce",
        "kontra",
        "play",
    ] {
        assert!(
            kinds.get(kind).is_some_and(|&n| n >= 10),
            "{kind}: {kinds:?}"
        );
    }
}

// --------------------------------------------------------------------------
// Criterion 20: the hints of a deal are kept in the snapshot.
// --------------------------------------------------------------------------

/// Three hints in deal 1, one of them asked twice; none in deal 2. The
/// count follows the deal into its row, survives a restore at every point,
/// and a session without hints writes the snapshot of before spec 025.
#[test]
fn c20_hints_are_counted_by_decision_and_survive_a_restore() {
    let model = model();
    let mut s = session(11, Level::Rules, Rules::DEFAULT);
    assert!(!s.snapshot().to_json().contains("hints"));
    let mut asked = Vec::new();
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            if asked.len() < 3 {
                let e = s.explain(&model).unwrap();
                assert_eq!(s.explain(&model).unwrap(), e, "asked again");
                asked.push(e.decision);
            }
            let slot = user_slot(s.table().game());
            s.apply_user(slot).unwrap();
        } else {
            s.bot_step().unwrap();
        }
        assert_eq!(s.hints(), asked);
        let again = Session::restore(&Snapshot::from_json(&s.snapshot().to_json()).unwrap());
        assert_eq!(again.unwrap().hints(), asked);
    }
    assert_eq!(asked.len(), 3);
    s.next_deal().unwrap();
    assert_eq!(s.rows()[0].hints, asked);
    assert!(s.hints().is_empty());
    let text = s.snapshot().to_json();
    let again = Session::restore(&Snapshot::from_json(&text).unwrap()).unwrap();
    assert_eq!(again.rows()[0].hints, asked);

    // A refused request is no hint.
    let mut s = session(12, Level::Rules, Rules::DEFAULT);
    while s.table().to_act() == Some(USER) {
        let slot = user_slot(s.table().game());
        s.apply_user(slot).unwrap();
    }
    assert!(s.explain(&model).is_err());
    assert!(s.hints().is_empty());
}

/// Criterion 21: the warm step fills the cache and nothing else. No hint is
/// counted, the snapshot stays, and the hint after it has the same bits as
/// the first one of a session that was never warmed.
#[test]
fn c21_the_warm_step_changes_no_hint_and_no_snapshot() {
    let model = model();
    let mut warmed = session(13, Level::Rules, Rules::DEFAULT);
    let mut compared = 0;
    while !warmed.table().is_over() {
        if warmed.table().to_act() != Some(USER) {
            assert!(warmed.warm(&model).is_err(), "not the user's turn");
            warmed.bot_step().unwrap();
            continue;
        }
        let before = warmed.snapshot().to_json();
        warmed.warm(&model).unwrap();
        assert!(warmed.hints().is_empty());
        assert_eq!(warmed.snapshot().to_json(), before);
        let restore = |text: &str| Session::restore(&Snapshot::from_json(text).unwrap()).unwrap();
        let cold = restore(&before).explain(&model).unwrap();
        assert_eq!(warmed.explain(&model).unwrap(), cold);
        compared += 1;
        let slot = user_slot(warmed.table().game());
        // Back to a session without a hint, warmed the same way.
        warmed = restore(&before);
        warmed.warm(&model).unwrap();
        warmed.apply_user(slot).unwrap();
    }
    assert!(compared > 12, "{compared} decisions");
}
