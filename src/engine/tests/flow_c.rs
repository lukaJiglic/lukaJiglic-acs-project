//! Spec 010, deal flow C: klop, berač, solo brez, valat as a contract,
//! kontra in the high contracts and radelci. Criteria 6 to 42, with the
//! answers D160 to D166.
//!
//! Seats in the built deals: A is forehand (seat 0), then B, C, D; D deals.
//! The whole deals of criteria 15, 18, 21, 22 and 24 are fixed seeds of
//! `seeded_game_c`; the expected entries were worked out by hand from the
//! printed piles and tricks, and are written here as numbers.

mod common;

use common::built::{S, top_taroks};
use common::encoding::{block, card_bits, features};
use common::flow::{A, B, C, D, act, deal_with, game, seeded_game_c, seeded_game_c_with};
use common::{court, pip, tarok};
use tarok_engine::encode::{self, observe, rewards};
use tarok_engine::record::Record;
#[cfg(feature = "vecenv")]
use tarok_engine::vecenv::{DEALS_PER_RUN, VecEnv};
use tarok_engine::{
    Action, Card, CardSet, Contract, Deal, EventKind, Game, Phase, Rank, Seat, Suit, Target,
    points, score, trick,
};

fn seat(index: u8) -> Seat {
    Seat::new(index).unwrap()
}

fn set(cards: &[Card]) -> CardSet {
    cards.iter().copied().collect()
}

fn srce(rank: Rank) -> Card {
    court(Suit::Srce, rank)
}

/// The legal cards under the duty to beat and the pagat rule.
fn negative(hand: &[Card], table: &[Card]) -> CardSet {
    trick::legal_cards_negative(set(hand), table)
}

/// The tricks each seat won.
fn tricks_won(game: &Game) -> [usize; 4] {
    let mut won = [0; 4];
    for trick in game.public().tricks() {
        won[trick.winner.index()] += 1;
    }
    won
}

/// Every action of a deal so far.
fn actions(game: &Game) -> Vec<Action> {
    game.full().actions().collect()
}

// --- Criteria 7 and 8: the duty to beat and the pagat rule ----------------

#[test]
fn c07_a_seat_must_beat_the_highest_card_if_it_can() {
    // A tarok is led: only the taroks that beat it.
    assert_eq!(
        negative(&[tarok(5), tarok(12), srce(Rank::Kralj)], &[tarok(10)]),
        set(&[tarok(12)])
    );
    // None beats it: every tarok, as under spec 002.
    assert_eq!(
        negative(&[tarok(5), tarok(7), srce(Rank::Kralj)], &[tarok(10)]),
        set(&[tarok(5), tarok(7)])
    );
    // A suit is led: follow suit with a higher card.
    assert_eq!(
        negative(
            &[srce(Rank::Fant), srce(Rank::Dama), tarok(3)],
            &[srce(Rank::Kaval)]
        ),
        set(&[srce(Rank::Dama)])
    );
    // A tarok was played on the led suit: no srce beats it, every srce is
    // legal.
    assert_eq!(
        negative(
            &[srce(Rank::Fant), srce(Rank::Kralj), tarok(3)],
            &[srce(Rank::Kaval), tarok(5)]
        ),
        set(&[srce(Rank::Fant), srce(Rank::Kralj)])
    );
    // Void in the led suit: a tarok, and every tarok beats a suit card.
    assert_eq!(
        negative(
            &[tarok(7), tarok(9), court(Suit::Karo, Rank::Kralj)],
            &[srce(Rank::Kaval)]
        ),
        set(&[tarok(7), tarok(9)])
    );
    // The duty is against the highest card, not the led one.
    assert_eq!(
        negative(&[tarok(8), tarok(15)], &[tarok(2), tarok(12)]),
        set(&[tarok(15)])
    );
}

#[test]
fn c08_the_pagat_only_as_the_last_legal_card() {
    // Void in srce, the pagat and the tarok VII: only the VII.
    assert_eq!(
        negative(
            &[Card::PAGAT, tarok(7), court(Suit::Karo, Rank::Kralj)],
            &[srce(Rank::Kaval)]
        ),
        set(&[tarok(7)])
    );
    // The pagat is the only tarok of a seat void in srce: it must be played.
    assert_eq!(
        negative(
            &[Card::PAGAT, court(Suit::Karo, Rank::Kralj)],
            &[srce(Rank::Kaval)]
        ),
        set(&[Card::PAGAT])
    );
    // The spec's test: škis and mond in the trick, the pagat and the VII in
    // hand. The pagat would take the trick (S40 a), but the pagat rule
    // comes first (reading 1): only the VII.
    assert_eq!(
        negative(&[Card::PAGAT, tarok(7)], &[S, Card::MOND]),
        set(&[tarok(7)])
    );
    // On the lead the pagat is not legal while another card is.
    assert_eq!(
        negative(&[Card::PAGAT, srce(Rank::Kralj)], &[]),
        set(&[srce(Rank::Kralj)])
    );
    assert_eq!(negative(&[Card::PAGAT], &[]), set(&[Card::PAGAT]));
}

#[test]
fn c09_trula_in_one_trick_in_klop_follows_s40_a() {
    // The trick rule is that of spec 013: the pagat after škis and mond
    // wins, the pagat before them does not.
    assert_eq!(trick::winner(&[S, Card::MOND, Card::PAGAT, tarok(4)]), 2);
    assert_eq!(trick::winner(&[Card::PAGAT, S, Card::MOND, tarok(4)]), 1);
}

// --- Criteria 6 and 10: klop ---------------------------------------------

#[test]
fn c06_c10_klop_play_and_its_talon() {
    let mut checked = 0;
    let mut klop_deals = 0;
    for seed in 0..400u64 {
        let game = seeded_game_c_with(seed, [0; 4], |game| {
            let public = game.public();
            if public.contract() != Some(Contract::Klop) {
                return;
            }
            // Criterion 10 (D160): the card of a trick is given after its
            // fourth card, never while the trick is played.
            let done = public.tricks().len();
            assert_eq!(public.klop_talon().len() as usize, done.min(6));
            assert_eq!(public.talon(), None);
            checked += 1;
        });
        let public = game.public();
        if public.contract() != Some(Contract::Klop) {
            continue;
        }
        klop_deals += 1;
        // Criterion 6: no declarer, no king call, talon pick, discard or
        // round; forehand leads.
        assert_eq!(public.declarer(), None);
        assert!(
            actions(&game)
                .iter()
                .all(|action| matches!(action, Action::Pass | Action::Bid(_) | Action::Play(_)))
        );
        assert_eq!(public.tricks()[0].leader, public.forehand());
        // Criterion 10: in talon order, one per trick, to the winner.
        let talon = game.full().talon();
        let given: Vec<(Card, u8)> = public
            .events()
            .iter()
            .filter_map(|event| match event.kind {
                EventKind::KlopTalon(card) => Some((card, event.trick)),
                _ => None,
            })
            .collect();
        let expected: Vec<(Card, u8)> = talon.iter().copied().zip(1..=6).collect();
        assert_eq!(given, expected, "seed {seed}");
        for (index, trick) in public.tricks().iter().enumerate() {
            let pile = public.tricks_won(trick.winner);
            if index < 6 {
                assert!(pile.contains(talon[index]), "seed {seed}");
                assert_eq!(public.klop_gift(index + 1), Some(talon[index]));
            } else {
                assert_eq!(public.klop_gift(index + 1), None);
            }
        }
        // All 54 cards end in the four piles.
        let all = Seat::ALL
            .iter()
            .fold(CardSet::EMPTY, |all, &seat| all | public.tricks_won(seat));
        assert_eq!(all, CardSet::FULL);
    }
    assert!(klop_deals >= 20, "{klop_deals} klop deals");
    assert!(checked > 1_000);
}

#[test]
fn c10_the_talon_card_does_not_count_for_the_trick() {
    // A talon card of a trick takes no part in it: the winner is the one of
    // the four cards. Shown on whole deals: the winner is always the trick
    // rule's winner of the four cards.
    for seed in 0..400u64 {
        let game = seeded_game_c(seed, [0; 4]);
        for trick in game.public().tricks() {
            let position = trick::winner(&trick.cards);
            assert_eq!(trick.winner, trick.leader.plus(position));
        }
    }
}

// --- Criteria 11 to 15: the klop score -----------------------------------

/// A klop deal of a seed, with its points and tricks per seat.
fn klop(seed: u64) -> (Game, [u8; 4], [usize; 4]) {
    let game = seeded_game_c(seed, [0; 4]);
    assert_eq!(
        game.public().contract(),
        Some(Contract::Klop),
        "seed {seed}"
    );
    let points = Seat::ALL.map(|seat| points::count(game.public().tricks_won(seat)));
    let won = tricks_won(&game);
    (game, points, won)
}

#[test]
fn c11_to_c15_four_whole_klop_deals() {
    // Seed 1: seat 0 is full with 42 points; only it scores (criteria 11
    // and 12).
    let (game, points, won) = klop(1);
    assert_eq!(points, [42, 17, 9, 3]);
    assert_eq!(won, [5, 4, 1, 2]);
    assert_eq!(game.score().unwrap().entries(), [-70, 0, 0, 0]);

    // Seed 9: seat 2 won no trick: +70; nobody else scores.
    let (game, points, won) = klop(9);
    assert_eq!(points, [30, 15, 0, 25]);
    assert_eq!(won, [6, 2, 0, 4]);
    assert_eq!(game.score().unwrap().entries(), [0, 0, 70, 0]);

    // Seed 11: one empty (seat 0) and one full (seat 3) in the same deal:
    // both score (reading 2).
    let (game, points, won) = klop(11);
    assert_eq!(points, [0, 7, 19, 44]);
    assert_eq!(won, [0, 2, 4, 6]);
    assert_eq!(game.score().unwrap().entries(), [70, 0, 0, -70]);

    // Seed 8: nobody full or empty: minus the points rounded to 5
    // (criterion 13): 27 is -25, 17 is -15, 9 is -10.
    let (game, points, won) = klop(8);
    assert_eq!(points, [27, 17, 17, 9]);
    assert_eq!(won, [4, 4, 3, 1]);
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [-25, -15, -15, -10]);

    // Criterion 14: the klop part only.
    for seat in Seat::ALL {
        let parts = score.parts(seat);
        assert_eq!(parts.klop, score.entry(seat));
        assert_eq!(
            [
                parts.game,
                parts.difference,
                parts.trula,
                parts.kralji,
                parts.kralj_ultimo,
                parts.pagat_ultimo,
                parts.valat,
                parts.mondfang,
                parts.radelc
            ],
            [0; 9]
        );
    }
}

#[test]
fn c11_thirty_five_points_is_full() {
    // S28 b: 35 or more. On random klop deals every seat with 35 points
    // writes -70.
    let mut found = 0;
    for seed in 0..3_000u64 {
        let game = seeded_game_c(seed, [0; 4]);
        if game.public().contract() != Some(Contract::Klop) {
            continue;
        }
        let score = game.score().unwrap();
        for seat in Seat::ALL {
            if points::count(game.public().tricks_won(seat)) == 35 {
                assert_eq!(score.entry(seat), -70, "seed {seed}");
                found += 1;
            }
        }
    }
    assert!(found > 0, "no seat with exactly 35 points");
}

// --- Criteria 16 to 25: berač, solo brez, valat ---------------------------

/// A deal of a seed in a high contract: the declarer, the talon never shown,
/// no king call or talon pick, the declarer leads, only "done" and kontra
/// in the round.
fn high(seed: u64, contract: Contract) -> Game {
    let game = seeded_game_c(seed, [0; 4]);
    let public = game.public();
    assert_eq!(public.contract(), Some(contract), "seed {seed}");
    let declarer = public.declarer().unwrap();
    assert_eq!(public.talon(), None);
    assert_eq!(public.partner(), tarok_engine::PublicPartner::Alone);
    assert!(!public.events().iter().any(|event| matches!(
        event.kind,
        EventKind::TalonShown(_) | EventKind::King(_) | EventKind::TalonTaken(_)
    )));
    assert!(actions(&game).iter().all(|action| matches!(
        action,
        Action::Pass
            | Action::Bid(_)
            | Action::Kontra(Target::Game)
            | Action::Done
            | Action::Play(_)
    )));
    assert_eq!(public.tricks()[0].leader, declarer);
    game
}

/// The entries and the game part of the declarer; every other part zero.
fn flat(game: &Game, expected: [i32; 4]) {
    let score = game.score().unwrap();
    assert_eq!(score.entries(), expected);
    for seat in Seat::ALL {
        let parts = score.parts(seat);
        assert_eq!(parts.difference, 0);
        assert_eq!(parts.trula + parts.kralji + parts.kralj_ultimo, 0);
        assert_eq!(parts.pagat_ultimo + parts.valat + parts.klop, 0);
    }
}

#[test]
fn c16_to_c19_berac() {
    // Seed 417: seat 3 takes no trick, all twelve are played: +70.
    let game = high(417, Contract::Berac);
    assert_eq!(game.public().declarer(), Some(D));
    assert_eq!(game.public().tricks().len(), 12);
    assert_eq!(tricks_won(&game)[3], 0);
    flat(&game, [0, 0, 0, 70]);
    // Seed 665: seat 2 takes trick 6 and the deal ends there (D163): -70.
    let game = high(665, Contract::Berac);
    assert_eq!(game.public().declarer(), Some(C));
    assert_eq!(game.public().tricks().len(), 6);
    assert_eq!(game.public().tricks()[5].winner, C);
    assert!(
        game.public().tricks()[..5]
            .iter()
            .all(|trick| trick.winner != C)
    );
    assert_eq!(game.phase(), Phase::Over);
    flat(&game, [0, 0, -70, 0]);
    // No mondfang in berač, whatever falls.
    for seed in 0..3_000u64 {
        let game = seeded_game_c(seed, [0; 4]);
        if game.public().contract() == Some(Contract::Berac) {
            let score = game.score().unwrap();
            assert!(
                Seat::ALL
                    .iter()
                    .all(|&seat| score.parts(seat).mondfang == 0)
            );
        }
    }
}

#[test]
fn c07_c17_c20_c23_the_trick_rules_of_each_contract() {
    // On random deals: in klop and berač every legal set is that of the
    // duty to beat and the pagat rule; in solo brez and valat it is that of
    // spec 002 (criteria 7, 17, 20 and 23).
    let mut checked = [0u32; 4];
    for seed in 0..3_000u64 {
        seeded_game_c_with(seed, [0; 4], |game| {
            if game.phase() != Phase::Play {
                return;
            }
            let contract = game.public().contract().unwrap();
            let seat = game.to_act().unwrap();
            let hand = game.private(seat).hand();
            let table = game.public().current_trick();
            let (expected, index) = match contract {
                Contract::Klop => (trick::legal_cards_negative(hand, table), 0),
                Contract::Berac => (trick::legal_cards_negative(hand, table), 1),
                Contract::SoloBrez => (trick::legal_cards(hand, table.first().copied()), 2),
                Contract::Valat => (trick::legal_cards(hand, table.first().copied()), 3),
                _ => return,
            };
            assert_eq!(
                game.legal_actions(),
                tarok_engine::ActionSet::plays(expected)
            );
            checked[index] += 1;
        });
    }
    assert!(checked.iter().all(|&count| count > 300), "{checked:?}");
}

#[test]
fn c20_to_c22_solo_brez() {
    // Seed 3083: seat 2 wins with 35 points plus a card or more (106
    // thirds, D197): +80. The talon is not in the declarer's tricks.
    let game = high(3083, Contract::SoloBrez);
    assert_eq!(game.public().declarer(), Some(C));
    assert!(points::thirds(game.public().tricks_won(C)) >= score::THIRDS_TO_WIN);
    flat(&game, [0, 0, 80, 0]);
    // Seed 203: seat 3 loses with fewer than 106 thirds: -80.
    let game = high(203, Contract::SoloBrez);
    assert!(points::thirds(game.public().tricks_won(D)) < score::THIRDS_TO_WIN);
    flat(&game, [0, 0, 0, -80]);
    // Seed 368: the mond of seat 1 falls to the škis in play: -20 for it,
    // next to the declarer's -1,280 (mort, 16 x 80).
    let game = high(368, Contract::SoloBrez);
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [0, -20, 0, -1_280]);
    assert_eq!(score.parts(B).mondfang, -20);
    assert_eq!(game.public().kontra_level(Target::Game), 4);
    // Seed 23: the mond lies in the talon: no penalty (criterion 22).
    let game = high(23, Contract::SoloBrez);
    assert!(game.full().talon().contains(&Card::MOND));
    let score = game.score().unwrap();
    assert!(
        Seat::ALL
            .iter()
            .all(|&seat| score.parts(seat).mondfang == 0)
    );
    assert_eq!(score.entries(), [0, 0, 0, -160]);
}

#[test]
fn c20_the_solo_brez_talon_counts_for_the_opponents() {
    // The declarer's points are its tricks; the talon is with the others.
    for seed in 0..3_000u64 {
        let game = seeded_game_c(seed, [0; 4]);
        if game.public().contract() != Some(Contract::SoloBrez) {
            continue;
        }
        let declarer = game.public().declarer().unwrap();
        let own = game.public().tricks_won(declarer);
        let score = game.score().unwrap();
        assert_eq!(score.declarer_points(), points::count(own), "seed {seed}");
        let talon: CardSet = game.full().talon().into_iter().collect();
        assert!(own.is_disjoint(talon));
        assert_eq!(game.full().opponents_pile(), own.complement());
    }
}

/// A: škis and the taroks XXI to XI. Forehand after three passes names
/// valat (or another contract) and leads.
fn valat_deal() -> Deal {
    deal_with([&top_taroks(11), &[], &[], &[]], &[])
}

#[test]
fn c23_to_c25_valat_as_a_contract() {
    // A wins all twelve tricks with the twelve highest taroks: +500.
    let mut game = game(&valat_deal());
    for seat in [B, C, D] {
        act(&mut game, seat, Action::Pass);
    }
    act(&mut game, A, Action::Bid(Contract::Valat));
    assert_eq!(game.phase(), Phase::ContractChoice);
    act(&mut game, A, Action::Bid(Contract::Valat));
    assert_eq!(game.phase(), Phase::Announcements);
    common::flow::finish(&mut game);
    assert_eq!(game.public().tricks().len(), 12);
    assert_eq!(game.public().tricks()[0].leader, A);
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [500, 0, 0, 0]);
    assert_eq!(score.parts(A).game, 500);
    assert_eq!(score.parts(A).valat, 0, "reading 4: the game part");
    // Seed 43: seat 0 loses the first trick; the deal ends there: -500.
    let game = high(43, Contract::Valat);
    assert_eq!(game.public().tricks().len(), 1);
    flat(&game, [-500, 0, 0, 0]);
}

// --- Criterion 25a: kontra in the high contracts ---------------------------

#[test]
fn c25a_kontra_on_the_game_only() {
    let mut game = game(&valat_deal());
    for seat in [B, C, D] {
        act(&mut game, seat, Action::Pass);
    }
    act(&mut game, A, Action::Bid(Contract::Valat));
    act(&mut game, A, Action::Bid(Contract::Valat));
    // The declarer first: nothing to raise yet, no announcement.
    assert_eq!(
        game.legal_actions().iter().collect::<Vec<_>>(),
        [Action::Done]
    );
    act(&mut game, A, Action::Done);
    // An opponent may say kontra on the game, and nothing else.
    assert_eq!(
        game.legal_actions().iter().collect::<Vec<_>>(),
        [Action::Kontra(Target::Game), Action::Done]
    );
    act(&mut game, B, Action::Kontra(Target::Game));
    act(&mut game, B, Action::Done);
    // The other opponents may not say re.
    assert_eq!(
        game.legal_actions().iter().collect::<Vec<_>>(),
        [Action::Done]
    );
    act(&mut game, C, Action::Done);
    act(&mut game, D, Action::Done);
    // The declarer says re.
    assert_eq!(
        game.legal_actions().iter().collect::<Vec<_>>(),
        [Action::Kontra(Target::Game), Action::Done]
    );
    act(&mut game, A, Action::Kontra(Target::Game));
    act(&mut game, A, Action::Done);
    for seat in [B, C, D] {
        act(&mut game, seat, Action::Done);
    }
    assert_eq!(game.phase(), Phase::Play);
    common::flow::finish(&mut game);
    // Won under re: 4 x 500.
    assert_eq!(game.score().unwrap().entries(), [2_000, 0, 0, 0]);
}

#[test]
fn c25a_the_spec_examples_and_the_multipliers() {
    // Berač won under kontra +140 (seed 290); lost under re -280 (seed 14).
    flat(&high(290, Contract::Berac), [0, 0, 140, 0]);
    assert_eq!(
        high(290, Contract::Berac)
            .public()
            .kontra_level(Target::Game),
        1
    );
    flat(&high(14, Contract::Berac), [-280, 0, 0, 0]);
    assert_eq!(
        high(14, Contract::Berac)
            .public()
            .kontra_level(Target::Game),
        2
    );
    // On random high deals: the game part is the flat value times 2^level.
    for seed in 0..3_000u64 {
        let game = seeded_game_c(seed, [0; 4]);
        let Some(contract) = game.public().contract().filter(|c| c.is_high()) else {
            continue;
        };
        let declarer = game.public().declarer().unwrap();
        let score = game.score().unwrap();
        let value = contract.flat_value().unwrap();
        let times = 1 << game.public().kontra_level(Target::Game);
        let sign = if score.declarer_won() { 1 } else { -1 };
        assert_eq!(
            score.parts(declarer).game,
            sign * value * times,
            "seed {seed}"
        );
        // No announcement in a high contract.
        assert!(
            !actions(&game)
                .iter()
                .any(|a| matches!(a, Action::Announce(_)))
        );
    }
}

// --- Criteria 26 to 33: radelci --------------------------------------------

/// The same deal again with other radelci at the start: the actions of
/// `game` replayed on `Game::with_radelci`.
fn with_radelci(game: &Game, seed: u64, radelci: [u8; 4]) -> Game {
    let mut again = Game::with_radelci(&Deal::from_seed(seed), game.public().dealer(), radelci);
    for action in game.full().actions() {
        again.apply(action).unwrap();
    }
    again
}

#[test]
fn c26_every_seat_gets_a_radelc_after_klop_high_contracts_and_any_valat() {
    let mut seen = [0u32; 3];
    for seed in 0..3_000u64 {
        let game = seeded_game_c(seed, [0; 4]);
        let contract = game.public().contract().unwrap();
        let score = game.score().unwrap();
        let valat = Seat::ALL.iter().any(|&seat| score.parts(seat).valat != 0);
        let gives = contract == Contract::Klop || contract.is_high() || valat;
        let expected = if gives { [1; 4] } else { [0; 4] };
        assert_eq!(score.radelci_after(), expected, "seed {seed}, {contract}");
        if contract == Contract::Klop {
            seen[0] += 1;
        } else if contract.is_high() {
            seen[1] += 1;
        } else if valat {
            seen[2] += 1;
        }
    }
    assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
}

#[test]
fn c27_to_c29_a_declarer_with_a_radelc_doubles_the_hand() {
    let mut cases = [0u32; 2];
    for seed in 0..1_500u64 {
        let plain = seeded_game_c(seed, [0; 4]);
        let Some(declarer) = plain.public().declarer() else {
            continue;
        };
        let partner = plain.full().partner();
        let before = plain.score().unwrap();
        // Two radelci double once (reading 5). The partner's own radelci
        // and those of the others play no part (criterion 27).
        let mut radelci = [3; 4];
        radelci[declarer.index()] = 2;
        let doubled = with_radelci(&plain, seed, radelci).score().unwrap();
        for seat in Seat::ALL {
            let (a, b) = (before.parts(seat), doubled.parts(seat));
            let side = seat == declarer || Some(seat) == partner;
            let times = if side { 2 } else { 1 };
            assert_eq!(b.game, times * a.game, "seed {seed}");
            assert_eq!(b.difference, times * a.difference);
            assert_eq!(b.trula, times * a.trula);
            assert_eq!(b.kralji, times * a.kralji);
            assert_eq!(b.kralj_ultimo, times * a.kralj_ultimo);
            assert_eq!(b.pagat_ultimo, times * a.pagat_ultimo);
            assert_eq!(b.valat, times * a.valat);
            // Criterion 28: the mondfang is not doubled.
            assert_eq!(b.mondfang, a.mondfang);
            // Criterion 29: a win cancels one radelc of the declarer and
            // adds +70 in training; a loss cancels none.
            let cancelled = seat == declarer && before.declarer_won();
            assert_eq!(b.radelc, if cancelled { 70 } else { 0 });
        }
        let gives = u8::from(before.radelci_after() == [1; 4]);
        let mut after = radelci.map(|count| count + gives);
        if before.declarer_won() {
            after[declarer.index()] -= 1;
        }
        assert_eq!(doubled.radelci_after(), after, "seed {seed}");
        cases[usize::from(before.declarer_won())] += 1;
        // A radelc of another seat only: nothing doubles.
        let mut others = [1; 4];
        others[declarer.index()] = 0;
        let undoubled = with_radelci(&plain, seed, others).score().unwrap();
        assert_eq!(undoubled.entries(), before.entries());
    }
    assert!(cases.iter().all(|&count| count > 100), "{cases:?}");
}

#[test]
fn c30_klop_with_a_radelc() {
    // Seed 9: seat 2 takes no trick. With a radelc: +140, the radelc goes,
    // +70 in training (D161).
    let plain = seeded_game_c(9, [0; 4]);
    let game = with_radelci(&plain, 9, [1, 1, 1, 1]);
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [0, 0, 140, 0]);
    assert_eq!(score.parts(C).klop, 140);
    assert_eq!(score.parts(C).radelc, 70);
    assert_eq!(score.training_entries(), [0, 0, 210, 0]);
    assert_eq!(score.radelci_after(), [2, 2, 1, 2]);
    // Seed 1: the full seat 0 with a radelc writes -70, not doubled, and
    // keeps it.
    let plain = seeded_game_c(1, [0; 4]);
    let score = with_radelci(&plain, 1, [1, 0, 0, 0]).score().unwrap();
    assert_eq!(score.entries(), [-70, 0, 0, 0]);
    assert_eq!(score.radelci_after(), [2, 1, 1, 1]);
    // Seed 8: minus points are not doubled either.
    let plain = seeded_game_c(8, [0; 4]);
    let score = with_radelci(&plain, 8, [2, 2, 2, 2]).score().unwrap();
    assert_eq!(score.entries(), [-25, -15, -15, -10]);
    assert_eq!(score.radelci_after(), [3, 3, 3, 3]);
}

#[test]
fn c31_radelci_are_public_in_g3() {
    let game = Game::with_radelci(&Deal::from_seed(5), D, [0, 1, 3, 5]);
    for observer in Seat::ALL {
        let observation = observe(&game, observer);
        let g3 = features(&observation, "G3");
        // Relative order: the observer, the next seat, across, previous.
        let expected: Vec<f32> = (0..4)
            .map(|steps| {
                let count = [0u8, 1, 3, 5][observer.plus(steps).index()].min(3);
                f32::from(count) / 3.0
            })
            .collect();
        assert_eq!(g3, &expected[..]);
    }
}

#[cfg(feature = "vecenv")]
#[test]
fn c32_the_environment_carries_radelci_through_a_run() {
    const TABLES: usize = 8;
    let mut env = VecEnv::new(TABLES, 32, 2).unwrap();
    // The counts kept by hand, from each finished deal's contract and
    // score, played again outside the environment.
    let mut by_hand = [[0u8; 4]; TABLES];
    let mut deals = vec![Vec::<Action>::new(); TABLES];
    let mut runs_ended = 0;
    let mut nonzero = 0;
    let mut state = 0x5EED_u64;
    for _ in 0..12_000 {
        let observations = env.observe().clone();
        let positions: Vec<_> = (0..TABLES).map(|t| env.position(t).unwrap()).collect();
        let games: Vec<Game> = (0..TABLES).map(|t| env.game(t).unwrap().clone()).collect();
        let actions: Vec<i64> = (0..TABLES)
            .map(|table| {
                let mask = &observations.mask[table * 160..(table + 1) * 160];
                let legal: Vec<usize> = (0..160).filter(|&slot| mask[slot]).collect();
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                legal[(state % legal.len() as u64) as usize] as i64
            })
            .collect();
        let result = env.step(&actions).unwrap().clone();
        let carried = env.state().radelci;
        let contracts = env.finished_contracts();
        for table in 0..TABLES {
            let action = Action::from_slot(actions[table] as usize).unwrap();
            deals[table].push(action);
            if !result.done[table] {
                assert_eq!(contracts[table], -1);
                continue;
            }
            let mut played = games[table].clone();
            played.apply(action).unwrap();
            let score = played.score().unwrap();
            // Criterion 39: the contract of the finished deal.
            assert_eq!(
                contracts[table],
                played.public().contract().unwrap().index() as i64
            );
            assert_eq!(played.public().radelci(), by_hand[table]);
            // By hand: a won game cancels one of the declarer's radelci,
            // a won klop one of the empty seat's, then every seat gets one
            // after klop, a high contract or any valat.
            let contract = played.public().contract().unwrap();
            let mut next = by_hand[table];
            match played.public().declarer() {
                Some(declarer) if score.declarer_won() && next[declarer.index()] > 0 => {
                    next[declarer.index()] -= 1;
                }
                Some(_) => {}
                None => {
                    for seat in Seat::ALL {
                        if tricks_won(&played)[seat.index()] == 0 && next[seat.index()] > 0 {
                            next[seat.index()] -= 1;
                        }
                    }
                }
            }
            let valat = Seat::ALL.iter().any(|&seat| score.parts(seat).valat != 0);
            if contract == Contract::Klop || contract.is_high() || valat {
                next = next.map(|count| count + 1);
            }
            // A new run starts at zero (D117 C).
            let (_, deal_in_run, _) = positions[table];
            if deal_in_run as usize == DEALS_PER_RUN - 1 {
                next = [0; 4];
                runs_ended += 1;
            }
            by_hand[table] = next;
            assert_eq!(
                &carried[4 * table..4 * table + 4],
                &next[..],
                "table {table}"
            );
            if next != [0; 4] {
                nonzero += 1;
            }
            deals[table].clear();
        }
    }
    assert!(runs_ended >= 2, "{runs_ended} runs ended");
    assert!(nonzero > 50, "{nonzero}");
}

#[test]
fn c33_the_radelc_examples() {
    // A won tri with a difference of 25 and a radelc writes 2 x 35 = 70;
    // lost with -25 it writes -70 and keeps the radelc. The mondfang next
    // to a radelc stays -20. Found among the random deals of flow A, where
    // tri is common.
    let mut found = [false; 3];
    for seed in 0..20_000u64 {
        let plain = common::flow::seeded_game(seed);
        if plain.public().contract() != Some(Contract::Tri) {
            continue;
        }
        let declarer = plain.public().declarer().unwrap();
        let before = plain.score().unwrap();
        let parts = *before.parts(declarer);
        let only_game = parts.trula + parts.kralji + parts.kralj_ultimo + parts.pagat_ultimo == 0
            && parts.valat == 0;
        let mut radelci = [0; 4];
        radelci[declarer.index()] = 1;
        let score = with_radelci(&plain, seed, radelci).score().unwrap();
        if only_game && parts.game == 10 && parts.difference == 25 && parts.mondfang == 0 {
            assert_eq!(score.entry(declarer), 70);
            assert_eq!(score.radelci_after()[declarer.index()], 0);
            found[0] = true;
        }
        if only_game && parts.game == -10 && parts.difference == -25 && parts.mondfang == 0 {
            assert_eq!(score.entry(declarer), -70);
            assert_eq!(score.radelci_after()[declarer.index()], 1);
            found[1] = true;
        }
        if parts.mondfang == -20 {
            assert_eq!(score.parts(declarer).mondfang, -20);
            found[2] = true;
        }
        if found == [true; 3] {
            return;
        }
    }
    panic!("not every example came up: {found:?}");
}

// --- Criteria 34 to 39: observation, record, environment ------------------

#[test]
fn c34_klop_in_the_observation() {
    let mut checked = 0;
    for seed in 0..400u64 {
        seeded_game_c_with(seed, [0; 4], |game| {
            if game.public().contract() != Some(Contract::Klop) || game.phase() == Phase::Over {
                return;
            }
            let observer = game.to_act().unwrap();
            let observation = observe(game, observer);
            assert_eq!(features(&observation, "B3"), [0.0; 4]);
            assert_eq!(features(&observation, "B4"), [0.0, 0.0, 0.0, 1.0]);
            assert_eq!(features(&observation, "B6"), [0.0; 4]);
            assert_eq!(features(&observation, "B7")[3], 0.0);
            assert_eq!(
                features(&observation, "A8"),
                &card_bits(game.public().klop_talon())[..]
            );
            assert_eq!(features(&observation, "A4"), [0.0; 54]);
            // One KLOP_TALON token per given card (ids 213 to 266).
            let klop_tokens = observation
                .tokens
                .iter()
                .filter(|row| (213..267).contains(&row[0]))
                .count();
            assert_eq!(klop_tokens as u32, game.public().klop_talon().len());
            // A given card is seen: not unseen (F4), nobody holds it.
            let f4 = features(&observation, "F4");
            for card in game.public().klop_talon() {
                assert_eq!(f4[usize::from(card.index())], 0.0);
            }
            checked += 1;
        });
    }
    assert!(checked > 1_000, "{checked}");
}

#[test]
fn c35_c37_high_contracts_in_the_observation() {
    let mut checked = 0;
    for seed in 0..1_000u64 {
        seeded_game_c_with(seed, [0; 4], |game| {
            let Some(contract) = game.public().contract().filter(|c| c.is_high()) else {
                return;
            };
            if game.phase() == Phase::Over || game.phase() == Phase::ContractChoice {
                return;
            }
            let _ = contract;
            let observer = game.to_act().unwrap();
            let observation = observe(game, observer);
            let declarer = game.public().declarer().unwrap();
            let role = if observer == declarer { 0 } else { 2 };
            let mut b4 = [0.0; 4];
            b4[role] = 1.0;
            assert_eq!(features(&observation, "B4"), b4);
            assert_eq!(features(&observation, "B6"), [0.0; 4]);
            // Criterion 37: the talon is never in an actor's view.
            assert_eq!(features(&observation, "A4"), [0.0; 54]);
            assert_eq!(features(&observation, "A5"), [0.0; 54]);
            assert!(
                !observation
                    .tokens
                    .iter()
                    .any(|row| (32..92).contains(&row[0]))
            );
            // The talon cards are unseen (F4) and nobody is known to hold
            // one (F3).
            let f4 = features(&observation, "F4");
            let f3 = features(&observation, "F3");
            for card in game.full().talon() {
                let index = usize::from(card.index());
                assert_eq!(f4[index], 1.0);
                for other in 0..3 {
                    assert_eq!(f3[54 * other + index], 0.0);
                }
            }
            // The critic sees all six as "talon not public".
            let talon_block = &observation.critic[encode::STATE_FEATURES + 162..][..54];
            assert_eq!(talon_block, &card_bits(game.full().talon())[..]);
            // The partner target is "none".
            assert_eq!(encode::targets(game, observer).0, 0);
            checked += 1;
        });
    }
    assert!(checked > 1_000, "{checked}");
    let _ = block("A4");
}

#[test]
fn c36_no_deal_has_more_than_128_tokens() {
    let mut longest = 0;
    for seed in 0..10_000u64 {
        let game = seeded_game_c(seed, [seed as u8 % 3, 0, 1, 2]);
        longest = longest.max(game.public().events().len());
    }
    assert!(longest <= 128, "{longest}");
    // A klop: four calls, the contract, 48 cards and six talon cards.
    let mut game = game(&Deal::from_seed(3));
    for seat in [B, C, D] {
        act(&mut game, seat, Action::Pass);
    }
    act(&mut game, A, Action::Bid(Contract::Klop));
    common::flow::finish(&mut game);
    assert_eq!(game.public().events().len(), 1 + 4 + 1 + 48 + 6);
}

#[test]
fn c38_a_record_holds_the_radelci_and_replays() {
    for seed in 0..300u64 {
        let radelci = [(seed % 3) as u8, 1, 0, (seed % 2) as u8];
        let game = seeded_game_c(seed, radelci);
        let record = Record::of_game(seed, &game).unwrap();
        assert_eq!(record.radelci, radelci);
        assert_eq!(record.engine_version, "0.5.1");
        let parsed = Record::from_json(&record.to_json()).unwrap();
        let replayed = parsed.replay().unwrap();
        assert_eq!(replayed.score(), game.score());
        let expected = rewards(&game.score().unwrap());
        assert_eq!(record.parts, expected.entry_parts);
    }
    // A record written before 0.4.0 has no `radelci`: read as zeros.
    let game = seeded_game_c(7, [0; 4]);
    let text = Record::of_game(7, &game).unwrap().to_json();
    let old = text.replace("\"radelci\":[0,0,0,0],", "");
    assert_ne!(old, text);
    assert_eq!(Record::from_json(&old).unwrap().radelci, [0; 4]);
}

// --- Criteria 40 and 42: whole deals ----------------------------------------

#[test]
fn c40_c42_every_deal_ends_and_the_rewards_are_zero_sum() {
    let mut counts = [0u32; 12];
    for seed in 0..10_000u64 {
        let radelci = [(seed % 4) as u8, (seed / 4 % 3) as u8, 0, 1];
        let game = seeded_game_c_with(seed, radelci, |game| {
            assert!(!game.legal_actions().is_empty());
        });
        assert_eq!(game.phase(), Phase::Over);
        let contract = game.public().contract().unwrap();
        counts[contract.index()] += 1;
        let score = game.score().unwrap();
        let reward = rewards(&score);
        // The room of docs/encoding.md section 4: the largest reward or part.
        let largest = reward
            .reward
            .iter()
            .chain(reward.parts.iter().flatten())
            .fold(1f32, |m, r| m.max(r.abs()));
        let total: f32 = reward.reward.iter().sum();
        assert!(total.abs() < 1e-6 * largest, "seed {seed}: {total}");
        for seat in 0..4 {
            let sum: f32 = reward.parts[seat].iter().sum();
            assert!(
                (sum - reward.reward[seat]).abs() < 1e-6 * largest,
                "seed {seed}: {sum} against {} ({:?})",
                reward.reward[seat],
                reward.parts[seat]
            );
            // Spec 032: the training parts hold the failed-claim penalty,
            // the written parts do not.
            let parts: i32 = reward.training_parts[seat].iter().sum();
            assert_eq!(parts, reward.training_entries[seat]);
            let written: i32 = reward.entry_parts[seat].iter().sum();
            assert_eq!(written - reward.entry_parts[seat][9], reward.entries[seat]);
        }
    }
    println!("deals per contract (ladder order): {counts:?}");
    for contract in Contract::PLAYED {
        assert!(counts[contract.index()] > 0, "{contract} never played");
    }
    assert_eq!(counts[Contract::OdprtiBerac.index()], 0);
    assert_eq!(counts[Contract::BarvniValat.index()], 0);
    let _ = (pip(Suit::Srce, 1), seat(0));
}
