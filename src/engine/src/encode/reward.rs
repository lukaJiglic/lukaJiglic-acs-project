//! The reward of a deal (`docs/encoding.md` section 8, D117, D121).
//!
//! Let `e` be the four entries the deal writes on paper. The reward of
//! seat i is (e_i - mean of the other three) / 50. The four rewards sum to
//! zero.
//!
//! An entry is a sum of ten parts: game, difference, trula, kralji, kralj
//! ultimo, pagat ultimo, valat, mondfang, klop, radelc. The same formula is
//! applied to each part on its own, which gives 4 x 10 numbers; the ten of
//! a seat add up to its reward. The entries are the training entries:
//! the paper entry plus the +70 of a cancelled radelc (D117 B, part 9).

use crate::score::Score;

use super::{N_SCORE_PARTS, REWARD_SCALE};

/// The entries of a deal and the rewards made from them, by seat index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rewards {
    /// The entry each seat writes on paper: the sum of its first nine
    /// parts.
    pub entries: [i32; 4],
    /// The entry the reward is made from: the paper entry plus the +70 of
    /// a cancelled radelc (D117 B). The sum of all ten parts.
    pub training_entries: [i32; 4],
    /// The ten parts of each entry; they add up to the training entry.
    pub entry_parts: [[i32; N_SCORE_PARTS]; 4],
    /// The reward of each seat: the sum of its ten reward parts.
    pub reward: [f32; 4],
    /// The reward by part: (own part - mean of the others' part) / 50.
    pub parts: [[f32; N_SCORE_PARTS]; 4],
}

/// The rewards of a finished deal.
pub fn rewards(score: &Score) -> Rewards {
    let mut entry_parts = [[0i32; N_SCORE_PARTS]; 4];
    for (seat, row) in crate::deal::Seat::ALL.into_iter().zip(&mut entry_parts) {
        let p = score.parts(seat);
        *row = [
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
        ];
    }

    // (own - (total - own) / 3) / 50, in 64 bits, then rounded once.
    let relative = |own: i32, total: i32| {
        ((f64::from(own) - f64::from(total - own) / 3.0) / f64::from(REWARD_SCALE)) as f32
    };

    let entries = score.entries();
    let training_entries = score.training_entries();
    let total_entry: i32 = training_entries.iter().sum();
    let reward = training_entries.map(|entry| relative(entry, total_entry));

    let mut parts = [[0f32; N_SCORE_PARTS]; 4];
    for part in 0..N_SCORE_PARTS {
        let total: i32 = entry_parts.iter().map(|row| row[part]).sum();
        for seat in 0..4 {
            parts[seat][part] = relative(entry_parts[seat][part], total);
        }
    }
    // Each number is rounded to 32 bits on its own, so the ten parts of a
    // seat may miss its reward by a unit or two in the last place (measured
    // in flow A: at most 2.4e-7 in 40,000 seat-deals, against the 1e-6 the
    // contract asks for). With kontra an entry can be thousands of points
    // (spec 009): the miss grows in proportion to the reward, and the tests
    // allow 1e-6 times the largest reward of the deal.
    Rewards {
        entries,
        training_entries,
        entry_parts,
        reward,
        parts,
    }
}
