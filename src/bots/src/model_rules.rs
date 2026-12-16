//! What a network was trained on, and what it reads (spec 036, readings 14
//! and 16; criterion 18).
//!
//! A weight file holds two value lists in its metadata, written by the
//! export (spec 036, criterion 15), in the text form `S6=b,S14=ab,...`:
//!
//! - `trained_rules`: the rule values the run's plan could draw;
//! - `measured_rules`: the play-changing values and the switch that passed
//!   criterion 31.
//!
//! A list without S41 is from before engine 0.7.0: the network learnt with
//! the side's pagat ultimo (S41 a, spec 041).
//!
//! A file without them (every model before spec 036) holds the Default
//! of that time only. A bot feeds a value outside `trained_rules` as its Default input
//! ([`ModelRules::seen`]); the legal actions and the score still follow the
//! rules in force. A network never takes slot 10 or 89 unless its
//! `trained_rules` holds the switch ([`ModelRules::takes_switch`]).

use std::collections::BTreeMap;
use std::fmt;

use tarok_engine::encode::{rule_features, rule_slots};
use tarok_engine::rules::PagatUltimoWriter;
use tarok_engine::{ActionSet, Rules};

/// The metadata keys of the two lists.
pub const TRAINED_KEY: &str = "trained_rules";
pub const MEASURED_KEY: &str = "measured_rules";

/// The slots a network takes only with the switch trained: the bid of
/// odprti berač (10) and the raise to barvni valat (89).
pub const SWITCH_SLOTS: [usize; 2] = [10, 89];

/// A set of letters for each T0 toggle, in [`Rules::TOGGLES`] order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RuleValues {
    /// Bit i: the letter `'a' + i`.
    letters: [u8; Rules::TOGGLES.len()],
}

/// The bit of a letter `a` to `h`; 0 for any other character.
fn bit(letter: char) -> u8 {
    if ('a'..='h').contains(&letter) {
        1 << (letter as u8 - b'a')
    } else {
        0
    }
}

fn position(id: &str) -> Option<usize> {
    Rules::TOGGLES.iter().position(|&t| t == id)
}

impl RuleValues {
    /// What a file without a list was trained on: each toggle's Default
    /// letter, and the side's pagat ultimo.
    pub fn default_only() -> RuleValues {
        RuleValues::of(Rules::DEFAULT.before_s41())
    }

    /// The values of one rule set: one letter per toggle.
    pub fn of(rules: Rules) -> RuleValues {
        let mut letters = [0u8; Rules::TOGGLES.len()];
        for (i, id) in Rules::TOGGLES.iter().enumerate() {
            letters[i] = bit(rules.letter(id).expect("a listed toggle"));
        }
        RuleValues { letters }
    }

    /// Does the list hold `letter` of toggle `id`?
    pub fn contains(&self, id: &str, letter: char) -> bool {
        position(id).is_some_and(|i| self.letters[i] & bit(letter) != 0)
    }

    /// The letters of toggle `id`, in letter order.
    pub fn letters(&self, id: &str) -> String {
        let Some(i) = position(id) else {
            return String::new();
        };
        (0..8u8)
            .filter(|b| self.letters[i] & (1 << b) != 0)
            .map(|b| (b'a' + b) as char)
            .collect()
    }

    /// Reads the text form `S6=b,S14=ab,...`. Every toggle must be listed
    /// once, with at least one of its letters (as the export writes it);
    /// only S41 may be missing, and is then the side's rule.
    pub fn parse(text: &str) -> Result<RuleValues, String> {
        let mut letters = [0u8; Rules::TOGGLES.len()];
        for item in text.split(',') {
            let item = item.trim();
            let Some((id, values)) = item.split_once('=') else {
                return Err(format!("cannot read the rule item \"{item}\""));
            };
            let (id, values) = (id.trim(), values.trim());
            let (Some(i), Some(known)) = (position(id), Rules::letters(id)) else {
                return Err(format!("unknown rule toggle \"{id}\""));
            };
            if letters[i] != 0 {
                return Err(format!("rule toggle {id} is listed twice"));
            }
            if values.is_empty() || values.chars().any(|c| !known.contains(c)) {
                return Err(format!("rule toggle {id} has no value \"{values}\""));
            }
            letters[i] = values.chars().map(bit).fold(0, |a, b| a | b);
        }
        if let Some(i) = position(PagatUltimoWriter::ID)
            && letters[i] == 0
        {
            letters[i] = bit(PagatUltimoWriter::Side.letter());
        }
        if let Some(i) = letters.iter().position(|&l| l == 0) {
            return Err(format!("the rule list has no {}", Rules::TOGGLES[i]));
        }
        Ok(RuleValues { letters })
    }
}

impl fmt::Display for RuleValues {
    /// Every toggle, `ID=letters`, in [`Rules::TOGGLES`] order: the text
    /// form the export writes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, id) in Rules::TOGGLES.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            write!(f, "{id}={}", self.letters(id))?;
        }
        Ok(())
    }
}

/// The two lists of a weight file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelRules {
    pub trained: RuleValues,
    pub measured: RuleValues,
}

impl Default for ModelRules {
    fn default() -> ModelRules {
        ModelRules {
            trained: RuleValues::default_only(),
            measured: RuleValues::default_only(),
        }
    }
}

impl ModelRules {
    /// The lists of a weight file's metadata; the Default where a list is
    /// missing. A list that cannot be read is an error naming its key.
    pub fn from_metadata(metadata: &BTreeMap<String, String>) -> Result<ModelRules, String> {
        let read = |key: &str| match metadata.get(key) {
            None => Ok(RuleValues::default_only()),
            Some(text) => RuleValues::parse(text).map_err(|e| format!("metadata {key}: {e}")),
        };
        Ok(ModelRules {
            trained: read(TRAINED_KEY)?,
            measured: read(MEASURED_KEY)?,
        })
    }

    /// The rules the network reads under `rules` (reading 14): each value
    /// outside `trained` is replaced by its Default value.
    pub fn seen(&self, rules: Rules) -> Rules {
        let mut seen = rules;
        for id in Rules::TOGGLES {
            let letter = rules.letter(id).expect("a listed toggle");
            if !self.trained.contains(id, letter) {
                let default = Rules::DEFAULT.letter(id).expect("a listed toggle");
                seen = seen.with(id, default).expect("the Default letter");
            }
        }
        seen
    }

    /// Does the network take slots 10 and 89 (reading 16)? Only when its
    /// `trained_rules` holds the switch on.
    pub fn takes_switch(&self) -> bool {
        self.trained.contains("S6", 'a')
    }

    /// The legal set the network may choose from: without slots 10 and 89
    /// unless it takes the switch. A set of those slots alone is kept (the
    /// engine always offers another action there; this is a guard).
    pub fn choosable(&self, legal: ActionSet) -> ActionSet {
        if self.takes_switch() {
            return legal;
        }
        let kept: ActionSet = legal
            .iter()
            .filter(|a| !SWITCH_SLOTS.contains(&a.slot()))
            .collect();
        if kept.is_empty() { legal } else { kept }
    }
}

/// Writes the rule inputs (G1 and the four G2 slots) of `rules` into a
/// state vector, over what was there.
pub fn write_rule_inputs(rules: Rules, state: &mut [f32]) {
    for (_, _, feature) in rule_slots() {
        state[feature] = 0.0;
    }
    for feature in rule_features(rules) {
        state[feature] = 1.0;
    }
}
