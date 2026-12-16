//! Spec 036, criterion 3, the scoring toggles: readings 3 and 5 to 11.
//!
//! Each case is one deal played twice with the same actions: under the
//! Default and under one other value. A scoring toggle changes no legal
//! action, so the same actions replay. The test states, from the reading,
//! how each seat's parts must differ from the Default's, and checks every
//! part of every seat. Where a value leaves a deal unchanged, a second
//! case shows that. The deals are the first seeds of flow C that show the
//! case.

mod common;

use common::flow::seeded_game_c;
use tarok_engine::points;
use tarok_engine::rules::{
    KlopFull, KraljUltimo, MondInTrula, MondfangValue, PartnerShare, RadelcCancel, RadelcTriggers,
    Rounding, SoloBrez,
};
use tarok_engine::score::rounded_difference;
use tarok_engine::{Card, Contract, Deal, Game, Rules, Score, ScoreParts, Seat};

const SEEDS: u64 = 200_000;

/// The same deal and actions under `rules`.
fn under(game: &Game, seed: u64, radelci: [u8; 4], rules: Rules) -> Score {
    let dealer = Seat::ALL[(seed % 4) as usize];
    let mut again = Game::with_rules(&Deal::from_seed(seed), dealer, radelci, rules);
    for action in game.full().actions() {
        again
            .apply(action)
            .expect("a scoring toggle changes no legal action");
    }
    again.score().expect("the deal is over")
}

/// How many deals each case is checked on.
const CASES: usize = 25;

/// The first `CASES` seeds whose Default game passes `wanted` (at least
/// one; fewer only when the case is that rare below `SEEDS`).
fn matching(
    radelci: [u8; 4],
    wanted: impl Fn(u64, &Game, &Score) -> bool,
) -> Vec<(u64, Game, Score)> {
    let mut found = Vec::new();
    for seed in 0..SEEDS {
        let game = seeded_game_c(seed, radelci);
        let score = game.score().expect("the deal is over");
        if wanted(seed, &game, &score) {
            found.push((seed, game, score));
            if found.len() == CASES {
                break;
            }
        }
    }
    assert!(!found.is_empty(), "no seed below {SEEDS} shows the case");
    found
}

/// Checks every seat's parts and the radelci after the deal.
fn check(
    label: &str,
    seed: u64,
    actual: &Score,
    default: &Score,
    expected: impl Fn(Seat, ScoreParts) -> ScoreParts,
    radelci_after: [u8; 4],
) {
    for seat in Seat::ALL {
        assert_eq!(
            *actual.parts(seat),
            expected(seat, *default.parts(seat)),
            "{label}, seed {seed}, seat {seat:?}"
        );
    }
    assert_eq!(
        actual.radelci_after(),
        radelci_after,
        "{label}, seed {seed}"
    );
}

fn contract(game: &Game) -> Contract {
    game.public().contract().expect("a contract")
}

fn declarer(game: &Game) -> Seat {
    game.public().declarer().expect("a declarer")
}

/// The declarer's side: the declarer and the partner, if any.
fn on_side(game: &Game, seat: Seat) -> bool {
    Some(seat) == game.public().declarer() || Some(seat) == game.full().partner()
}

/// The seat that played `card`, if it was played.
fn player_of(game: &Game, card: Card) -> Option<Seat> {
    game.public().tricks().iter().find_map(|trick| {
        let at = trick.cards.iter().position(|&c| c == card)?;
        Some(trick.leader.plus(at))
    })
}

const ZERO: [u8; 4] = [0; 4];

// ---------------------------------------------------------------------
// S15 b, reading 3
// ---------------------------------------------------------------------

const S15_B: Rules = Rules {
    kralj_ultimo: KraljUltimo::DeclarerHigher,
    ..Rules::DEFAULT
};

#[test]
fn s15_b_pays_25_and_50_when_the_declarer_held_the_king() {
    for announced in [false, true] {
        for (seed, game, d) in matching(ZERO, |_, game, score| {
            king_by_declarer(game, score, announced)
        }) {
            let r = under(&game, seed, ZERO, S15_B);
            check(
                "S15 b, declarer",
                seed,
                &r,
                &d,
                |seat, p| {
                    let mut e = p;
                    if on_side(&game, seat) {
                        e.kralj_ultimo = p.kralj_ultimo * 5 / 2;
                    }
                    e.failed_claims.kralj_ultimo = p.failed_claims.kralj_ultimo * 5 / 2;
                    e
                },
                d.radelci_after(),
            );
            assert_ne!(r.entries(), d.entries());
        }
    }
}

fn king_by_declarer(game: &Game, score: &Score, announced: bool) -> bool {
    let Some(decl) = game.public().declarer() else {
        return false;
    };
    let Some(king) = game.public().called_king() else {
        return false;
    };
    score.parts(decl).kralj_ultimo != 0
        && player_of(game, king) == Some(decl)
        && game
            .public()
            .announced(tarok_engine::Bonus::KraljUltimo)
            .is_some()
            == announced
}

#[test]
fn s15_b_keeps_10_and_20_when_the_partner_held_the_king() {
    for (seed, game, d) in matching(ZERO, |_, game, score| {
        let (Some(decl), Some(king)) = (game.public().declarer(), game.public().called_king())
        else {
            return false;
        };
        score.parts(decl).kralj_ultimo != 0 && player_of(game, king) != Some(decl)
    }) {
        let r = under(&game, seed, ZERO, S15_B);
        check("S15 b, partner", seed, &r, &d, |_, p| p, d.radelci_after());
    }
}

// ---------------------------------------------------------------------
// S22 b, reading 5
// ---------------------------------------------------------------------

const S22_B: Rules = Rules {
    mond_in_trula: MondInTrula::NoMondfang,
    ..Rules::DEFAULT
};

/// The trick holding the škis, the mond and the pagat, if the pagat won it.
fn pagat_takes_the_trula(game: &Game) -> bool {
    game.public().tricks().iter().any(|trick| {
        let has = |card| trick.cards.contains(&card);
        has(Card::SKIS)
            && has(Card::MOND)
            && has(Card::PAGAT)
            && Some(trick.winner) == player_of(game, Card::PAGAT)
    })
}

#[test]
fn s22_b_drops_the_mondfang_when_the_pagat_takes_the_trula() {
    // Only deals where the Default charges the mond's player: klop, berač
    // and a valat charge no mondfang at all.
    for (seed, game, d) in matching(ZERO, |_, game, score| {
        pagat_takes_the_trula(game)
            && player_of(game, Card::MOND).is_some_and(|p| score.parts(p).mondfang != 0)
    }) {
        let payer = player_of(&game, Card::MOND).expect("the mond was played");
        assert_ne!(
            d.parts(payer).mondfang,
            0,
            "seed {seed}: the Default charges it"
        );
        let r = under(&game, seed, ZERO, S22_B);
        check(
            "S22 b",
            seed,
            &r,
            &d,
            |seat, p| {
                let mut e = p;
                if seat == payer {
                    e.mondfang = 0;
                }
                e
            },
            d.radelci_after(),
        );
    }
}

#[test]
fn s22_b_keeps_any_other_mondfang() {
    for (seed, game, d) in matching(ZERO, |_, game, score| {
        !pagat_takes_the_trula(game) && Seat::ALL.iter().any(|&s| score.parts(s).mondfang != 0)
    }) {
        let r = under(&game, seed, ZERO, S22_B);
        check("S22 b, other", seed, &r, &d, |_, p| p, d.radelci_after());
    }
}

// ---------------------------------------------------------------------
// S25 b, reading 6
// ---------------------------------------------------------------------

const S25_B: Rules = Rules {
    rounding: Rounding::Exact,
    ..Rules::DEFAULT
};

fn normal_with_difference(game: &Game, score: &Score, multiple_of_5: bool) -> bool {
    let c = contract(game);
    c.is_normal()
        && score.parts(declarer(game)).valat == 0
        && ((score.declarer_points() as i32 - 35) % 5 == 0) == multiple_of_5
}

#[test]
fn s25_b_writes_the_exact_difference() {
    for multiple_of_5 in [false, true] {
        for (seed, game, d) in matching(ZERO, |_, game, score| {
            normal_with_difference(game, score, multiple_of_5)
        }) {
            let value = contract(&game).game_value().expect("a normal contract");
            let exact = d.declarer_points() as i32 - 35;
            let r = under(&game, seed, ZERO, S25_B);
            check(
                "S25 b",
                seed,
                &r,
                &d,
                |seat, p| {
                    let mut e = p;
                    if on_side(&game, seat) {
                        e.difference = exact * p.game.abs() / value;
                    }
                    e
                },
                d.radelci_after(),
            );
            assert_eq!(r == d, multiple_of_5, "seed {seed}");
        }
    }
}

/// Each seat's card points in a klop, talon cards included.
fn klop_points(game: &Game) -> [u8; 4] {
    Seat::ALL.map(|seat| points::count(game.public().tricks_won(seat)))
}

/// The klop entries of the reading, written out: full, empty, else minus
/// the points rounded or exact. No radelci.
fn klop_entries(points: [u8; 4], tricks: [usize; 4], full_at: u8, exact: bool) -> [i32; 4] {
    let full = points.map(|p| p >= full_at);
    let empty = tricks.map(|t| t == 0);
    let someone = full.iter().chain(empty.iter()).any(|&x| x);
    std::array::from_fn(|s| {
        if full[s] {
            -70
        } else if empty[s] {
            70
        } else if someone {
            0
        } else if exact {
            -(points[s] as i32)
        } else {
            -((points[s] as i32 + 2).div_euclid(5) * 5)
        }
    })
}

fn tricks_won(game: &Game) -> [usize; 4] {
    Seat::ALL.map(|seat| {
        game.public()
            .tricks()
            .iter()
            .filter(|t| t.winner == seat)
            .count()
    })
}

#[test]
fn s25_b_writes_exact_klop_entries() {
    for (seed, game, d) in matching(ZERO, |_, game, score| {
        contract(game) == Contract::Klop
            && Seat::ALL.iter().all(|&s| {
                let k = score.parts(s).klop;
                k != 70 && k != -70
            })
            && klop_points(game).iter().any(|p| p % 5 != 0)
    }) {
        let points = klop_points(&game);
        let tricks = tricks_won(&game);
        assert_eq!(
            d.entries(),
            klop_entries(points, tricks, 35, false),
            "seed {seed}"
        );
        let r = under(&game, seed, ZERO, S25_B);
        assert_eq!(
            r.entries(),
            klop_entries(points, tricks, 35, true),
            "seed {seed}"
        );
        assert_ne!(r.entries(), d.entries());
        assert_eq!(r.radelci_after(), d.radelci_after());
    }
}

// ---------------------------------------------------------------------
// S26 b, reading 7 and open point E
// ---------------------------------------------------------------------

const S26_B: Rules = Rules {
    partner_share: PartnerShare::Half,
    ..Rules::DEFAULT
};

/// Half, a half rounded away from zero.
fn half(x: i32) -> i32 {
    if x >= 0 { (x + 1) / 2 } else { -((-x + 1) / 2) }
}

/// What the partner shares: the entry without the mondfang and, as each
/// player writes its own (S41 b, spec 041), without pagat ultimo.
fn shared(p: &ScoreParts) -> i32 {
    p.entry() - p.mondfang - p.pagat_ultimo
}

fn s26_case(radelci: [u8; 4], odd: bool) {
    for (seed, game, d) in matching(radelci, |_, game, score| {
        let Some(partner) = game.full().partner() else {
            return false;
        };
        let decl = declarer(game);
        let p = score.parts(decl);
        partner != decl
            && (radelci == ZERO || radelci[decl.index()] > 0)
            && (shared(p) % 2 != 0) == odd
    }) {
        let decl = declarer(&game);
        let partner = game.full().partner().expect("a partner");
        let r = under(&game, seed, radelci, S26_B);
        let side = shared(d.parts(decl));
        for seat in Seat::ALL {
            let (a, b) = (r.parts(seat), d.parts(seat));
            if seat == partner {
                assert_eq!(shared(a), half(side), "seed {seed}");
                assert_eq!(a.pagat_ultimo, b.pagat_ultimo);
                assert_eq!(a.mondfang, b.mondfang);
                assert_eq!(a.radelc, b.radelc);
                assert_eq!(a.failed_claims, b.failed_claims);
            } else {
                assert_eq!(a, b, "seed {seed}, seat {seat:?}");
            }
        }
        assert_eq!(r.radelci_after(), d.radelci_after());
    }
}

#[test]
fn s26_b_the_partner_writes_half() {
    s26_case(ZERO, true);
    s26_case(ZERO, false);
}

#[test]
fn s26_b_halves_after_the_radelc() {
    s26_case([1; 4], false);
}

#[test]
fn s26_b_changes_nothing_without_a_partner() {
    for (seed, game, d) in matching(ZERO, |_, game, _| {
        let c = contract(game);
        c.is_normal() && game.full().partner().is_none()
    }) {
        let r = under(&game, seed, ZERO, S26_B);
        check("S26 b, solo", seed, &r, &d, |_, p| p, d.radelci_after());
    }
}

// ---------------------------------------------------------------------
// S28 a, reading 8
// ---------------------------------------------------------------------

const S28_A: Rules = Rules {
    klop_full: KlopFull::MoreThan35,
    ..Rules::DEFAULT
};

#[test]
fn s28_a_is_full_from_36() {
    for exactly_35 in [true, false] {
        for (seed, game, d) in matching(ZERO, |_, game, _| {
            contract(game) == Contract::Klop && klop_points(game).contains(&35) == exactly_35
        }) {
            let points = klop_points(&game);
            let tricks = tricks_won(&game);
            assert_eq!(
                d.entries(),
                klop_entries(points, tricks, 35, false),
                "seed {seed}"
            );
            let r = under(&game, seed, ZERO, S28_A);
            assert_eq!(
                r.entries(),
                klop_entries(points, tricks, 36, false),
                "seed {seed}"
            );
            assert_eq!(r.entries() != d.entries(), exactly_35, "seed {seed}");
        }
    }
}

// ---------------------------------------------------------------------
// S29 b
// ---------------------------------------------------------------------

#[test]
fn s29_b_the_mondfang_is_21() {
    let rules = Rules {
        mondfang: MondfangValue::TwentyOne,
        ..Rules::DEFAULT
    };
    for with_mondfang in [true, false] {
        for (seed, game, d) in matching(ZERO, |_, _, score| {
            Seat::ALL.iter().any(|&s| score.parts(s).mondfang != 0) == with_mondfang
        }) {
            let r = under(&game, seed, ZERO, rules);
            check(
                "S29 b",
                seed,
                &r,
                &d,
                |_, p| ScoreParts {
                    mondfang: p.mondfang / 20 * 21,
                    ..p
                },
                d.radelci_after(),
            );
        }
    }
}

// ---------------------------------------------------------------------
// S31 b, reading 9
// ---------------------------------------------------------------------

const S31_B: Rules = Rules {
    solo_brez: SoloBrez::PlusDifference,
    ..Rules::DEFAULT
};

#[test]
fn s31_b_solo_brez_adds_the_difference() {
    for won in [true, false] {
        for (seed, game, d) in matching(ZERO, |_, game, score| {
            contract(game) == Contract::SoloBrez
                && score.declarer_won() == won
                && rounded_difference(score.declarer_points()) != 0
        }) {
            let decl = declarer(&game);
            let r = under(&game, seed, ZERO, S31_B);
            check(
                "S31 b",
                seed,
                &r,
                &d,
                |seat, p| {
                    let mut e = p;
                    if seat == decl {
                        e.difference = rounded_difference(d.declarer_points()) * p.game.abs() / 80;
                    }
                    e
                },
                d.radelci_after(),
            );
            if !won {
                assert!(
                    r.entry(decl) < d.entry(decl),
                    "seed {seed}: a loss costs more"
                );
            }
        }
    }
}

#[test]
fn s31_b_changes_no_other_contract() {
    for (seed, game, d) in matching(ZERO, |_, game, _| contract(game) == Contract::Berac) {
        let r = under(&game, seed, ZERO, S31_B);
        check("S31 b, berač", seed, &r, &d, |_, p| p, d.radelci_after());
    }
}

// ---------------------------------------------------------------------
// S32 b and c, reading 10
// ---------------------------------------------------------------------

fn gives_under_a(game: &Game, score: &Score) -> bool {
    let c = contract(game);
    c == Contract::Klop || c.is_high() || Seat::ALL.iter().any(|&s| score.parts(s).valat != 0)
}

#[test]
fn s32_who_gives_radelci() {
    let cases = [
        ("berač", Contract::Berac),
        ("klop", Contract::Klop),
        ("tri", Contract::Tri),
    ];
    for (label, wanted) in cases {
        for (seed, game, d) in matching(ZERO, |_, game, score| {
            contract(game) == wanted && (wanted != Contract::Tri || !gives_under_a(game, score))
        }) {
            let a_gives = gives_under_a(&game, &d);
            assert_eq!(d.radelci_after(), if a_gives { [1; 4] } else { ZERO });
            for (letter, gives) in [
                (RadelcTriggers::KlopOnly, wanted == Contract::Klop),
                (RadelcTriggers::Off, false),
            ] {
                let rules = Rules {
                    radelc_triggers: letter,
                    ..Rules::DEFAULT
                };
                let r = under(&game, seed, ZERO, rules);
                check(
                    label,
                    seed,
                    &r,
                    &d,
                    |_, p| p,
                    if gives { [1; 4] } else { ZERO },
                );
            }
        }
    }
}

// ---------------------------------------------------------------------
// S33 b, reading 11
// ---------------------------------------------------------------------

const S33_B: Rules = Rules {
    radelc_cancel: RadelcCancel::NextGame,
    ..Rules::DEFAULT
};

#[test]
fn s33_b_a_lost_game_uses_a_radelc() {
    let radelci = [1; 4];
    for (seed, game, d) in matching(radelci, |_, game, score| {
        contract(game) != Contract::Klop && !score.declarer_won()
    }) {
        let decl = declarer(&game);
        let r = under(&game, seed, radelci, S33_B);
        let mut after = d.radelci_after();
        after[decl.index()] -= 1;
        check(
            "S33 b, lost",
            seed,
            &r,
            &d,
            |seat, p| {
                let mut e = p;
                if seat == decl {
                    e.radelc = 70;
                }
                e
            },
            after,
        );
    }
}

#[test]
fn s33_b_changes_a_won_game_and_klop_not() {
    let radelci = [1; 4];
    for klop in [false, true] {
        for (seed, game, d) in matching(radelci, |_, game, score| {
            (contract(game) == Contract::Klop) == klop && (klop || score.declarer_won())
        }) {
            let r = under(&game, seed, radelci, S33_B);
            check(
                "S33 b, won or klop",
                seed,
                &r,
                &d,
                |_, p| p,
                d.radelci_after(),
            );
        }
    }
}
