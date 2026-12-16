//! A second scorer for deal flow C, for the tests only.
//!
//! It is written from spec 010 criteria 11 to 33 and 25a with the answers
//! D160 to D166, seat by seat. It does not call the engine's `score`
//! module or the pile accessors of the views. For klop and the high
//! contracts (berač, solo brez, valat, and with the switch on odprti
//! berač and barvni valat) it reads the finished tricks, the
//! klop gifts, the kontra level on the game and the radelci at the start
//! from the public view. Trick winners come from the tests' own
//! `reference_winner` and card points from `points::count` (spec 002).
//! For the six normal contracts it takes parts 0 to 7 from the second
//! scorer of flow A and B ([`second_score`]) and applies the radelci rules
//! on top.
//!
//! The tests compare it with `Game::score` on random deals.

use tarok_engine::rules::{
    KlopFull, MondInTrula, MondfangValue, PagatUltimoWriter, PartnerShare, RadelcCancel,
    RadelcTriggers, Rounding, SoloBrez, TrulaTrick,
};
use tarok_engine::{Card, CardSet, Contract, Game, Rules, Seat, Target, points};

use super::reference_winner_rules;
use super::second_scorer::{second_score, wins_on_points};

/// The ten parts of one seat, in the order of `docs/encoding.md` section
/// 4: game, difference, trula, kralji, kralj ultimo, pagat ultimo, valat,
/// mondfang, klop, radelc.
pub type PartsC = [i32; 10];

/// What the second scorer finds for a finished deal of flow C.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecondC {
    /// The parts by seat index.
    pub parts: [PartsC; 4],
    /// Each seat's radelci after the deal, by seat index.
    pub radelci_after: [u8; 4],
}

impl SecondC {
    /// The training entry of each seat: the sum of its ten parts.
    pub fn totals(&self) -> [i32; 4] {
        self.parts.map(|parts| parts.iter().sum())
    }
}

/// The seat that played the card at `position` of a trick led by `leader`.
fn seat_at(leader: Seat, position: usize) -> Seat {
    Seat::new(((leader.index() + position) % 4) as u8).unwrap()
}

/// The winner of each finished trick, found from the cards.
fn winners(game: &Game) -> Vec<Seat> {
    let any_order = game.public().rules().trula_trick == TrulaTrick::AnyOrder;
    let colour = game.public().contract() == Some(Contract::BarvniValat);
    game.public()
        .tricks()
        .iter()
        .map(|trick| {
            let position = if colour && !trick.cards[0].is_tarok() {
                colour_winner(trick.cards)
            } else {
                reference_winner_rules(trick.cards, any_order)
            };
            seat_at(trick.leader, position)
        })
        .collect()
}

/// Barvni valat with a suit led (spec 010, criterion 54): the highest card
/// of that suit takes the trick; a tarok does not. Cards of one suit rise
/// with the card index (`docs/encoding.md` section 1).
fn colour_winner(cards: [Card; 4]) -> usize {
    (0..4)
        .filter(|&i| cards[i].suit() == cards[0].suit())
        .max_by_key(|&i| cards[i].index())
        .unwrap()
}

/// Spec 036, S32 (reading 10): does this deal give every seat a radelc?
/// `klop` for a klop, `other` for a high contract or a valat.
fn gives(rules: Rules, klop: bool, other: bool) -> bool {
    match rules.radelc_triggers {
        RadelcTriggers::KlopHighValat => klop || other,
        RadelcTriggers::KlopOnly => klop,
        RadelcTriggers::Off => false,
    }
}

/// Spec 036, S33 (reading 11): does the declarer's game use a radelc?
fn uses_radelc(rules: Rules, won: bool) -> bool {
    won || rules.radelc_cancel == RadelcCancel::NextGame
}

/// The mondfang under S29 (spec 036).
fn mondfang_value(rules: Rules) -> i32 {
    match rules.mondfang {
        MondfangValue::Twenty => -20,
        MondfangValue::TwentyOne => -21,
    }
}

/// The multiple of 5 nearest to `points`, found by trying them all. A
/// whole number is never halfway between two multiples of 5.
fn nearest_five(points: u8) -> i32 {
    let exact = i32::from(points);
    (0..=14)
        .map(|k| 5 * k)
        .min_by_key(|multiple| (multiple - exact).abs())
        .unwrap()
}

/// 1, 2, 4, 8 or 16 for kontra levels 0 to 4 (criterion 25a).
fn kontra_times(level: u8) -> i32 {
    [1, 2, 4, 8, 16][usize::from(level)]
}

pub fn second_score_c(game: &Game) -> SecondC {
    let public = game.public();
    let contract = public.contract().expect("a contract");
    let start = public.radelci();
    match contract {
        Contract::Klop => klop(game, start),
        normal_contract if normal_contract.is_normal() => normal(game, start),
        _ => high(game, contract, start),
    }
}

/// Klop: criteria 10 to 14 and 30 (D161).
fn klop(game: &Game, start: [u8; 4]) -> SecondC {
    let public = game.public();
    let tricks = public.tricks();
    assert_eq!(tricks.len(), 12, "a klop plays all twelve tricks");
    let winners = winners(game);

    // Each seat's pile: the cards of the tricks it won, and the talon card
    // given to trick i (1 to 6) if it won trick i (criterion 10).
    let mut piles = [CardSet::EMPTY; 4];
    let mut won = [0u32; 4];
    let talon = game.full().talon();
    for (i, trick) in tricks.iter().enumerate() {
        let winner = winners[i].index();
        won[winner] += 1;
        for card in trick.cards {
            assert!(piles[winner].insert(card), "{card} in two tricks");
        }
        if i < 6 {
            let gift = public.klop_gift(i + 1).expect("tricks 1 to 6 get a gift");
            // The talon in its order (criterion 10).
            assert_eq!(gift, talon[i], "the gift of trick {}", i + 1);
            assert!(piles[winner].insert(gift), "{gift} given twice");
        } else {
            assert_eq!(public.klop_gift(i + 1), None, "no gift after trick 6");
        }
    }
    let all = piles[0] | piles[1] | piles[2] | piles[3];
    assert_eq!(all.len(), 54, "every card is in a pile");
    let pts = piles.map(points::count);

    let rules = public.rules();
    // S28 (reading 8): a seat is full at 35 or more under b, more than 35
    // under a.
    let full = |seat: usize| match rules.klop_full {
        KlopFull::AtLeast35 => pts[seat] >= 35,
        KlopFull::MoreThan35 => pts[seat] > 35,
    };
    let empty = |seat: usize| won[seat] == 0;
    let any_extreme = (0..4).any(|s| full(s) || empty(s));

    let mut parts = [[0; 10]; 4];
    let mut radelci = start;
    for seat in 0..4 {
        let entry = if any_extreme {
            // Criteria 11 and 12: only the full and the empty seats score.
            // An empty seat has no points, so it is never full as well.
            if empty(seat) {
                70
            } else if full(seat) {
                -70
            } else {
                0
            }
        } else {
            // Criterion 13; S25 b (reading 6): exact.
            if rules.rounding == Rounding::Exact {
                -i32::from(pts[seat])
            } else {
                -nearest_five(pts[seat])
            }
        };
        if entry == 70 && start[seat] >= 1 {
            // Criterion 30, D161: doubled, one radelc cancelled, +70 in
            // part 9.
            parts[seat][8] = 140;
            parts[seat][9] = 70;
            radelci[seat] -= 1;
        } else {
            parts[seat][8] = entry;
        }
    }
    // Criterion 26: every seat gets a radelc after a klop (S32 a and b).
    if gives(rules, true, false) {
        for r in &mut radelci {
            *r += 1;
        }
    }
    SecondC {
        parts,
        radelci_after: radelci,
    }
}

/// Berač, solo brez and valat as a contract: criteria 18 to 25a, 26 to 29.
fn high(game: &Game, contract: Contract, start: [u8; 4]) -> SecondC {
    let public = game.public();
    let declarer = public.declarer().expect("a declarer");
    let tricks = public.tricks();
    let winners = winners(game);
    let declarer_tricks = winners.iter().filter(|&&w| w == declarer).count();
    let rules = public.rules();
    let mut difference = 0;

    let mut parts = [[0; 10]; 4];
    let (value, won) = match contract {
        // Criteria 18 and 19: no trick taken. The deal may stop at the
        // declarer's first trick.
        // Odprti berač is berač with an open hand, worth 90 (spec 010,
        // criterion 50).
        Contract::Berac | Contract::OdprtiBerac => {
            assert!(
                tricks.len() == 12 || winners.last() == Some(&declarer),
                "berač ends early only on the declarer's trick"
            );
            let value = if contract == Contract::Berac { 70 } else { 90 };
            (value, declarer_tricks == 0)
        }
        // Criteria 20 to 22: the declarer's tricks only; the talon is the
        // opponents'.
        Contract::SoloBrez => {
            assert_eq!(tricks.len(), 12, "solo brez plays all twelve tricks");
            let mut pile = CardSet::EMPTY;
            for (trick, &winner) in tricks.iter().zip(&winners) {
                if winner == declarer {
                    for card in trick.cards {
                        pile.insert(card);
                    }
                }
            }
            // Criterion 22: a mond captured in play by the škis. The mond's
            // player pays. A mond in the talon costs nothing.
            for trick in tricks {
                if trick.cards.contains(&Card::SKIS)
                    && let Some(position) = trick.cards.iter().position(|&c| c == Card::MOND)
                {
                    // S22 b: not when the pagat takes the trick.
                    let any_order = rules.trula_trick == TrulaTrick::AnyOrder;
                    let taken_by = reference_winner_rules(trick.cards, any_order);
                    if rules.mond_in_trula == MondInTrula::NoMondfang
                        && trick.cards[taken_by] == Card::PAGAT
                    {
                        continue;
                    }
                    parts[seat_at(trick.leader, position).index()][7] = mondfang_value(rules);
                }
            }
            // S31 b (reading 9): 80 and the difference, as a normal
            // contract of value 80.
            if rules.solo_brez == SoloBrez::PlusDifference {
                let exact = i32::from(points::count(pile)) - 35;
                difference = if rules.rounding == Rounding::Exact {
                    exact
                } else {
                    (-7..=7)
                        .map(|k| 5 * k)
                        .min_by_key(|m: &i32| (m - exact).abs())
                        .unwrap()
                };
            }
            (80, wins_on_points(pile))
        }
        // Criteria 24 and 25: all twelve tricks. The deal may stop at the
        // declarer's first lost trick.
        // Barvni valat: the same, worth 125 (spec 010, criterion 58).
        Contract::Valat | Contract::BarvniValat => {
            assert!(
                tricks.len() == 12 || winners.last().is_some_and(|&w| w != declarer),
                "valat ends early only on a lost trick"
            );
            let value = if contract == Contract::Valat {
                500
            } else {
                125
            };
            (value, tricks.len() == 12 && declarer_tricks == 12)
        }
        _ => unreachable!(),
    };
    // Criterion 25a: the kontra on the game multiplies part 0.
    let times = kontra_times(public.kontra_level(Target::Game));
    let mut game_part = (if won { value } else { -value }) * times;
    let mut difference_part = difference * times;
    let mut radelci = start;
    let d = declarer.index();
    // Criteria 27 and 28: a radelc doubles once; criterion 29: a win
    // cancels one and adds +70 in part 9 (S33 b: a loss too).
    if start[d] >= 1 {
        game_part *= 2;
        difference_part *= 2;
        if uses_radelc(rules, won) {
            radelci[d] -= 1;
            parts[d][9] = 70;
        }
    }
    parts[d][0] = game_part;
    parts[d][1] = difference_part;
    // Criterion 26 (S32 a only).
    if gives(rules, false, true) {
        for r in &mut radelci {
            *r += 1;
        }
    }
    SecondC {
        parts,
        radelci_after: radelci,
    }
}

/// The six normal contracts: parts 0 to 7 from the flow A and B second
/// scorer, then criteria 26 to 29 with D164.
fn normal(game: &Game, start: [u8; 4]) -> SecondC {
    let public = game.public();
    let declarer = public.declarer().expect("a declarer");
    let partner = game.full().partner();
    let second = second_score(game);
    let mut parts = [[0; 10]; 4];
    for (ours, theirs) in parts.iter_mut().zip(&second.parts) {
        ours[..8].copy_from_slice(theirs);
    }
    let d = declarer.index();
    let valat = parts[d][6];
    // A win: 35 points plus a card (D197), or, when a valat part is scored, a
    // positive valat part (the engine's reading 9).
    let won = if valat != 0 {
        valat > 0
    } else {
        wins_on_points(second.declarer_pile)
    };
    let mut radelci = start;
    if start[d] >= 1 {
        // Criteria 27 and 28: parts 0 to 6 of the declarer and the partner,
        // once, kontra already in them. Not the mondfang.
        let side: Vec<usize> = std::iter::once(d)
            .chain(partner.map(|p| p.index()))
            .collect();
        for &seat in &side {
            for part in &mut parts[seat][..7] {
                *part *= 2;
            }
        }
        // Criterion 29 (S33 b: a loss too).
        if uses_radelc(public.rules(), won) {
            radelci[d] -= 1;
            parts[d][9] = 70;
        }
    }
    // S26 b (reading 7, open point E): the partner writes half of the
    // declarer's entry without the mondfang, after the radelc, a half
    // rounded away from zero. Split over the parts: each halved toward
    // zero, the rest of the rounding in the first part the declarer has.
    if public.rules().partner_share == PartnerShare::Half
        && let Some(p) = partner.map(|p| p.index())
        && p != d
    {
        // S41 b: pagat ultimo is its player's own and is not shared, so it
        // is taken out of what is halved (spec 041, reading 8).
        let own_pagat = public.rules().pagat_writer == PagatUltimoWriter::Player;
        let mut shared = parts[d];
        if own_pagat {
            shared[5] = 0;
        }
        let partners_own = parts[p][5];
        let whole: i32 = shared[..7].iter().sum();
        let half = if whole >= 0 {
            (whole + 1) / 2
        } else {
            (whole - 1) / 2
        };
        let mut split = [0; 7];
        for i in 0..7 {
            split[i] = shared[i] / 2;
        }
        let rest = half - split.iter().sum::<i32>();
        if let Some(i) = (0..7).find(|&i| shared[i] != 0) {
            split[i] += rest;
        }
        if own_pagat {
            split[5] = partners_own;
        }
        parts[p][..7].copy_from_slice(&split);
    }
    // Criterion 26 with D164: any valat, announced or silent, won or lost
    // (S32 a only).
    if valat != 0 && gives(public.rules(), false, true) {
        for r in &mut radelci {
            *r += 1;
        }
    }
    SecondC {
        parts,
        radelci_after: radelci,
    }
}

/// The engine's ten parts of a seat in the order of [`PartsC`].
pub fn engine_parts_c(game: &Game, seat: Seat) -> PartsC {
    let score = game.score().expect("the deal is over");
    let p = score.parts(seat);
    [
        p.game,
        p.difference,
        p.trula,
        p.kralji,
        p.kralj_ultimo,
        p.pagat_ultimo,
        p.valat,
        p.mondfang,
        p.klop,
        p.radelc,
    ]
}
