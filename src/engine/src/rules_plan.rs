//! The rules plan of the training environment (spec 036 part 2, criterion
//! 11; reading 1).
//!
//! A table's run of 24 deals is its session: its rules are drawn at the
//! start of the run from `(base_seed, table, run)`, so a resumed run draws
//! the same rules without new state. With probability `default_share` a
//! run is exactly the Default. Otherwise each listed scoring toggle is
//! drawn uniformly over its values, and each listed play-changing toggle
//! takes its other value with probability `play_share`, on its own. A
//! toggle not listed keeps its Default value.
//!
//! The switch (S6: odprti berač and barvni valat) is never listed. Spec 037
//! part 1 (criterion 1, reading 1) draws it in the non-Default runs with
//! probability `switch_share`, after the toggles and on the same stream, so
//! a share of 0 draws exactly the rules of before.

use std::fmt;

use crate::rules::{Rules, RulesError};

/// The nine scoring toggles (G1, D47), in the order of the text form.
pub const SCORING_TOGGLES: [&str; 9] = [
    "S15", "S22", "S25", "S26", "S28", "S29", "S31", "S32", "S33",
];

/// The three play-changing toggles.
pub const PLAY_TOGGLES: [&str; 3] = ["S14", "S18", "S40"];

/// Why a plan was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum PlanError {
    /// A share is not a number from 0 to 1.
    Share { name: &'static str, value: f64 },
    /// A toggle id is unknown.
    Rules(RulesError),
    /// The switch is drawn by `switch_share`, not listed as a toggle.
    Switch,
    /// A toggle is listed twice.
    Twice(String),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::Share { name, value } => {
                write!(f, "{name} must be a number from 0 to 1, got {value}")
            }
            PlanError::Rules(error) => error.fmt(f),
            PlanError::Switch => {
                write!(
                    f,
                    "the switch S6 is not listed as a toggle: it is drawn by switch_share"
                )
            }
            PlanError::Twice(id) => write!(f, "rule toggle {id} is listed twice"),
        }
    }
}

impl std::error::Error for PlanError {}

/// How a table's rules are drawn for each run. `Copy`, so every table can
/// read it on any thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RulesPlan {
    default_share: f64,
    play_share: f64,
    /// The chance of the switch in a non-Default run (spec 037).
    switch_share: f64,
    /// Bit `i` set: toggle `Rules::TOGGLES[i]` is drawn.
    drawn: u16,
}

// The shares are checked to be finite numbers, so equality is an
// equivalence.
impl Eq for RulesPlan {}

/// SplitMix64's step: the stream of numbers of one run's draw.
#[cfg(feature = "vecenv")]
struct Stream(u64);

#[cfg(feature = "vecenv")]
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in [0, 1) from the top 53 bits.
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

impl RulesPlan {
    /// The Default for every run: the environment as before spec 036.
    pub const DEFAULT: RulesPlan = RulesPlan {
        default_share: 1.0,
        play_share: 0.0,
        switch_share: 0.0,
        drawn: 0,
    };

    /// A plan, checked. `toggles` lists the toggle ids drawn, in any order.
    pub fn new(
        default_share: f64,
        play_share: f64,
        toggles: &[&str],
    ) -> Result<RulesPlan, PlanError> {
        for (name, value) in [("default_share", default_share), ("play_share", play_share)] {
            if !(0.0..=1.0).contains(&value) {
                return Err(PlanError::Share { name, value });
            }
        }
        let mut drawn = 0u16;
        for &id in toggles {
            let Some(index) = Rules::TOGGLES.iter().position(|&known| known == id) else {
                return Err(PlanError::Rules(RulesError::UnknownToggle(id.to_string())));
            };
            if id == "S6" {
                return Err(PlanError::Switch);
            }
            if drawn & (1 << index) != 0 {
                return Err(PlanError::Twice(id.to_string()));
            }
            drawn |= 1 << index;
        }
        Ok(RulesPlan {
            default_share,
            play_share,
            switch_share: 0.0,
            drawn,
        })
    }

    /// The same plan with the switch drawn in a non-Default run with
    /// probability `switch_share` (spec 037, reading 1).
    pub fn with_switch_share(self, switch_share: f64) -> Result<RulesPlan, PlanError> {
        if !(0.0..=1.0).contains(&switch_share) {
            return Err(PlanError::Share {
                name: "switch_share",
                value: switch_share,
            });
        }
        Ok(RulesPlan {
            switch_share,
            ..self
        })
    }

    pub fn switch_share(&self) -> f64 {
        self.switch_share
    }

    pub fn default_share(&self) -> f64 {
        self.default_share
    }

    pub fn play_share(&self) -> f64 {
        self.play_share
    }

    /// The toggles drawn, in the order of the text form.
    pub fn toggles(&self) -> Vec<&'static str> {
        Rules::TOGGLES
            .iter()
            .enumerate()
            .filter(|(index, _)| self.drawn & (1 << index) != 0)
            .map(|(_, &id)| id)
            .collect()
    }

    /// True when every run is exactly the Default.
    pub fn is_default(&self) -> bool {
        self.default_share >= 1.0 || (self.drawn == 0 && self.switch_share <= 0.0)
    }

    /// The rules of run `run` at table `table` of an environment with this
    /// base seed. Behind the feature "vecenv": the seed is the environment's.
    #[cfg(feature = "vecenv")]
    pub fn draw(&self, base_seed: u64, table: u64, run: u64) -> Rules {
        if self.is_default() {
            return Rules::DEFAULT;
        }
        // Its own stream: the deal seeds are not touched.
        let mut stream = Stream(
            crate::vecenv::deal_seed(base_seed, table, run, u64::MAX) ^ 0x5275_6C65_7350_6C61,
        );
        if stream.unit() < self.default_share {
            return Rules::DEFAULT;
        }
        let mut rules = Rules::DEFAULT;
        for id in self.toggles() {
            let letters = Rules::letters(id).expect("a known toggle");
            let letter = if SCORING_TOGGLES.contains(&id) {
                let pick = (stream.next() % letters.len() as u64) as usize;
                letters.chars().nth(pick).expect("a letter of the toggle")
            } else {
                let default = Rules::DEFAULT.letter(id).expect("a known toggle");
                let other = letters
                    .chars()
                    .find(|&letter| letter != default)
                    .expect("a play toggle has two values");
                if stream.unit() < self.play_share {
                    other
                } else {
                    default
                }
            };
            rules = rules.with(id, letter).expect("a letter of the toggle");
        }
        // Last, so a share of 0 leaves the stream and the rules of before.
        if self.switch_share > 0.0 && stream.unit() < self.switch_share {
            rules = rules.with("S6", 'a').expect("the switch's letter");
        }
        rules
    }
}

impl Default for RulesPlan {
    fn default() -> RulesPlan {
        RulesPlan::DEFAULT
    }
}
