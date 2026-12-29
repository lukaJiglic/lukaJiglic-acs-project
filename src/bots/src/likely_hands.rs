//! Draws that fit the network's guess (spec 044, part 1).
//!
//! The network says for every unseen card how likely each place is: the hand
//! of one of the other three seats, or out of play. The even draws of the
//! search ([`crate::redraw`]) keep to what is certain and know nothing of
//! that guess. Here a larger pool of even draws is made, each gets the
//! product of the shares of the places where it puts the cards, to the power
//! a, and the search's draws are taken from the pool by that weight.
//!
//! Cards of the taken packet do not count: the network's output is not
//! trained on them (`docs/encoding.md`, F4). All of it comes from the seat's
//! own [`BotView`] (reading 3).

use tarok_engine::encode::inference::knowledge_views;
use tarok_engine::{Card, CardSet, Seat};

use crate::net::exp_neg;
use crate::one_decision::OneDecision;
use crate::redraw::{PLACES, Redrawer};
use crate::view::BotView;

/// Even draws in the pool.
pub const POOL: usize = 512;
/// No share counts as less than this, so one card cannot rule out a draw.
pub const SHARE_FLOOR: f64 = 1e-3;

/// How the draws are weighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Likely {
    /// Even draws that are made.
    pub pool: usize,
    /// The power a, in hundredths. 0 gives every draw the same weight.
    pub hundredths: u16,
}

impl Likely {
    pub fn power(self) -> f64 {
        f64::from(self.hundredths) / 100.0
    }
}

/// The network's guess at one decision: for each unseen card its share at
/// each place, 0 where the card cannot lie.
#[derive(Clone, Debug)]
pub struct Guess {
    seat: Seat,
    unseen: CardSet,
    /// By card: out of play, then the other seats in turn order.
    shares: Vec<[f64; 4]>,
    ln: Vec<[f64; 4]>,
}

impl Guess {
    pub fn new(decision: &OneDecision, view: &BotView<'_>) -> Guess {
        let redrawer = Redrawer::from_view(view.public(), view.own());
        Guess::with_places(decision, view, |card| redrawer.places(card))
    }

    /// [`Guess::new`] with the places from a redrawer that is already made.
    pub(crate) fn with_places(
        decision: &OneDecision,
        view: &BotView<'_>,
        places: impl Fn(Card) -> [bool; PLACES],
    ) -> Guess {
        Guess::from_rows(&decision.card_rows(), view, places)
    }

    /// The guess of any network from its raw card rows, four per real card
    /// (spec 044, part 2).
    pub fn from_rows(
        rows: &[f32],
        view: &BotView<'_>,
        places: impl Fn(Card) -> [bool; PLACES],
    ) -> Guess {
        let seat = view.seat();
        let known = knowledge_views(view.public(), view.own());
        let mut shares = vec![[0.0; 4]; 54];
        let mut ln = vec![[0.0; 4]; 54];
        for card in known.unseen {
            let i = usize::from(card.index());
            let places = places(card);
            let ok: [bool; 4] = std::array::from_fn(|p| {
                if p == 0 {
                    places[4..].contains(&true)
                } else {
                    let s = seat.plus(p).index();
                    places[s] && !known.cannot_hold[s].contains(card)
                }
            });
            let row = &rows[4 * i..4 * i + 4];
            let top = (0..4)
                .filter(|&p| ok[p])
                .map(|p| f64::from(row[p]))
                .fold(f64::NEG_INFINITY, f64::max);
            for p in (0..4).filter(|&p| ok[p]) {
                shares[i][p] = exp_neg(f64::from(row[p]) - top);
            }
            let sum: f64 = shares[i].iter().sum();
            if sum > 0.0 {
                shares[i].iter_mut().for_each(|x| *x /= sum);
            }
            ln[i] = shares[i].map(|x| x.max(SHARE_FLOOR).ln());
        }
        Guess {
            seat,
            unseen: known.unseen,
            shares,
            ln,
        }
    }

    /// The cards the guess is about.
    pub fn unseen(&self) -> CardSet {
        self.unseen
    }

    /// The share of `card` at `place`: 0 out of play, 1 to 3 the seats after
    /// the observer.
    pub fn share(&self, card: Card, place: usize) -> f64 {
        self.shares[usize::from(card.index())][place]
    }

    /// Where `card` lies when the seats hold `hands`.
    pub fn place(&self, hands: &[CardSet; 4], card: Card) -> usize {
        (1..4)
            .find(|&p| hands[self.seat.plus(p).index()].contains(card))
            .unwrap_or(0)
    }

    /// ln of the weight of `card` at `place` of a draw (seats 0 to 3, then out
    /// of play) at a = 1; 0 for a card the guess says nothing about.
    pub fn ln_at(&self, card: Card, place: usize) -> f64 {
        if !self.unseen.contains(card) {
            return 0.0;
        }
        let p = if place < 4 {
            (place + 4 - self.seat.index()) % 4
        } else {
            0
        };
        self.ln[usize::from(card.index())][p]
    }

    /// ln of the weight of a draw at a = 1.
    pub fn ln_weight(&self, hands: &[CardSet; 4]) -> f64 {
        self.unseen
            .into_iter()
            .map(|card| self.ln[usize::from(card.index())][self.place(hands, card)])
            .sum()
    }
}

/// Systematic resampling: how often each draw is taken when `n` are taken by
/// weight, with one uniform number `u` in [0, 1). Each count is the draw's
/// share times `n`, rounded up or down. Even weights with as many draws as
/// `n` take each draw once.
pub fn resample(ln_weights: &[f64], n: usize, u: f64) -> Vec<u32> {
    let top = ln_weights.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let weights: Vec<f64> = ln_weights.iter().map(|&w| exp_neg(w - top)).collect();
    let total: f64 = weights.iter().sum();
    // Coarse enough that k + u is exact for every k up to `n`.
    let u = (u * f64::from(1u32 << 30)).floor() / f64::from(1u32 << 30);
    let mut counts = vec![0; weights.len()];
    let (mut before, mut k) = (0.0, 0usize);
    for (count, w) in counts.iter_mut().zip(&weights) {
        before += w;
        while k < n && k as f64 + u < before * n as f64 / total {
            k += 1;
            *count += 1;
        }
    }
    // Rounding at the very end of the sum: the last draw with weight.
    if k < n
        && let Some(last) = weights.iter().rposition(|&w| w > 0.0)
    {
        counts[last] += (n - k) as u32;
    }
    counts
}

/// The number of different draws that `counts` is worth: n² / Σ count². A
/// draw taken twice says nothing new, so the standard errors go by this.
pub fn effective(counts: &[u32]) -> f64 {
    let n: f64 = counts.iter().map(|&c| f64::from(c)).sum();
    let squares: f64 = counts.iter().map(|&c| f64::from(c) * f64::from(c)).sum();
    n * n / squares
}
