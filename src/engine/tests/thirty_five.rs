//! Spec 031: 35 points plus a card wins (D197, S24 b).
//!
//! A pile is counted in thirds of a point (`points::thirds`). A count of 35
//! is 104, 105 or 106 thirds: two cards left over after counting in threes
//! (34 2/3), none (35), or one (35 1/3). The declarer's side wins on card
//! points at 106 thirds or more (reading 1); solo brez the same (reading
//! 2); a win at 35 1/3 scores the game value with a difference of 0
//! (reading 3).
//!
//! Each case is one whole deal: A (seat 0, forehand, D deals) declares the
//! contract, the talon exchange and the play are drawn from the seed, and
//! the round of announcements is passed or holds one kontra by B. The seeds
//! are the first ones from 0 whose pile has the wanted thirds; each test
//! checks the pile with the second scorer's pile or the tricks, so a change
//! of the deal or the play fails here before the score is read. The
//! ignored test `find_seeds` prints them again.
//!
//! Every case also compares all ten parts of all four seats with the
//! second scorer of flow C, which applies the rule on its own (criterion
//! 3).

mod common;

use common::flow::{A, B, D, act, declare};
use common::second_scorer::second_score;
use common::second_scorer_c::{engine_parts_c, second_score_c};
use tarok_engine::{Action, CardSet, Contract, Deal, Game, Phase, Seat, Target, points, score};

/// A seeded number stream (xorshift), for the talon exchange and the play.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// A declares `contract` (or all pass to klop), then every decision outside
/// the round of announcements is a seeded legal choice. In the round, B
/// says kontra on the game if `kontra`, everyone else says "done".
fn play(seed: u64, contract: Contract, radelci: [u8; 4], kontra: bool) -> Game {
    let mut game = Game::with_radelci(&Deal::from_seed(seed), D, radelci);
    if contract == Contract::Klop {
        while game.phase() == Phase::Bidding {
            let seat = game.to_act().unwrap();
            let action = if game.legal_actions().contains(Action::Bid(Contract::Klop)) {
                Action::Bid(Contract::Klop)
            } else {
                Action::Pass
            };
            act(&mut game, seat, action);
        }
    } else {
        declare(&mut game, A, contract);
    }
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut said = false;
    let mut actions = 0;
    while game.phase() != Phase::Over {
        actions += 1;
        assert!(actions <= 200, "the deal does not end");
        let action = if game.phase() == Phase::Announcements {
            if kontra && !said && game.to_act() == Some(B) {
                said = true;
                Action::Kontra(Target::Game)
            } else {
                Action::Done
            }
        } else {
            let legal: Vec<Action> = game.legal_actions().iter().collect();
            legal[(next(&mut state) % legal.len() as u64) as usize]
        };
        game.apply(action).expect("a legal action");
    }
    assert_eq!(game.public().contract(), Some(contract), "seed {seed}");
    if kontra {
        assert_eq!(game.public().kontra_level(Target::Game), 1, "seed {seed}");
    }
    game
}

/// The cards of the tricks `seat` won, read from the tricks.
fn tricks_of(game: &Game, seat: Seat) -> CardSet {
    let mut pile = CardSet::EMPTY;
    for trick in game.public().tricks() {
        if trick.winner == seat {
            for card in trick.cards {
                pile.insert(card);
            }
        }
    }
    pile
}

/// The thirds of the declarer's side: the second scorer's pile for a
/// normal contract, the declarer's tricks in solo brez (the talon is the
/// opponents').
fn declarer_thirds(game: &Game) -> u16 {
    match game.public().contract() {
        Some(Contract::SoloBrez) => points::thirds(tricks_of(game, A)),
        _ => points::thirds(second_score(game).declarer_pile),
    }
}

/// All ten parts of all four seats agree with the second scorer of flow C.
fn second_scorer_agrees(game: &Game) {
    let second = second_score_c(game);
    for seat in Seat::ALL {
        assert_eq!(
            engine_parts_c(game, seat),
            second.parts[seat.index()],
            "seat {}",
            seat.index()
        );
    }
    assert_eq!(game.score().unwrap().radelci_after(), second.radelci_after);
}

/// The partner of a normal contract with a called king, if not the
/// declarer itself.
fn partner(game: &Game) -> Option<Seat> {
    game.full().partner().filter(|&p| p != A)
}

// Seeds: the first from 0 with the wanted pile (see `find_seeds`).
const SOLO_TRI_106: u64 = 471;
const SOLO_TRI_105: u64 = 22;
const SOLO_TRI_104: u64 = 742;
const TRI_PARTNER_106: u64 = 219;
const SOLO_BREZ_106: u64 = 538;
const RADELC_106: u64 = 471;
const KONTRA_106: u64 = 471;
const KLOP_106: u64 = 105;
const KLOP_104: u64 = 31;

#[test]
fn c01_the_threshold_is_106_thirds() {
    assert_eq!(score::THIRDS_TO_WIN, 106);
    for contract in common::flow::NORMAL {
        let value = contract.game_value().unwrap();
        assert_eq!(score::game_and_difference(contract, 106), Some((value, 0)));
        assert_eq!(score::game_and_difference(contract, 105), Some((-value, 0)));
        assert_eq!(score::game_and_difference(contract, 104), Some((-value, 0)));
        assert_eq!(score::game_and_difference(contract, 107), Some((value, 0)));
        assert_eq!(score::game_and_difference(contract, 103), Some((-value, 0)));
    }
}

#[test]
fn c02_solo_tri_with_35_and_a_third_wins_40() {
    let game = play(SOLO_TRI_106, Contract::SoloTri, [0; 4], false);
    assert_eq!(declarer_thirds(&game), 106);
    let score = game.score().unwrap();
    assert_eq!(score.declarer_points(), 35);
    assert_eq!(score.opponents_points(), 35);
    assert!(score.declarer_won());
    assert!(score.won_on_a_card());
    assert_eq!((score.parts(A).game, score.parts(A).difference), (40, 0));
    second_scorer_agrees(&game);
}

#[test]
fn c02_solo_tri_with_35_exactly_loses_40() {
    let game = play(SOLO_TRI_105, Contract::SoloTri, [0; 4], false);
    assert_eq!(declarer_thirds(&game), 105);
    let score = game.score().unwrap();
    assert_eq!(score.declarer_points(), 35);
    assert!(!score.declarer_won());
    assert!(!score.won_on_a_card());
    assert_eq!((score.parts(A).game, score.parts(A).difference), (-40, 0));
    second_scorer_agrees(&game);
}

#[test]
fn c02_solo_tri_with_34_and_two_thirds_loses_40() {
    // Counted 35 with two cards left over: the opponents hold 35 1/3.
    let game = play(SOLO_TRI_104, Contract::SoloTri, [0; 4], false);
    assert_eq!(declarer_thirds(&game), 104);
    let score = game.score().unwrap();
    assert_eq!(score.declarer_points(), 35);
    assert_eq!(score.opponents_points(), 35);
    assert!(!score.declarer_won());
    assert!(!score.won_on_a_card());
    assert_eq!((score.parts(A).game, score.parts(A).difference), (-40, 0));
    second_scorer_agrees(&game);
}

#[test]
fn c02_tri_with_a_partner_and_35_and_a_third_both_write_10() {
    let game = play(TRI_PARTNER_106, Contract::Tri, [0; 4], false);
    assert_eq!(declarer_thirds(&game), 106);
    let partner = partner(&game).expect("a partner");
    let score = game.score().unwrap();
    assert!(score.declarer_won());
    assert!(score.won_on_a_card());
    for seat in [A, partner] {
        let parts = score.parts(seat);
        assert_eq!(
            (parts.game, parts.difference),
            (10, 0),
            "seat {}",
            seat.index()
        );
    }
    second_scorer_agrees(&game);
}

#[test]
fn c02_solo_brez_with_35_and_a_third_wins_80() {
    let game = play(SOLO_BREZ_106, Contract::SoloBrez, [0; 4], false);
    assert_eq!(declarer_thirds(&game), 106);
    let score = game.score().unwrap();
    assert_eq!(score.declarer_points(), 35);
    assert!(score.declarer_won());
    assert!(score.won_on_a_card());
    assert_eq!(score.parts(A).game, 80);
    second_scorer_agrees(&game);
}

#[test]
fn c02_a_win_at_35_and_a_third_cancels_a_radelc() {
    let game = play(RADELC_106, Contract::SoloTri, [1, 0, 0, 0], false);
    assert_eq!(declarer_thirds(&game), 106);
    let score = game.score().unwrap();
    assert!(score.declarer_won());
    // Doubled once by the radelc, then the radelc is cancelled (S33 a).
    assert_eq!((score.parts(A).game, score.parts(A).difference), (80, 0));
    assert_eq!(score.parts(A).radelc, score::RADELC_CANCELLED);
    assert_eq!(score.radelci_after()[A.index()], 0);
    second_scorer_agrees(&game);
}

#[test]
fn c02_kontra_on_the_game_doubles_a_win_at_35_and_a_third() {
    let game = play(KONTRA_106, Contract::SoloTri, [0; 4], true);
    assert_eq!(declarer_thirds(&game), 106);
    let score = game.score().unwrap();
    assert!(score.declarer_won());
    assert_eq!((score.parts(A).game, score.parts(A).difference), (80, 0));
    second_scorer_agrees(&game);
}

#[test]
fn c02_klop_35_and_a_third_and_34_and_two_thirds_are_full() {
    // Klop keeps S28 b: 35 or more is full, whatever is left over.
    for (seed, thirds) in [(KLOP_106, 106), (KLOP_104, 104)] {
        let game = play(seed, Contract::Klop, [0; 4], false);
        let seat = Seat::ALL
            .into_iter()
            .find(|&s| points::thirds(game.public().tricks_won(s)) == thirds)
            .unwrap_or_else(|| panic!("seed {seed}: no seat with {thirds} thirds"));
        let score = game.score().unwrap();
        assert!(!score.declarer_won());
        assert!(!score.won_on_a_card());
        assert_eq!(score.parts(seat).klop, score::KLOP_FULL, "seed {seed}");
        second_scorer_agrees(&game);
    }
}

#[test]
fn c02_won_on_a_card_only_at_106_thirds() {
    // Over random normal and solo brez deals: the flag is set exactly when
    // the declarer's side wins with 106 thirds, and a card-point win is
    // exactly 106 thirds or more.
    let mut seen = [0usize; 3];
    for seed in 0..3000 {
        for contract in [Contract::SoloTri, Contract::Tri, Contract::SoloBrez] {
            let game = play(seed, contract, [0; 4], false);
            let score = game.score().unwrap();
            let tricks = game.public().tricks();
            let ours = tricks
                .iter()
                .filter(|t| t.winner == A || Some(t.winner) == partner(&game))
                .count();
            if contract != Contract::SoloBrez && (ours == 0 || ours == tricks.len()) {
                continue; // a valat decides, not the card points
            }
            let thirds = declarer_thirds(&game);
            assert_eq!(
                score.declarer_won(),
                thirds >= 106,
                "seed {seed} {contract:?}"
            );
            assert_eq!(
                score.won_on_a_card(),
                thirds == 106,
                "seed {seed} {contract:?}"
            );
            if (104..=106).contains(&thirds) {
                seen[usize::from(thirds - 104)] += 1;
            }
        }
    }
    assert!(
        seen.iter().all(|&n| n > 0),
        "every case of 35 is met: {seen:?}"
    );
}

/// Prints the first seed from 0 for each case. Run with
/// `cargo test --test thirty_five -- --ignored --nocapture`.
#[test]
#[ignore]
fn find_seeds() {
    let first = |name: &str, test: &dyn Fn(u64) -> bool| {
        let seed = (0..100_000).find(|&s| test(s)).expect("a seed");
        println!("{name}: {seed}");
    };
    let normal = |contract, radelci, kontra, thirds| {
        move |s| {
            let game = play(s, contract, radelci, kontra);
            let tricks = game.public().tricks();
            let ours = tricks
                .iter()
                .filter(|t| t.winner == A || Some(t.winner) == partner(&game))
                .count();
            ours > 0 && ours < tricks.len() && declarer_thirds(&game) == thirds
        }
    };
    first(
        "SOLO_TRI_106",
        &normal(Contract::SoloTri, [0; 4], false, 106),
    );
    first(
        "SOLO_TRI_105",
        &normal(Contract::SoloTri, [0; 4], false, 105),
    );
    first(
        "SOLO_TRI_104",
        &normal(Contract::SoloTri, [0; 4], false, 104),
    );
    first("TRI_PARTNER_106", &|s| {
        let game = play(s, Contract::Tri, [0; 4], false);
        partner(&game).is_some() && normal(Contract::Tri, [0; 4], false, 106)(s)
    });
    first("SOLO_BREZ_106", &|s| {
        declarer_thirds(&play(s, Contract::SoloBrez, [0; 4], false)) == 106
    });
    first(
        "RADELC_106",
        &normal(Contract::SoloTri, [1, 0, 0, 0], false, 106),
    );
    first("KONTRA_106", &normal(Contract::SoloTri, [0; 4], true, 106));
    for thirds in [106, 104] {
        first(&format!("KLOP_{thirds}"), &|s| {
            let game = play(s, Contract::Klop, [0; 4], false);
            Seat::ALL
                .into_iter()
                .any(|seat| points::thirds(game.public().tricks_won(seat)) == thirds)
        });
    }
}
