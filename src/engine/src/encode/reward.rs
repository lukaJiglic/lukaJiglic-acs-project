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
//! the paper entry plus the +70 of a cancelled radelc (D117 B, part 9),
//! minus the failed-claim penalty (spec 032, D210). The penalty goes into
//! the part of its bonus (parts 2 to 5), so there are still ten parts.

use crate::score::Score;

use super::{N_SCORE_PARTS, REWARD_SCALE};

/// The entries of a deal and the rewards made from them, by seat index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rewards {
    /// The entry each seat writes on paper: the sum of its first nine
    /// parts.
    pub entries: [i32; 4],
    /// The entry the reward is made from: the paper entry plus the +70 of
    /// a cancelled radelc (D117 B), minus the failed-claim penalty (D210).
    /// The sum of the ten training parts.
    pub training_entries: [i32; 4],
    /// The ten parts of each entry as written, the radelc part included.
    /// Records use these; they hold no failed-claim penalty.
    pub entry_parts: [[i32; N_SCORE_PARTS]; 4],
    /// The ten parts the reward is made from: `entry_parts` with the
    /// failed-claim penalty added to the trula, kralji, kralj ultimo and
    /// pagat ultimo parts. They add up to the training entry.
    pub training_parts: [[i32; N_SCORE_PARTS]; 4],
    /// The reward of each seat: the sum of its ten reward parts.
    pub reward: [f32; 4],
    /// The reward made from the paper entries alone, with no radelc +70
    /// and no failed-claim penalty. Matches score by it (spec 032): a
    /// match plays first deals with no radelci, where it equals the reward
    /// of engine 0.5.0 and older.
    pub paper_reward: [f32; 4],
    /// The reward by part: (own part - mean of the others' part) / 50.
    pub parts: [[f32; N_SCORE_PARTS]; 4],
}

/// The rewards of a finished deal.
pub fn rewards(score: &Score) -> Rewards {
    let mut entry_parts = [[0i32; N_SCORE_PARTS]; 4];
    let mut training_parts = [[0i32; N_SCORE_PARTS]; 4];
    for (seat_index, seat) in crate::deal::Seat::ALL.into_iter().enumerate() {
        let p = score.parts(seat);
        let row = [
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
        let f = p.failed_claims;
        let mut training = row;
        training[2] += f.trula;
        training[3] += f.kralji;
        training[4] += f.kralj_ultimo;
        training[5] += f.pagat_ultimo;
        entry_parts[seat_index] = row;
        training_parts[seat_index] = training;
    }

    // (own - (total - own) / 3) / 50, in 64 bits, then rounded once.
    let relative = |own: i32, total: i32| {
        ((f64::from(own) - f64::from(total - own) / 3.0) / f64::from(REWARD_SCALE)) as f32
    };

    let entries = score.entries();
    let training_entries = score.training_entries();
    let total_entry: i32 = training_entries.iter().sum();
    let reward = training_entries.map(|entry| relative(entry, total_entry));
    let total_paper: i32 = entries.iter().sum();
    let paper_reward = entries.map(|entry| relative(entry, total_paper));

    let mut parts = [[0f32; N_SCORE_PARTS]; 4];
    for part in 0..N_SCORE_PARTS {
        let total: i32 = training_parts.iter().map(|row| row[part]).sum();
        for seat in 0..4 {
            parts[seat][part] = relative(training_parts[seat][part], total);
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
        training_parts,
        reward,
        paper_reward,
        parts,
    }
}
