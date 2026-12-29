//! Hands drawn straight from the guess (spec 046, criterion 1).
//!
//! [`crate::likely_hands`] makes a pool of even draws and takes the likelier
//! ones. The more the guess says, the fewer draws of the pool carry any
//! weight, so a sharp guess is lost on the way or needs a very large pool.
//! Here no pool is made. The chance of a filling of the hidden places is the
//! product of the weights of its cards, given that every place gets exactly
//! as many cards as it has room for. The cards are gone through one by one:
//! a table says for every card and every room left how much weight all ends
//! of the filling have together, and each card then takes its place with its
//! exact chance. That is the distribution a pool of endless size would give.
//!
//! Only the sizes, the bans and the weights are read, all from the seat's own
//! view.

use tarok_engine::Card;

use crate::redraw::PLACES;

/// A place for every card.
pub type Places = Vec<u8>;

/// The table for one position.
pub struct ExactDraws {
    cards: Vec<Card>,
    /// By card: its weight at each place, 0 where it cannot lie.
    weights: Vec<[f64; PLACES]>,
    /// The places with room. The last one is the roomiest; what it has left
    /// follows from the others, so the table leaves it out.
    active: Vec<usize>,
    room: [u8; PLACES],
    /// By place: how far its room moves the index.
    stride: [usize; PLACES],
    /// Entries of one layer.
    size: usize,
    /// Layer k: the weight of all ways to place the cards from k on.
    table: Vec<f64>,
}

impl ExactDraws {
    /// `weights` holds each hidden card with its weight at each place, 0
    /// where it cannot lie; `room` the number of cards each place takes.
    /// `None` if the cards do not fit in any way.
    pub fn new(weights: Vec<(Card, [f64; PLACES])>, room: [u8; PLACES]) -> Option<ExactDraws> {
        let (cards, weights): (Vec<Card>, Vec<[f64; PLACES]>) = weights.into_iter().unzip();
        let n = cards.len();
        if room.iter().map(|&r| usize::from(r)).sum::<usize>() != n {
            return None;
        }
        let mut active: Vec<usize> = (0..PLACES).filter(|&p| room[p] > 0).collect();
        active.sort_by_key(|&p| (room[p], p));
        let mut stride = [0; PLACES];
        let mut size = 1;
        for &p in active.iter().rev().skip(1) {
            stride[p] = size;
            size *= usize::from(room[p]) + 1;
        }
        let mut draws = ExactDraws {
            cards,
            weights,
            active,
            room,
            stride,
            size,
            table: vec![0.0; (n + 1) * size],
        };
        draws.fill_table();
        (draws.table[draws.index(0, &room)] > 0.0).then_some(draws)
    }

    fn index(&self, layer: usize, room: &[u8; PLACES]) -> usize {
        let at: usize = (0..PLACES)
            .map(|p| self.stride[p] * usize::from(room[p]))
            .sum();
        layer * self.size + at
    }

    fn fill_table(&mut self) {
        let n = self.cards.len();
        let Some((&last, others)) = self.active.split_last() else {
            self.table[0] = 1.0; // no hidden card: one way to place nothing
            return;
        };
        let others = others.to_vec();
        self.table[n * self.size] = 1.0;
        for k in (0..n).rev() {
            let left = n - k;
            let w = self.weights[k];
            for at in 0..self.size {
                // The room of each place at this entry.
                let mut room = [0u8; PLACES];
                let mut used = 0;
                for &p in &others {
                    room[p] = (at / self.stride[p] % (usize::from(self.room[p]) + 1)) as u8;
                    used += usize::from(room[p]);
                }
                if used > left || left - used > usize::from(self.room[last]) {
                    continue;
                }
                let next = (k + 1) * self.size + at;
                let mut total = 0.0;
                if left > used {
                    total += w[last] * self.table[next];
                }
                for &p in &others {
                    if room[p] > 0 {
                        total += w[p] * self.table[next - self.stride[p]];
                    }
                }
                self.table[k * self.size + at] = total;
            }
        }
    }

    /// The cards, in the order of [`ExactDraws::draw`].
    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    /// The summed weight of all fillings.
    pub fn total(&self) -> f64 {
        self.table[self.index(0, &self.room)]
    }

    /// One filling with its exact chance: the place of each card. `unit`
    /// gives a new uniform number in [0, 1) at every call.
    pub fn draw(&self, mut unit: impl FnMut() -> f64) -> Places {
        let mut room = self.room;
        let mut places = Vec::with_capacity(self.cards.len());
        for (k, w) in self.weights.iter().enumerate() {
            let mut x = unit() * self.table[self.index(k, &room)];
            let mut chosen = None;
            for &p in &self.active {
                if room[p] == 0 || w[p] <= 0.0 {
                    continue;
                }
                room[p] -= 1;
                let part = w[p] * self.table[self.index(k + 1, &room)];
                room[p] += 1;
                if part <= 0.0 {
                    continue;
                }
                // Rounding at the very end of the sum: the last place with weight.
                chosen = Some(p);
                if x < part {
                    break;
                }
                x -= part;
            }
            let p = chosen.expect("a table with weight has a place for every card");
            room[p] -= 1;
            places.push(p as u8);
        }
        places
    }
}
