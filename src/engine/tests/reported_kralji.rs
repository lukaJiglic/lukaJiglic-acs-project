//! Spec 023, criterion 14: the case the user reported on 2026-12-06. In a
//! solo tri, kralji is announced and a kontra is said on it; the
//! announcer's side does not take all four kings.
//!
//! - An opponent announces, the declarer says kontra, the opponents miss a
//!   king: the declarer's side writes +40 (the opponents' loss, doubled).
//! - The declarer announces, an opponent says kontra, the declarer misses a
//!   king: the declarer writes -40.
//!
//! The deals are found by playing seeded deals with a fixed policy: the
//! first seat that may bids solo tri, the others pass; the announcement and
//! the kontra are said; the cards are drawn at random. No radelci, so the
//! amounts are not doubled. Each game is also checked by the second scorer.

mod common;

use common::second_scorer::assert_scores_agree;
use tarok_engine::talon::KINGS;
use tarok_engine::{Action, Bonus, Contract, Game, Phase, Seat, Target};

/// Who announces kralji.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Announcer {
    Declarer,
    Opponent,
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// One deal with the policy. `None` if the deal did not become a solo tri
/// with the announcement and the kontra.
fn play(seed: u64, announcer: Announcer) -> Option<Game> {
    let dealer = Seat::ALL[(seed % 4) as usize];
    let mut game = Game::from_seed(seed, dealer);
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut bid = false;
    let mut announced = false;
    let mut kontra = false;
    while game.phase() != Phase::Over {
        let seat = game.to_act().expect("a seat acts");
        let legal = game.legal_actions();
        let declarer = game.public().declarer();
        let pick = |a: Action| legal.contains(a).then_some(a);
        let action = match game.phase() {
            Phase::Bidding => {
                if !bid && let Some(a) = pick(Action::Bid(Contract::SoloTri)) {
                    bid = true;
                    a
                } else {
                    pick(Action::Pass).unwrap_or_else(|| legal.iter().next().unwrap())
                }
            }
            Phase::ContractChoice => pick(Action::Bid(Contract::SoloTri))?,
            Phase::Announcements => {
                let is_declarer = Some(seat) == declarer;
                let wants_to_announce = match announcer {
                    Announcer::Declarer => is_declarer,
                    Announcer::Opponent => !is_declarer,
                };
                if !announced
                    && wants_to_announce
                    && let Some(a) = pick(Action::Announce(Bonus::Kralji))
                {
                    announced = true;
                    a
                } else if announced
                    && !kontra
                    && !wants_to_announce
                    && let Some(a) = pick(Action::Kontra(Target::Kralji))
                {
                    kontra = true;
                    a
                } else {
                    pick(Action::Done).unwrap_or_else(|| legal.iter().next().unwrap())
                }
            }
            _ => {
                let all: Vec<Action> = legal.iter().collect();
                all[rng.below(all.len())]
            }
        };
        game.apply(action).expect("a legal action");
    }
    let public = game.public();
    (public.contract() == Some(Contract::SoloTri) && public.kontra_level(Target::Kralji) == 1)
        .then_some(game)
}

/// The first seeded deal where the announcer's side misses a king, with
/// no valat (a valat cancels the bonus).
fn find(announcer: Announcer) -> Game {
    for seed in 0..20_000 {
        let Some(game) = play(seed, announcer) else {
            continue;
        };
        let full = game.full();
        let pile = match announcer {
            Announcer::Declarer => full.declarer_pile(),
            Announcer::Opponent => full.opponents_pile(),
        };
        let score = game.score().expect("over");
        let declarer = game.public().declarer().unwrap();
        if !KINGS.is_subset(pile) && score.parts(declarer).valat == 0 {
            return game;
        }
    }
    panic!("no deal found for {announcer:?}");
}

#[test]
fn c14_an_opponents_failed_kralji_under_kontra_is_plus_40_for_the_declarer() {
    let game = find(Announcer::Opponent);
    let public = game.public();
    let declarer = public.declarer().unwrap();
    let announcer = public.announced(Bonus::Kralji).unwrap();
    assert_ne!(announcer, declarer);
    assert_eq!(public.radelci(), [0; 4]);
    let score = game.score().unwrap();
    // Solo tri: the declarer is alone, so the three others are the opponents.
    assert_eq!(score.parts(declarer).kralji, 40);
    for seat in Seat::ALL.into_iter().filter(|&s| s != declarer) {
        assert_eq!(score.parts(seat).kralji, 0, "the opponents write nothing");
    }
    assert_scores_agree(&game);
}

#[test]
fn c14_the_declarers_failed_kralji_under_kontra_is_minus_40() {
    let game = find(Announcer::Declarer);
    let public = game.public();
    let declarer = public.declarer().unwrap();
    assert_eq!(public.announced(Bonus::Kralji), Some(declarer));
    assert_eq!(public.radelci(), [0; 4]);
    let score = game.score().unwrap();
    assert_eq!(score.parts(declarer).kralji, -40);
    assert_scores_agree(&game);
}
