//! Spec 032, part 2 (criteria 9 and 10): the failed-claim penalty.
//!
//! In training only, the seat that announced a trula, kralji, kralj
//! ultimo or pagat ultimo and failed pays once more: the value one seat
//! of the declarer's side writes for that bonus, kontra and radelc
//! included (D206, D210). The paper entries, every paper part and the
//! records do not change (D203).
//!
//! Most cases take a built deal of `common::built` and play it again with
//! something said in the round (`common::flow::with_round`), as the tests
//! of spec 009 do. Kralj ultimo and the radelc take random deals of flow C
//! found by seed. The expected values are written from D210, not from the
//! engine.

mod common;

use common::built::*;
use common::flow::{A, B, C, D, deal_with, seeded_game_c, with_round};
use common::written::deal_1_partner;
use tarok_engine::Contract::SoloEna;
use tarok_engine::{Action, Bonus, Deal, Game, Score, Seat, Target, encode};

const BONUSES: [Bonus; 4] = [
    Bonus::Trula,
    Bonus::Kralji,
    Bonus::KraljUltimo,
    Bonus::PagatUltimo,
];

// The parts of an entry, in the order of `docs/encoding.md` section 8.
const TRULA: usize = 2;
const KRALJI: usize = 3;
const KRALJ_ULTIMO: usize = 4;
const PAGAT_ULTIMO: usize = 5;

fn ann(bonus: Bonus) -> Action {
    Action::Announce(bonus)
}

fn k(target: Target) -> Action {
    Action::Kontra(target)
}

/// The penalty of a seat by bonus: trula, kralji, kralj ultimo, pagat
/// ultimo.
fn penalty(score: &Score, seat: Seat) -> [i32; 4] {
    let f = score.parts(seat).failed_claims;
    [f.trula, f.kralji, f.kralj_ultimo, f.pagat_ultimo]
}

/// The paper part a seat writes for a bonus.
fn written(score: &Score, seat: Seat, bonus: Bonus) -> i32 {
    let p = score.parts(seat);
    match bonus {
        Bonus::Trula => p.trula,
        Bonus::Kralji => p.kralji,
        Bonus::KraljUltimo => p.kralj_ultimo,
        Bonus::PagatUltimo => p.pagat_ultimo,
        Bonus::Valat => p.valat,
    }
}

/// A built deal played with `turns` said.
fn said(turns: &[(Seat, &[Action])], build: impl FnOnce() -> (Game, Score)) -> (Game, Score) {
    let (game, score) = with_round(turns, build);
    assert_eq!(game.score(), Some(score));
    (game, score)
}

/// The paper is untouched: each entry is the sum of its nine paper parts,
/// and the training entry is the paper entry plus the radelc and the
/// penalty.
fn assert_paper_untouched(score: &Score) {
    for seat in Seat::ALL {
        let p = score.parts(seat);
        let paper = p.game
            + p.difference
            + p.trula
            + p.kralji
            + p.kralj_ultimo
            + p.pagat_ultimo
            + p.valat
            + p.mondfang
            + p.klop;
        assert_eq!(score.entry(seat), paper, "seat {}", seat.index());
        assert_eq!(
            score.training_entries()[seat.index()],
            paper + p.radelc + penalty(score, seat).iter().sum::<i32>(),
            "seat {}",
            seat.index()
        );
    }
}

/// Only `seat` pays, and only `amounts`; every other seat pays nothing.
fn assert_only(score: &Score, seat: Seat, amounts: [i32; 4]) {
    assert_paper_untouched(score);
    for other in Seat::ALL {
        let want = if other == seat { amounts } else { [0; 4] };
        assert_eq!(penalty(score, other), want, "seat {}", other.index());
    }
}

fn assert_none(score: &Score) {
    assert_paper_untouched(score);
    for seat in Seat::ALL {
        assert_eq!(penalty(score, seat), [0; 4], "seat {}", seat.index());
    }
}

#[test]
fn c09_an_opponent_announces_kralji_and_fails_and_pays_20() {
    // A plays and has the four kings; C announces kralji and fails.
    let (_, silent) = said(&[], kings_for_a);
    let (game, score) = said(&[(C, &[ann(Bonus::Kralji)])], kings_for_a);
    assert_eq!(game.public().announced(Bonus::Kralji), Some(C));
    // The paper as spec 009 has it: the declarer writes +20, C writes 0.
    assert_eq!(score.parts(A).kralji, 20);
    assert_eq!(score.entry(C), silent.entry(C));
    assert_only(&score, C, [0, -20, 0, 0]);
    assert_eq!(score.training_entries()[C.index()], score.entry(C) - 20);
}

#[test]
fn c09_under_kontra_the_announcer_pays_40() {
    // C announces kralji, A says kontra on it, and C fails.
    let turns: &[(Seat, &[Action])] = &[(C, &[ann(Bonus::Kralji)]), (A, &[k(Target::Kralji)])];
    let (game, score) = said(turns, kings_for_a);
    assert_eq!(game.public().kontra_level(Target::Kralji), 1);
    assert_eq!(score.parts(A).kralji, 40);
    assert_only(&score, C, [0, -40, 0, 0]);
}

#[test]
fn c09_an_opponent_who_makes_the_trula_pays_nothing() {
    let (_, score) = said(&[(B, &[ann(Bonus::Trula)])], trula_for_the_opponents);
    assert_eq!(score.parts(A).trula, -20, "made: the declarer writes -20");
    assert_none(&score);
    // Made by the declarer: nothing either.
    let (_, score) = said(&[(A, &[ann(Bonus::Trula)])], trula_for_a);
    assert_eq!(score.parts(A).trula, 20);
    assert_none(&score);
}

#[test]
fn c09_the_declarer_side_pays_for_its_own_failed_claims() {
    // A announces trula and pagat ultimo and fails both: D takes the pagat
    // in the last trick. A writes -20 and -50 on paper and pays both once
    // more in training.
    let turns: &[(Seat, &[Action])] = &[(A, &[ann(Bonus::Trula), ann(Bonus::PagatUltimo)])];
    let (_, score) = said(turns, pagat_ultimo_own_loses);
    assert_eq!(
        (score.parts(A).trula, score.parts(A).pagat_ultimo),
        (-20, -50)
    );
    assert_only(&score, A, [-20, 0, 0, -50]);
}

#[test]
fn c09_under_kontra_the_declarer_pays_100_for_a_failed_pagat_ultimo() {
    // A announces pagat ultimo, D says kontra, D takes the pagat in the last
    // trick. A writes -100 on paper and pays 100 once more in training.
    let turns: &[(Seat, &[Action])] = &[
        (A, &[ann(Bonus::PagatUltimo)]),
        (D, &[k(Target::PagatUltimo)]),
    ];
    let (_, score) = said(turns, pagat_ultimo_own_loses);
    assert_eq!(score.parts(A).pagat_ultimo, -100);
    assert_only(&score, A, [0, 0, 0, -100]);
}

#[test]
fn c09_an_opponent_who_fails_pagat_ultimo_pays_50() {
    // D announces pagat ultimo and must lead the pagat in the last trick,
    // which A takes. The declarer A writes +50 against D's claim; D pays 50.
    let turns: &[(Seat, &[Action])] = &[(D, &[ann(Bonus::PagatUltimo)])];
    let (_, score) = said(turns, pagat_ultimo_opponent_loses);
    assert_eq!(score.parts(A).pagat_ultimo, 50);
    assert_only(&score, D, [0, 0, 0, -50]);
}

#[test]
fn c09_only_the_announcer_pays_not_its_partner() {
    // Written deal 1: A plays with C; the kings are split. A announces
    // kralji and fails: A pays, C writes the same paper but pays nothing.
    let game = with_round(&[(A, &[ann(Bonus::Kralji)])], deal_1_partner).0;
    let score = game.score().unwrap();
    assert_eq!(game.full().partner(), Some(C));
    assert_eq!(score.parts(C).kralji, -20);
    assert_only(&score, A, [0, -20, 0, 0]);
    // B, an opponent, announces them there and fails: B pays, D does not.
    let game = with_round(&[(B, &[ann(Bonus::Kralji)])], deal_1_partner).0;
    let score = game.score().unwrap();
    assert_eq!(score.parts(A).kralji, 20);
    assert_only(&score, B, [0, -20, 0, 0]);
}

/// The first seed of flow C at `radelci` whose game passes `wanted`.
fn find(radelci: [u8; 4], wanted: impl Fn(&Game) -> bool) -> Game {
    (0..200_000u64)
        .map(|seed| seeded_game_c(seed, radelci))
        .find(|game| wanted(game))
        .expect("a seed with the wanted deal")
}

/// The game's actions replayed with other radelci at the start.
fn with_radelci(game: &Game, seed_deal: &Deal, radelci: [u8; 4]) -> Game {
    let mut again = Game::with_radelci(seed_deal, game.public().dealer(), radelci);
    for action in game.full().actions() {
        again.apply(action).unwrap();
    }
    again
}

/// True if `bonus` was announced, failed, and is written on paper.
fn failed(game: &Game, bonus: Bonus) -> bool {
    let (Some(announcer), Some(declarer), Some(score)) = (
        game.public().announced(bonus),
        game.public().declarer(),
        game.score(),
    ) else {
        return false;
    };
    // Pagat ultimo is its announcer's own entry (S41 b, spec 041).
    if bonus == Bonus::PagatUltimo {
        return written(&score, announcer, bonus) < 0;
    }
    let w = written(&score, declarer, bonus);
    if game.full().on_declarer_side(announcer) {
        w < 0
    } else {
        w > 0
    }
}

#[test]
fn c09_a_failed_kralj_ultimo_costs_its_announcer_its_value() {
    let game = find([0; 4], |g| failed(g, Bonus::KraljUltimo));
    let score = game.score().unwrap();
    let announcer = game.public().announced(Bonus::KraljUltimo).unwrap();
    let declarer = game.public().declarer().unwrap();
    let value = score.parts(declarer).kralj_ultimo;
    assert!(value < 0 && game.full().on_declarer_side(announcer));
    let mut want = penalty(&score, announcer);
    want[2] = value;
    assert_eq!(penalty(&score, announcer), want);
    assert_eq!(score.parts(announcer).failed_claims.kralj_ultimo, value);
    for seat in Seat::ALL.into_iter().filter(|&s| s != announcer) {
        assert_eq!(score.parts(seat).failed_claims.kralj_ultimo, 0);
    }
    assert_paper_untouched(&score);
}

#[test]
fn c09_under_the_declarers_radelc_an_opponent_pays_40() {
    // Every seat has a radelc, so the declarer's has one. An opponent
    // announces kralji, nobody says kontra, and the claim fails.
    let wanted = |g: &Game| {
        failed(g, Bonus::Kralji)
            && g.public().kontra_level(Target::Kralji) == 0
            && !g
                .full()
                .on_declarer_side(g.public().announced(Bonus::Kralji).unwrap())
    };
    let seed = (0..200_000u64)
        .find(|&seed| wanted(&seeded_game_c(seed, [1; 4])))
        .expect("a seed");
    let game = seeded_game_c(seed, [1; 4]);
    let score = game.score().unwrap();
    let announcer = game.public().announced(Bonus::Kralji).unwrap();
    let declarer = game.public().declarer().unwrap();
    assert_eq!(score.parts(declarer).kralji, 40, "doubled by the radelc");
    assert_eq!(score.parts(announcer).failed_claims.kralji, -40);
    // The same deal without radelci: 20.
    let plain = with_radelci(&game, &Deal::from_seed(seed), [0; 4]);
    let plain = plain.score().unwrap();
    assert_eq!(plain.parts(declarer).kralji, 20);
    assert_eq!(plain.parts(announcer).failed_claims.kralji, -20);
    assert_paper_untouched(&score);
    assert_paper_untouched(&plain);
}

#[test]
fn c09_a_silent_valat_cancels_the_claims_and_their_penalty() {
    // A takes all twelve tricks with twelve taroks; B announces trula and
    // C kralji. The silent valat writes 250 and nothing else (spec 009,
    // criterion 24): no bonus is written, so nobody pays.
    let twelve = || {
        let mut cards = top_taroks(12);
        cards.push(PAGAT);
        cards
    };
    let all_twelve_for_a = || {
        let deal = deal_with([&twelve(), &[], &[], &[]], &low_talon());
        let game = a_declares(&deal, SoloEna, None);
        finished(game, [&twelve(), &[], &[], &[]])
    };
    let turns: &[(Seat, &[Action])] = &[(B, &[ann(Bonus::Trula)]), (C, &[ann(Bonus::Kralji)])];
    let (_, score) = said(turns, all_twelve_for_a);
    assert_eq!(score.parts(A).valat, 250);
    assert_none(&score);
}

#[test]
fn c09_an_announced_valat_brings_no_penalty() {
    // A announces valat and trula and takes eleven tricks: -500 and
    // nothing else. The failed valat costs no penalty (D141 5 a), and the
    // trula is not written, so it costs none either.
    let turns: &[(Seat, &[Action])] = &[(A, &[ann(Bonus::Trula), ann(Bonus::Valat)])];
    let (_, score) = said(turns, trula_for_a);
    assert_eq!(score.parts(A).valat, -500);
    assert_none(&score);
}

/// Criterion 9 over many deals, from public facts only: for each of the
/// four bonuses the announcer of a failed claim pays the value the
/// declarer writes for it, and nobody else pays anything.
#[test]
fn c09_over_3000_deals_only_announcers_of_failed_claims_pay() {
    let mut paid = 0;
    for seed in 0..3_000u64 {
        for radelci in [[0; 4], [1, 0, 2, 0]] {
            let game = seeded_game_c(seed, radelci);
            let score = game.score().unwrap();
            assert_paper_untouched(&score);
            let mut want = [[0i32; 4]; 4];
            if let Some(declarer) = game.public().declarer() {
                for (b, &bonus) in BONUSES.iter().enumerate() {
                    if failed(&game, bonus) {
                        let announcer = game.public().announced(bonus).unwrap();
                        // Pagat ultimo is written by its announcer alone
                        // (S41 b, spec 041), the others by the side.
                        let writer = match bonus {
                            Bonus::PagatUltimo => announcer,
                            _ => declarer,
                        };
                        want[announcer.index()][b] = -written(&score, writer, bonus).abs();
                        paid += 1;
                    }
                }
            }
            for seat in Seat::ALL {
                assert_eq!(
                    penalty(&score, seat),
                    want[seat.index()],
                    "seed {seed}, seat {}",
                    seat.index()
                );
            }
        }
    }
    assert!(paid >= 20, "the deals hold failed claims: {paid}");
}

/// Criterion 10 and reading 4: the penalty goes into the reward part of
/// its bonus. The records' paper parts do not hold it; the reward parts
/// of a seat add up to its reward, and each part sums to zero.
#[test]
fn c10_the_reward_holds_the_penalty_in_the_part_of_its_bonus() {
    let (_, score) = said(&[(C, &[ann(Bonus::Kralji)])], kings_for_a);
    let r = encode::rewards(&score);
    assert_eq!(r.entries, score.entries());
    assert_eq!(r.training_entries, score.training_entries());
    assert_eq!(r.entry_parts[C.index()][KRALJI], 0, "the paper part");
    assert_eq!(r.training_parts[C.index()][KRALJI], -20);
    for seat in Seat::ALL {
        let row = r.training_parts[seat.index()];
        assert_eq!(row.iter().sum::<i32>(), r.training_entries[seat.index()]);
        let sum: f32 = r.parts[seat.index()].iter().sum();
        assert!(
            (sum - r.reward[seat.index()]).abs() < 1e-5,
            "seat {}",
            seat.index()
        );
    }
    for part in [TRULA, KRALJI, KRALJ_ULTIMO, PAGAT_ULTIMO] {
        let total: f32 = (0..4).map(|s| r.parts[s][part]).sum();
        assert!(total.abs() < 1e-5, "part {part}");
    }
    // C's kralji part of the reward: (own - mean of the others) / 50 over
    // the training parts, so 20 lower for C than the paper alone gives.
    let column: Vec<i32> = (0..4).map(|s| r.training_parts[s][KRALJI]).collect();
    let paper: Vec<i32> = (0..4).map(|s| r.entry_parts[s][KRALJI]).collect();
    let relative = |own: i32, all: &[i32]| {
        (f64::from(own) - f64::from(all.iter().sum::<i32>() - own) / 3.0) / 50.0
    };
    let c = C.index();
    assert!((f64::from(r.parts[c][KRALJI]) - relative(column[c], &column)).abs() < 1e-6);
    assert!(relative(column[c], &column) < relative(paper[c], &paper));
    // The opponent D, who said nothing, is not the one who pays.
    assert_eq!(
        r.training_parts[D.index()][KRALJI],
        r.entry_parts[D.index()][KRALJI]
    );
}
