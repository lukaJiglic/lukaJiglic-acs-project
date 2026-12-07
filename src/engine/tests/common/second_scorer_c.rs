//! A second scorer for deal flow C, for the tests only.
//!
//! It is written from spec 010 criteria 11 to 33 and 25a with the answers
//! D160 to D166, seat by seat. It does not call the engine's `score`
//! module or the pile accessors of the views. For klop and the high
//! contracts (berač, solo brez, valat) it reads the finished tricks, the
//! klop gifts, the kontra level on the game and the radelci at the start
//! from the public view. Trick winners come from the tests' own
//! `reference_winner` and card points from `points::count` (spec 002).
//! For the six normal contracts it takes parts 0 to 7 from the second
//! scorer of flow A and B ([`second_score`]) and applies the radelci rules
//! on top.
//!
//! The tests compare it with `Game::score` on random deals.

use tarok_engine::{Card, CardSet, Contract, Game, Seat, Target, points};

use super::reference_winner;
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
    game.public()
        .tricks()
        .iter()
        .map(|trick| seat_at(trick.leader, reference_winner(trick.cards)))
        .collect()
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
        Contract::Berac | Contract::SoloBrez | Contract::Valat => high(game, contract, start),
        other if other.is_normal() => normal(game, start),
        other => panic!("{other} is not played in flow C"),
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

    let full = |seat: usize| pts[seat] >= 35;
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
            // Criterion 13.
            -nearest_five(pts[seat])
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
    // Criterion 26: every seat gets a radelc after a klop.
    for r in &mut radelci {
        *r += 1;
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

    let mut parts = [[0; 10]; 4];
    let (value, won) = match contract {
        // Criteria 18 and 19: no trick taken. The deal may stop at the
        // declarer's first trick.
        Contract::Berac => {
            assert!(
                tricks.len() == 12 || winners.last() == Some(&declarer),
                "berač ends early only on the declarer's trick"
            );
            (70, declarer_tricks == 0)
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
                    parts[seat_at(trick.leader, position).index()][7] = -20;
                }
            }
            (80, wins_on_points(pile))
        }
        // Criteria 24 and 25: all twelve tricks. The deal may stop at the
        // declarer's first lost trick.
        Contract::Valat => {
            assert!(
                tricks.len() == 12 || winners.last().is_some_and(|&w| w != declarer),
                "valat ends early only on a lost trick"
            );
            (500, tricks.len() == 12 && declarer_tricks == 12)
        }
        _ => unreachable!(),
    };
    // Criterion 25a: the kontra on the game multiplies part 0.
    let times = kontra_times(public.kontra_level(Target::Game));
    let mut game_part = (if won { value } else { -value }) * times;
    let mut radelci = start;
    let d = declarer.index();
    // Criteria 27 and 28: a radelc doubles once; criterion 29: a win
    // cancels one and adds +70 in part 9.
    if start[d] >= 1 {
        game_part *= 2;
        if won {
            radelci[d] -= 1;
            parts[d][9] = 70;
        }
    }
    parts[d][0] = game_part;
    // Criterion 26.
    for r in &mut radelci {
        *r += 1;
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
        // Criterion 29.
        if won {
            radelci[d] -= 1;
            parts[d][9] = 70;
        }
    }
    // Criterion 26 with D164: any valat, announced or silent, won or lost.
    if valat != 0 {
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
