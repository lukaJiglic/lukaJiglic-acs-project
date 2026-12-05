//! Native tests of the binding (spec 019, criteria 1 to 7, 9 and 10).
//! Criterion 8 and the WASM side of 7 are in `golden.rs` and the Node test.

use tarok_engine::{Action, CardSet, Deal, Game, Phase, Seat, record::Record};
use tarok_wasm::{
    Level, Session, SessionError, Snapshot, Table, TableError, USER, UserView, deal_seed,
    first_dealer, parity::Picker,
};

const LEVELS: [Option<Level>; 4] = [
    None,
    Some(Level::Rules),
    Some(Level::Rules),
    Some(Level::Rules),
];

/// Plays the table to the end: the user by `pick`, the bots by themselves.
fn play_out(table: &mut Table, pick: &mut Picker) {
    while !table.is_over() {
        if table.to_act() == Some(USER) {
            let legal = table.legal();
            table.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            table.bot_step().unwrap();
        }
    }
}

// ---- Criterion 1: the crate. ----

#[test]
fn c01_depends_on_engine_and_bots_without_default_features() {
    let toml = include_str!("../Cargo.toml");
    assert!(toml.contains(r#"tarok-engine = { path = "../../engine", default-features = false }"#));
    assert!(toml.contains(r#"tarok-bots = { path = "../../bots", default-features = false }"#));
    assert!(toml.contains(r#"wasm-bindgen = "=0.2.130""#));
}

#[test]
fn c01_no_unsafe() {
    let lib = include_str!("../src/lib.rs");
    assert!(lib.contains("#![forbid(unsafe_code)]"));
}

// ---- Criterion 2: the table's operations. ----

#[test]
fn c02_table_from_seed_dealer_radelci_and_levels() {
    let table = Table::new(5, 1, Seat::ALL[2], [1, 0, 0, 2], LEVELS);
    let view = table.view();
    assert_eq!(view.dealer, 2);
    assert_eq!(view.forehand, 3);
    assert_eq!(view.radelci, [1, 0, 0, 2]);
    assert_eq!(view.hand.len(), 12);
    assert_eq!(view.phase, "bidding");
    // The cards are those of the deal's seed.
    let deal = Deal::from_seed(deal_seed(5, 1));
    let hand: Vec<u8> = deal.hand(USER).iter().map(|c| c.index()).collect();
    assert_eq!(view.hand, hand);
}

#[test]
fn c02_bots_act_until_the_user_or_the_end() {
    let mut table = Table::new(11, 1, Seat::ALL[0], [0; 4], LEVELS);
    // Seat 0 deals; seat 1 is forehand and seat 2, a bot, speaks first.
    assert_eq!(table.to_act(), Some(Seat::ALL[2]));
    assert!(
        table.legal().is_empty(),
        "no legal set while a bot is to act"
    );
    assert_eq!(table.apply_user(0), Err(TableError::NotYourTurn));
    let mv = table.bot_step().unwrap();
    assert_eq!(mv.seat, 2);
    let mut pick = Picker::new(1);
    play_out(&mut table, &mut pick);
    assert!(table.result().is_some());
    assert_eq!(table.bot_step(), Err(TableError::Over));
}

#[test]
fn c02_snapshot_and_restore_rebuild_the_bots() {
    for level in [Level::Rules, Level::Random] {
        let levels = [None, Some(level), Some(level), Some(level)];
        for seed in 0..40u64 {
            let mut a = Table::new(seed, 3, Seat::ALL[(seed % 4) as usize], [0; 4], levels);
            let mut pick = Picker::new(seed);
            // Stop somewhere in the deal.
            let stop = 5 + (seed as usize * 7) % 50;
            let mut steps = 0;
            while !a.is_over() && steps < stop {
                if a.to_act() == Some(USER) {
                    let legal = a.legal();
                    a.apply_user(legal[pick.index(legal.len())]).unwrap();
                } else {
                    a.bot_step().unwrap();
                }
                steps += 1;
            }
            let mut b =
                Table::replay(seed, 3, a.dealer(), a.radelci(), levels, &a.actions()).unwrap();
            assert_eq!(a.view(), b.view());
            assert_eq!(a.legal(), b.legal());
            // From here both play the same way: the bots were rebuilt.
            let mut pa = pick.clone();
            let mut pb = pick;
            play_out(&mut a, &mut pa);
            play_out(&mut b, &mut pb);
            assert_eq!(a.actions(), b.actions(), "seed {seed} {level:?}");
            assert_eq!(a.result().unwrap().entries, b.result().unwrap().entries);
        }
    }
}

#[test]
fn c02_replay_refuses_actions_the_bots_did_not_take() {
    let mut a = Table::new(3, 1, Seat::ALL[2], [0; 4], LEVELS);
    // Seat 2 deals; seat 3 is forehand; seat 0, the user, speaks first.
    a.apply_user(0).unwrap();
    a.bot_step().unwrap();
    let mut actions = a.actions();
    // Change the bot's action to another legal bid or pass.
    let mut probe = Game::with_radelci(&Deal::from_seed(deal_seed(3, 1)), Seat::ALL[2], [0; 4]);
    probe
        .apply(Action::from_slot(actions[0] as usize).unwrap())
        .unwrap();
    let other = probe
        .legal_actions()
        .iter()
        .map(|x| x.slot() as u16)
        .find(|&s| s != actions[1])
        .unwrap();
    actions[1] = other;
    assert!(matches!(
        Table::replay(3, 1, Seat::ALL[2], [0; 4], LEVELS, &actions),
        Err(TableError::NotTheBotsAction { .. })
    ));
}

// ---- Criterion 3: actions as slots; an illegal slot changes nothing. ----

#[test]
fn c03_illegal_slots_are_refused_and_change_nothing() {
    // Seat 2 deals, so the user speaks first.
    let mut table = Table::new(8, 1, Seat::ALL[2], [0; 4], LEVELS);
    assert_eq!(table.to_act(), Some(USER));
    let before = table.view();
    let legal = table.legal();
    for slot in [200u16, 159, 144, 90, 23, 88] {
        if legal.contains(&slot) {
            continue;
        }
        assert!(
            matches!(table.apply_user(slot), Err(TableError::Illegal { .. })),
            "slot {slot}"
        );
        assert_eq!(table.view(), before);
        assert_eq!(table.actions(), Vec::<u16>::new());
    }
    assert!(legal.iter().all(|&s| s < 160));
}

#[test]
fn c03_legal_slots_are_the_engines() {
    let mut pick = Picker::new(77);
    for seed in 0..50 {
        let mut table = Table::new(seed, 1, Seat::ALL[(seed % 4) as usize], [0; 4], LEVELS);
        while !table.is_over() {
            if table.to_act() == Some(USER) {
                let engine: Vec<u16> = table
                    .game()
                    .legal_actions()
                    .iter()
                    .map(|a| a.slot() as u16)
                    .collect();
                assert_eq!(table.legal(), engine);
                let legal = table.legal();
                table.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                table.bot_step().unwrap();
            }
        }
    }
}

// ---- Criterion 5: the information rule (D94). ----

/// The user's hand and the public history are kept; the other three seats'
/// unplayed, unshown cards are dealt among them again, keeping each seat's
/// count. Returns a game in which the same actions are replayed, if they
/// are all legal there.
fn swapped(
    game: &Game,
    seed: u64,
    dealer: Seat,
    radelci: [u8; 4],
    pick: &mut Picker,
) -> Option<Game> {
    let deal = Deal::from_seed(seed);
    let full = game.full();
    let public = game.public();
    let declarer = public.declarer();
    // Cards each seat has played or shown so far stay with it.
    let mut fixed = [CardSet::EMPTY; 4];
    for trick in public.tricks() {
        for (k, card) in trick.cards.iter().enumerate() {
            fixed[trick.leader.plus(k).index()].insert(*card);
        }
    }
    if let Some(leader) = public.leader() {
        for (k, card) in public.current_trick().iter().enumerate() {
            fixed[leader.plus(k).index()].insert(*card);
        }
    }
    // The declarer's discards and the cards it took from the talon stay too.
    let taken = public.taken_cards();
    if let Some(d) = declarer {
        fixed[d.index()] = fixed[d.index()] | full.discards();
    }
    let mut pool: Vec<_> = Vec::new();
    let mut counts = [0usize; 4];
    for seat in [1usize, 2, 3] {
        let original = deal.hand(Seat::ALL[seat]);
        let free = original.difference(fixed[seat]);
        counts[seat] = free.len() as usize;
        pool.extend(free.iter());
    }
    // The talon joins the pool where the user has not seen it: all of it
    // before it is shown (and in berač, solo brez, valat), and in klop the
    // cards not yet given to a trick.
    let talon = deal.talon();
    let given = public.klop_talon();
    let talon_free: Vec<usize> = (0..6)
        .filter(|&k| public.talon().is_none() && !given.contains(talon[k]))
        .collect();
    pool.extend(talon_free.iter().map(|&k| talon[k]));
    // A fresh deal of the pool.
    for i in (1..pool.len()).rev() {
        let j = pick.index(i + 1);
        pool.swap(i, j);
    }
    let mut hands = deal.hands();
    let mut at = 0;
    for seat in [1usize, 2, 3] {
        let original = deal.hand(Seat::ALL[seat]);
        let kept = original.intersection(fixed[seat]).difference(taken);
        let mut hand = kept;
        for card in &pool[at..at + counts[seat]] {
            hand.insert(*card);
        }
        at += counts[seat];
        hands[seat] = hand;
    }
    let mut new_talon = talon;
    for &k in &talon_free {
        new_talon[k] = pool[at];
        at += 1;
    }
    let alt = Deal::new(hands, new_talon).ok()?;
    let mut g = Game::with_radelci(&alt, dealer, radelci);
    for action in full.actions() {
        g.apply(action).ok()?;
    }
    Some(g)
}

#[test]
fn c05_views_do_not_depend_on_hidden_cards() {
    let mut pick = Picker::new(2024);
    let mut compared = 0u32;
    let mut differing = 0u32;
    let mut deals_with_compare = 0u32;
    for n in 0..1000u64 {
        let dealer = Seat::ALL[(n % 4) as usize];
        let mut table = Table::new(
            n,
            1,
            dealer,
            [0; 4],
            [
                None,
                Some(Level::Random),
                Some(Level::Random),
                Some(Level::Random),
            ],
        );
        let seed = deal_seed(n, 1);
        let mut any = false;
        while !table.is_over() {
            if table.to_act() == Some(USER) {
                // Several different hidden layouts with the same history.
                for _ in 0..3 {
                    if let Some(alt) = swapped(table.game(), seed, dealer, [0; 4], &mut pick) {
                        let a = tarok_wasm::UserView::of(table.game(), USER);
                        let b = tarok_wasm::UserView::of(&alt, USER);
                        assert_eq!(a, b, "deal {n}");
                        compared += 1;
                        if alt.full().hands() != table.game().full().hands() {
                            differing += 1;
                        }
                        any = true;
                    }
                }
                let legal = table.legal();
                table.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                table.bot_step().unwrap();
            }
        }
        if any {
            deals_with_compare += 1;
        }
    }
    eprintln!(
        "criterion 5: {compared} views compared ({differing} with other hidden hands) in {deals_with_compare} deals"
    );
    assert!(
        differing * 10 >= compared * 8,
        "most comparisons must have other hidden hands"
    );
    assert!(deals_with_compare >= 900);
    assert!(compared >= 10_000);
}

#[test]
fn c05_view_holds_no_hidden_cards() {
    // A direct check: no card of another hand, nor an unshown talon card,
    // appears in the view before the deal is over.
    let mut pick = Picker::new(5);
    for n in 0..300u64 {
        let mut table = Table::new(n, 2, Seat::ALL[(n % 4) as usize], [0; 4], LEVELS);
        while !table.is_over() {
            let game = table.game();
            let view = table.view();
            let own = game.private(USER).hand();
            for card in &view.hand {
                assert!(own.iter().any(|c| c.index() == *card));
            }
            if let Some(talon) = view.talon {
                // Shown only where the engine shows it.
                assert!(game.public().talon().is_some());
                assert_eq!(talon.len(), 6);
            }
            assert!(view.own_discards.is_empty() || game.public().declarer() == Some(USER));
            if table.to_act() == Some(USER) {
                let legal = table.legal();
                table.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                table.bot_step().unwrap();
            }
        }
    }
}

#[test]
fn c05_no_talon_in_berac_solo_brez_and_valat() {
    let mut pick = Picker::new(9);
    let mut seen = 0;
    for n in 0..3000u64 {
        let mut table = Table::new(
            n,
            1,
            Seat::ALL[(n % 4) as usize],
            [0; 4],
            [
                None,
                Some(Level::Random),
                Some(Level::Random),
                Some(Level::Random),
            ],
        );
        while !table.is_over() {
            let c = table.game().public().contract();
            // Berač 7, solo brez 8, valat 11.
            if c.is_some_and(|c| matches!(c.index(), 7 | 8 | 11)) {
                assert!(table.view().talon.is_none(), "deal {n}");
                seen += 1;
            }
            if table.to_act() == Some(USER) {
                let legal = table.legal();
                table.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                table.bot_step().unwrap();
            }
        }
    }
    assert!(seen > 0);
}

/// Every card the view names, but the called king (a name, not a place).
fn cards_in_view(v: &UserView) -> Vec<u8> {
    let mut out = v.hand.clone();
    out.extend(v.talon.clone().unwrap_or_default());
    out.extend(&v.shown_discards);
    out.extend(&v.own_discards);
    for t in &v.tricks {
        out.extend(t.cards);
        out.extend(t.gift);
    }
    out.extend(v.current.iter().map(|p| p.card));
    out.extend(v.shown_hand.clone().unwrap_or_default());
    for e in &v.events {
        if matches!(e.kind, "talonShown" | "discardShown" | "play" | "klopTalon") {
            out.extend(e.value);
        }
    }
    out
}

/// A direct check beside the swap test: before the end, no card in another
/// seat's hand, no hidden discard of a bot declarer and no unseen talon
/// card appears anywhere in the view.
#[test]
fn c05_no_hidden_card_anywhere_in_the_view() {
    let mut pick = Picker::new(31);
    let mut checked = 0u32;
    let mut bot_declarer_discards = 0u32;
    for n in 0..1000u64 {
        let level = if n % 2 == 0 {
            Level::Rules
        } else {
            Level::Random
        };
        let mut table = Table::new(
            n,
            1,
            Seat::ALL[(n % 4) as usize],
            [0; 4],
            [None, Some(level), Some(level), Some(level)],
        );
        while !table.is_over() {
            let game = table.game();
            let public = game.public();
            let full = game.full();
            let mut hidden = CardSet::EMPTY;
            for seat in [1usize, 2, 3] {
                hidden = hidden | full.hand(Seat::ALL[seat]);
            }
            if public.declarer().is_some_and(|d| d != USER) {
                // A discard is secret unless it is a shown tarok or was seen in
                // the shown talon before the declarer took it.
                let mut seen = public.shown_discards();
                if let Some(talon) = public.talon() {
                    for card in talon {
                        seen.insert(card);
                    }
                }
                let secret = full.discards().difference(seen);
                if !secret.is_empty() {
                    bot_declarer_discards += 1;
                }
                hidden = hidden | secret;
            }
            if public.talon().is_none() {
                for card in full.talon() {
                    if !public.klop_talon().contains(card) && !public.taken_cards().contains(card) {
                        hidden.insert(card);
                    }
                }
            }
            // Cards seen in the shown talon are public wherever they go.
            if let Some(talon) = public.talon() {
                for card in talon {
                    hidden.remove(card);
                }
            }
            for card in cards_in_view(&table.view()) {
                let c = tarok_engine::Card::from_index(card).unwrap();
                assert!(
                    !hidden.contains(c),
                    "deal {n}: hidden card {card} in the view"
                );
            }
            checked += 1;
            if table.to_act() == Some(USER) {
                let legal = table.legal();
                table.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                table.bot_step().unwrap();
            }
        }
    }
    eprintln!(
        "criterion 5: {checked} views checked directly; {bot_declarer_discards} with a bot declarer's hidden discards"
    );
    assert!(bot_declarer_discards > 1000);
}

// ---- Criterion 6: the bots of their level; illegal bot actions refused. ----

#[test]
fn c06_bots_play_as_the_arena_builds_them() {
    use tarok_bots::{BotKind, BotView, Key, Letter};
    for (level, kind) in [
        (Level::Rules, BotKind::RuleV0),
        (Level::Random, BotKind::SilentRandom),
    ] {
        let levels = [None, Some(level), Some(level), Some(level)];
        for n in 0..30u64 {
            let session_seed = 1000 + n;
            let deal = 4;
            let dealer = Seat::ALL[(n % 4) as usize];
            let mut table = Table::new(session_seed, deal, dealer, [0; 4], levels);
            // The same bots, made by hand as the arena makes them.
            let mut bots: Vec<_> = Seat::ALL
                .iter()
                .map(|s| {
                    kind.make(Key {
                        seed: session_seed,
                        deal,
                        seat: s.index() as u8,
                        letter: Letter::A,
                    })
                })
                .collect();
            let mut pick = Picker::new(n);
            while !table.is_over() {
                let seat = table.to_act().unwrap();
                if seat == USER {
                    let legal = table.legal();
                    table.apply_user(legal[pick.index(legal.len())]).unwrap();
                    continue;
                }
                let game = table.game();
                let legal = game.legal_actions();
                let expected =
                    bots[seat.index()].act(&BotView::new(game.public(), game.private(seat), legal));
                let mv = table.bot_step().unwrap();
                assert_eq!(mv.seat as usize, seat.index());
                assert_eq!(mv.slot as usize, expected.action.slot());
            }
        }
    }
}

#[test]
fn c06_level_names() {
    assert_eq!(Level::from_name("rules"), Some(Level::Rules));
    assert_eq!(Level::from_name("random"), Some(Level::Random));
    assert_eq!(
        Level::Random.bot_kind(),
        Some(tarok_bots::BotKind::SilentRandom)
    );
    assert_eq!(Level::Rules.bot_kind(), Some(tarok_bots::BotKind::RuleV0));
    assert_eq!(Level::from_name("agent"), None);
}

// ---- Criterion 7: the same inputs give the same deal (native half). ----

#[test]
fn c07_same_inputs_same_deal() {
    for seed in 0..20 {
        let mut a = Table::new(seed, 2, Seat::ALL[1], [0; 4], LEVELS);
        let mut b = Table::new(seed, 2, Seat::ALL[1], [0; 4], LEVELS);
        play_out(&mut a, &mut Picker::new(seed));
        play_out(&mut b, &mut Picker::new(seed));
        assert_eq!(a.actions(), b.actions());
        assert_eq!(a.result(), b.result());
    }
}

// ---- Criterion 9: the game record. ----

#[test]
fn c09_record_replays_to_the_same_entries() {
    for seed in 0..60 {
        let mut table = Table::new(
            seed,
            1,
            Seat::ALL[(seed % 4) as usize],
            [(seed % 2) as u8, 0, 1, 0],
            LEVELS,
        );
        play_out(&mut table, &mut Picker::new(seed + 7));
        let result = table.result().unwrap();
        let record = Record::from_json(&result.record).unwrap();
        assert_eq!(record.engine_version, tarok_engine::VERSION);
        assert_eq!(record.seed, deal_seed(seed, 1).to_string());
        let game = record.replay().unwrap();
        assert_eq!(game.score().unwrap().entries(), result.entries);
    }
}

// ---- Criterion 10: the session lives in the binding. ----

#[test]
fn c10_first_dealer_from_seed_then_one_seat_per_deal() {
    let mut s = Session::new(42, Level::Rules);
    let first = first_dealer(42);
    assert_eq!(s.table().dealer(), first);
    for k in 1..5 {
        play_out(s.table_mut(), &mut Picker::new(k));
        s.next_deal().unwrap();
        assert_eq!(s.table().dealer(), first.plus(k as usize));
        assert_eq!(s.deal_number(), k + 1);
    }
}

#[test]
fn c10_next_deal_needs_a_finished_deal() {
    let mut s = Session::new(1, Level::Rules);
    assert_eq!(s.next_deal(), Err(SessionError::DealNotOver));
}

/// A session of three deals that ends with radelci left, written out: the
/// seed is chosen so that a klop or a high contract gives radelci.
#[test]
fn c10_three_deals_end_with_radelci_settled() {
    let (seed, picks) = find_session_with_radelci();
    let mut s = Session::new(seed, Level::Random);
    let mut totals = [0i32; 4];
    let mut radelci = [0u8; 4];
    for (k, p) in picks.iter().enumerate() {
        play_out(s.table_mut(), &mut Picker::new(*p));
        let result = s.table().result().unwrap();
        // Radelci per seat after each deal come from the engine.
        let mut game = Game::with_radelci(
            &Deal::from_seed(deal_seed(seed, k as u64 + 1)),
            s.table().dealer(),
            radelci,
        );
        for slot in s.table().actions() {
            game.apply(Action::from_slot(slot as usize).unwrap())
                .unwrap();
        }
        let score = game.score().unwrap();
        assert_eq!(result.radelci_after, score.radelci_after());
        for (total, entry) in totals.iter_mut().zip(score.entries()) {
            *total += entry;
        }
        radelci = score.radelci_after();
        if k + 1 < picks.len() {
            s.next_deal().unwrap();
        } else {
            s.book();
        }
        assert_eq!(s.totals(), totals);
        assert_eq!(s.radelci(), radelci);
    }
    assert!(
        radelci.iter().any(|&r| r > 0),
        "the session must end with radelci left"
    );
    let settlement = s.end().unwrap();
    for i in 0..4 {
        assert_eq!(settlement.penalty[i], -70 * i32::from(radelci[i]));
        assert_eq!(settlement.totals[i], totals[i] - 70 * i32::from(radelci[i]));
    }
    assert!(s.is_ended());
    assert_eq!(s.next_deal(), Err(SessionError::Ended));
    assert_eq!(s.rows().len(), 3);
}

fn find_session_with_radelci() -> (u64, [u64; 3]) {
    for seed in 0..500u64 {
        let picks = [seed, seed + 1, seed + 2];
        let mut s = Session::new(seed, Level::Random);
        for (k, p) in picks.iter().enumerate() {
            play_out(s.table_mut(), &mut Picker::new(*p));
            if k + 1 < picks.len() {
                s.next_deal().unwrap();
            } else {
                s.book();
            }
        }
        if s.radelci().iter().any(|&r| r > 0) {
            return (seed, picks);
        }
    }
    panic!("no session with radelci in 500 seeds");
}

#[test]
fn c10_snapshot_round_trip_mid_session() {
    let mut s = Session::new(77, Level::Rules);
    play_out(s.table_mut(), &mut Picker::new(1));
    s.next_deal().unwrap();
    let mut pick = Picker::new(2);
    for _ in 0..20 {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.table_mut()
                .apply_user(legal[pick.index(legal.len())])
                .unwrap();
        } else {
            s.table_mut().bot_step().unwrap();
        }
    }
    let json = s.snapshot().to_json();
    let back = Session::restore(&Snapshot::from_json(&json).unwrap()).unwrap();
    assert_eq!(back.table().view(), s.table().view());
    assert_eq!(back.totals(), s.totals());
    assert_eq!(back.rows(), s.rows());
    assert_eq!(back.deal_number(), 2);
    assert!(json.contains(&format!("\"engine_version\":\"{}\"", tarok_engine::VERSION)));
}

#[test]
fn c10_phase_names_cover_the_engine() {
    // Every phase has a name in the view.
    for phase in [
        Phase::Bidding,
        Phase::ContractChoice,
        Phase::KingCall,
        Phase::TalonPick,
        Phase::Discard,
        Phase::Announcements,
        Phase::Play,
        Phase::Over,
    ] {
        assert!(!tarok_wasm::view::phase_name(phase).is_empty());
    }
}

// ---- Paths named by the review pass. ----

/// A bot that always passes, legal or not.
struct AlwaysPass;

impl tarok_bots::Bot for AlwaysPass {
    fn act(&mut self, _view: &tarok_bots::BotView<'_>) -> tarok_bots::Choice {
        tarok_bots::Choice {
            action: Action::Pass,
            line: None,
        }
    }
}

#[test]
fn c06_an_illegal_bot_action_is_refused_and_changes_nothing() {
    let mut pick = Picker::new(4);
    for n in 0..200u64 {
        let mut table = Table::new(n, 1, Seat::ALL[(n % 4) as usize], [0; 4], LEVELS);
        // Play to the first bot decision outside the bidding.
        while !table.is_over()
            && (table.game().phase() == Phase::Bidding || table.to_act() == Some(USER))
        {
            if table.to_act() == Some(USER) {
                let legal = table.legal();
                table.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                table.bot_step().unwrap();
            }
        }
        let Some(seat) = table.to_act() else { continue };
        if table.game().legal_actions().contains(Action::Pass) {
            continue;
        }
        table.replace_bot(seat, Box::new(AlwaysPass));
        let before = (table.view(), table.actions());
        assert_eq!(
            table.bot_step(),
            Err(TableError::BotIllegal {
                seat: seat.index() as u8,
                slot: 0
            })
        );
        assert_eq!((table.view(), table.actions()), before);
        return;
    }
    panic!("no bot decision outside the bidding found");
}

fn play_session_deal(s: &mut Session, pick: &mut Picker) {
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
}

#[test]
fn c10_an_ended_session_refuses_every_action() {
    let mut s = Session::new(9, Level::Rules);
    play_session_deal(&mut s, &mut Picker::new(1));
    s.next_deal().unwrap();
    s.end().unwrap();
    assert_eq!(s.bot_step().err(), Some(SessionError::Ended));
    assert_eq!(s.apply_user(0), Err(SessionError::Ended));
    assert_eq!(s.end(), Err(SessionError::Ended));
    assert_eq!(s.next_deal(), Err(SessionError::Ended));
}

#[test]
fn c10_end_drops_an_unfinished_deal() {
    let mut s = Session::new(10, Level::Rules);
    play_session_deal(&mut s, &mut Picker::new(2));
    s.next_deal().unwrap();
    let mut pick = Picker::new(3);
    for _ in 0..10 {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
    let totals = s.totals();
    let settlement = s.end().unwrap();
    assert_eq!(s.rows().len(), 1, "only the finished deal is booked");
    for ((total, before), penalty) in settlement.totals.iter().zip(totals).zip(settlement.penalty) {
        assert_eq!(*total, before + penalty);
    }
}

fn mid_session_snapshot() -> Snapshot {
    let mut s = Session::new(77, Level::Rules);
    play_session_deal(&mut s, &mut Picker::new(1));
    s.next_deal().unwrap();
    let mut pick = Picker::new(2);
    for _ in 0..12 {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
    s.snapshot()
}

/// D135: a session of another engine version resumes when it replays;
/// otherwise the error says so and names both versions.
#[test]
fn c10_another_engine_version() {
    let mut snap = mid_session_snapshot();
    snap.engine_version = "0.0.0-made-up".into();
    let back = Session::restore(&snap).unwrap();
    assert_eq!(back.deal_number(), 2);
    // Change the last bot action: it no longer replays.
    let last = snap.current.actions.len() - 1;
    snap.current.actions[last] ^= 1;
    match Session::restore(&snap) {
        Err(SessionError::OtherEngine {
            found, expected, ..
        }) => {
            assert_eq!(found, "0.0.0-made-up");
            assert_eq!(expected, tarok_engine::VERSION);
        }
        other => panic!("expected OtherEngine, got {:?}", other.err()),
    }
}

#[test]
fn c10_a_tampered_snapshot_is_refused() {
    let good = mid_session_snapshot();
    let mut radelci = good.clone();
    radelci.current.radelci[2] += 1;
    assert_eq!(
        Session::restore(&radelci).err(),
        Some(SessionError::Snapshot("radelci".into()))
    );
    let mut dealer = good.clone();
    dealer.current.dealer = (dealer.current.dealer + 1) % 4;
    assert_eq!(
        Session::restore(&dealer).err(),
        Some(SessionError::Snapshot("dealer".into()))
    );
    let mut deal = good.clone();
    deal.current.deal = 5;
    assert_eq!(
        Session::restore(&deal).err(),
        Some(SessionError::Snapshot("deal numbers".into()))
    );
    assert!(Session::restore(&good).is_ok());
}

/// The radelc mark of the result comes from the engine (criterion 48).
#[test]
fn c48_doubled_seats_come_from_the_engine() {
    let mut pick = Picker::new(12);
    let mut seen = 0;
    for n in 0..400u64 {
        let radelci = [(n % 2) as u8, ((n / 2) % 2) as u8, ((n / 4) % 2) as u8, 1];
        let mut table = Table::new(
            n,
            1,
            Seat::ALL[(n % 4) as usize],
            radelci,
            [
                None,
                Some(Level::Random),
                Some(Level::Random),
                Some(Level::Random),
            ],
        );
        play_out(&mut table, &mut pick);
        let r = table.result().unwrap();
        for s in 0..4 {
            if r.doubled[s] {
                seen += 1;
                assert!(r.radelci_before.iter().any(|&x| x > 0));
                let p = r.parts[s];
                // Klop: +140 for an empty klop; otherwise every doubled part is even.
                if r.contract == Some(0) {
                    assert_eq!(p[8], 140);
                } else {
                    assert!(p[..7].iter().all(|v| v % 2 == 0), "deal {n} seat {s}");
                    let d = r.declarer.unwrap() as usize;
                    assert!(
                        s == d || Some(s as u8) == r.partner,
                        "deal {n}: only the declarer's side is doubled"
                    );
                    assert!(radelci[d] > 0);
                }
            }
        }
        // No radelci at the start: nothing is doubled.
        let mut plain = Table::new(n, 1, Seat::ALL[(n % 4) as usize], [0; 4], LEVELS);
        play_out(&mut plain, &mut pick);
        assert_eq!(plain.result().unwrap().doubled, [false; 4]);
    }
    assert!(seen > 20);
}
