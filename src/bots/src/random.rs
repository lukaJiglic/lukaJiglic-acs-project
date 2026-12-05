//! The random bots (spec 011, "The bots"): `random` and `silent-random`.

use tarok_engine::{Action, Phase};

use crate::view::{Bot, BotView, Choice};

/// Which of the two bots of a tournament a seat plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Letter {
    A,
    B,
}

impl Letter {
    pub const fn index(self) -> usize {
        match self {
            Letter::A => 0,
            Letter::B => 1,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Letter::A => "A",
            Letter::B => "B",
        }
    }
}

/// The key of a random bot's stream: the arena's seed, the deal number,
/// the seat and the letter of the bot. The seating is not in the key, so
/// a random bot in seat k draws the same numbers in every seating where
/// it sits in seat k (spec 011, reading 7; criterion 9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub seed: u64,
    pub deal: u64,
    pub seat: u8,
    pub letter: Letter,
}

/// SplitMix64's output function: a fixed mixing of 64 bits.
pub(crate) const fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Key {
    /// The 64-bit stream number of the key. The four parts are mixed in
    /// one after the other, each with its own constant.
    pub const fn stream(self) -> u64 {
        self.stream_with_letter(self.letter.index() as u64)
    }

    /// The stream with another letter index in place of the key's: 0 and 1
    /// are A and B; the net bot uses 2 and 3 (spec 022, criterion 4).
    pub const fn stream_with_letter(self, letter: u64) -> u64 {
        let mut h = mix(self.seed ^ 0x5EED_0011_0000_0001);
        h = mix(h ^ self.deal.wrapping_add(0x0DEA_1000_0000_0002));
        h = mix(h ^ (self.seat as u64).wrapping_add(0x5EA7_0000_0000_0003));
        mix(h ^ letter.wrapping_add(0x1E77_E400_0000_0004))
    }
}

/// A random bot: every legal action with the same chance. `silent` says
/// "done" at every turn of the round of announcements; it still draws its
/// number there, so outside the round it plays as `random` with the same
/// key (criterion 10).
#[derive(Clone, Debug)]
pub struct RandomBot {
    stream: u64,
    silent: bool,
    decisions: u64,
}

impl RandomBot {
    /// `random`.
    pub fn new(key: Key) -> RandomBot {
        RandomBot {
            stream: key.stream(),
            silent: false,
            decisions: 0,
        }
    }

    /// `silent-random`.
    pub fn silent(key: Key) -> RandomBot {
        RandomBot {
            silent: true,
            ..RandomBot::new(key)
        }
    }

    /// The position, in `0..k`, drawn for decision `n` of the seat. Exactly
    /// uniform: Lemire's multiply-and-shift with rejection; a rejected draw
    /// takes the next number of the same decision.
    pub fn draw(&self, n: u64, k: u32) -> u32 {
        assert!(k > 0, "no legal action");
        let k = u64::from(k);
        let threshold = k.wrapping_neg() % k;
        let base = mix(self.stream ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut attempt = 0u64;
        loop {
            let x = mix(base ^ attempt);
            let m = u128::from(x) * u128::from(k);
            if (m as u64) >= threshold {
                return (m >> 64) as u32;
            }
            attempt += 1;
        }
    }
}

impl Bot for RandomBot {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let legal = view.legal();
        let position = self.draw(self.decisions, legal.len());
        self.decisions += 1;
        let action = if self.silent && view.public().phase() == Phase::Announcements {
            Action::Done
        } else {
            legal
                .nth(position)
                .expect("a drawn position is in the legal set")
        };
        Choice { action, line: None }
    }
}
