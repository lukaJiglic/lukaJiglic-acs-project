//! The JSON game record, version 2 (D59, narrowed by D120; spec 036).
//!
//! A record holds what is needed to play a deal again: the seed of the
//! cards, the dealer, the rules in force, and per decision the acting
//! seat, the legal slots and the chosen slot. Then the entries of the four
//! seats and their ten parts. It stores no observation: replaying the
//! record rebuilds every observation.
//!
//! ```json
//! {
//!   "record_version": 2,
//!   "encoding_version": 1,
//!   "engine_version": "0.7.0",
//!   "seed": "42",
//!   "dealer": 3,
//!   "radelci": [0, 0, 0, 0],
//!   "preset": "default",
//!   "toggles": {"S14": "a", "S15": "a", "S6": "b"},
//!   "decisions": [{"seat": 1, "legal": [0, 3, 4, 5, 6, 7], "chosen": 0}],
//!   "entries": [0, 0, 0, 0],
//!   "parts": [[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]
//! }
//! ```
//!
//! The seed is a decimal string, because a 64-bit number does not survive
//! JavaScript. Slots are those of `docs/encoding.md` section 5. The parts
//! are in the order of section 8: game, difference, trula, kralji, kralj
//! ultimo, pagat ultimo, valat, mondfang, klop, radelc. A field `agent` may
//! be added by whoever has a model (values, beliefs); the engine keeps it
//! and does not read it.
//!
//! The decisions of the round of announcements (spec 009) are in the list
//! like every other decision: the slots 77 to 88.
//!
//! `radelci` holds each seat's radelci at the start of the deal, by seat
//! index (spec 010, criterion 38). A record without it, written before
//! 0.4.0, is read with four zeros. `entries` are the paper entries; the
//! tenth part is the +70 of a cancelled radelc in training (D117 B).
//!
//! **The rules (spec 036, criterion 9).** `preset` is "default",
//! "pagat", "majority", "taroknet" or "custom". `toggles` holds every T0
//! toggle of [`Rules::TOGGLES`] with its letter, the switch S6 included. A
//! named preset must match its toggles, but pagat.com and Majority may hold
//! the switch off, as they did before spec 037. The replay plays under
//! these rules. A record of version 1 held the nine scoring toggles of the
//! Default; it reads as the Default. A record without S41 is from before
//! engine 0.7.0: the side wrote pagat ultimo, and the replay keeps that,
//! whatever preset it names (spec 041, criterion 5).
//!
//! **An entered deal (spec 029, criterion 14).** A deal from a real table
//! has no seed. Its record holds the cards in `entered`, with the seat that
//! entered it and the cards nobody at that seat has seen; those lie where the
//! stand-in deal had them and are not true. The seed is then "0" and is not
//! read. [`Record::deal`] gives the cards of either kind.
//!
//! **Another engine version (D135).** `engine_version` names the engine
//! that wrote the record. The rules can differ between versions, so a
//! record of another version may not replay. The replay does not refuse it
//! for the version alone: it keeps going as long as each chosen action is
//! legal here, and does not ask that the legal slots are the same. If a
//! decision is not legal, the deal does not end, or the entries differ,
//! the error names both versions ([`RecordError::OtherEngine`]).

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::action::Action;
use crate::card::Card;
use crate::cardset::CardSet;
use crate::deal::{Deal, Seat};
use crate::encode::{self, ENCODING_VERSION, N_SCORE_PARTS, PRESET, SCORING_TOGGLES};
use crate::game::{Game, Phase};
use crate::rules::{PagatUltimoWriter, Rules};

/// The version of this record format.
pub const RECORD_VERSION: u32 = 2;

/// The first version: the Default rules only (spec 006).
pub const RECORD_VERSION_1: u32 = 1;

/// One decision of a deal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    /// The seat that acted, 0 to 3.
    pub seat: u8,
    /// The slots that were legal, in rising order.
    pub legal: Vec<u16>,
    /// The slot that was taken.
    pub chosen: u16,
}

/// The cards of a deal that was entered by hand. Cards are card indices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entered {
    /// The seat whose player entered the deal.
    pub seat: u8,
    /// The twelve cards of each seat before the first bid, rising.
    pub hands: [Vec<u8>; 4],
    /// The talon in its order.
    pub talon: Vec<u8>,
    /// The cards that seat never saw: their places are not true.
    pub unseen: Vec<u8>,
}

/// The record of one finished deal. A field that is not listed here is
/// refused when a record is read; only `agent` may hold anything.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub record_version: u32,
    pub encoding_version: u32,
    /// The version of the engine crate that wrote the record.
    pub engine_version: String,
    /// The seed of the cards, as a decimal string: digits only, no sign, no
    /// leading zero, at most 2^64 - 1.
    ///
    /// Reading B12-8 (Batch 12, open): a string, because a 64-bit number
    /// does not survive JavaScript's numbers.
    pub seed: String,
    /// The seat that dealt, 0 to 3.
    pub dealer: u8,
    /// Each seat's radelci at the start of the deal, by seat index.
    #[serde(default)]
    pub radelci: [u8; 4],
    pub preset: String,
    /// The scoring toggles and their option letters.
    pub toggles: BTreeMap<String, String>,
    pub decisions: Vec<Decision>,
    /// The entry each seat wrote.
    pub entries: [i32; 4],
    /// The ten parts of each entry.
    pub parts: [[i32; N_SCORE_PARTS]; 4],
    /// The cards, if the deal was entered by hand and has no seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entered: Option<Entered>,
    /// Optional outputs of an agent. Not read by the engine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<serde_json::Value>,
}

/// Why a record was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordError {
    /// The text is not a record.
    Json(String),
    /// The record or encoding version is not the one this engine reads.
    Version {
        field: &'static str,
        found: u32,
        expected: u32,
    },
    /// The seed, the dealer, the preset or a toggle cannot be used.
    Header(String),
    /// The chosen slot of a decision is not a legal action there.
    Illegal { decision: usize, slot: u16 },
    /// A decision does not fit the deal: another seat was to act, or other
    /// slots were legal.
    Mismatch { decision: usize, what: &'static str },
    /// The deal is not over after the last decision.
    NotFinished,
    /// The replayed deal writes other entries than the record says.
    Entries { expected: [i32; 4], found: [i32; 4] },
    /// The record was written by another engine version and does not
    /// replay on this one (D135). `error` says where: a decision that is
    /// not legal here, a deal that does not end, or other entries.
    OtherEngine {
        /// The `engine_version` of the record.
        recorded: String,
        /// The version of this engine.
        running: String,
        error: Box<RecordError>,
    },
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordError::Json(why) => write!(f, "not a game record: {why}"),
            RecordError::Version {
                field,
                found,
                expected,
            } => {
                write!(f, "{field} is {found}; this engine reads {expected}")
            }
            RecordError::Header(why) => write!(f, "the record's header cannot be used: {why}"),
            RecordError::Illegal { decision, slot } => {
                write!(
                    f,
                    "decision {decision}: slot {slot} is not a legal action there"
                )
            }
            RecordError::Mismatch { decision, what } => {
                write!(f, "decision {decision}: {what}")
            }
            RecordError::NotFinished => write!(f, "the deal is not over after the last decision"),
            RecordError::Entries { expected, found } => write!(
                f,
                "the replayed deal writes {found:?} and not the recorded entries {expected:?}"
            ),
            RecordError::OtherEngine {
                recorded,
                running,
                error,
            } => write!(
                f,
                "the record was written by engine {recorded} and this is engine {running}; \
                 the rules may differ: {error}"
            ),
        }
    }
}

impl std::error::Error for RecordError {}

/// Every T0 toggle of `rules` with its letter (version 2).
fn toggles_of(rules: Rules) -> BTreeMap<String, String> {
    Rules::TOGGLES
        .iter()
        .map(|&id| {
            let letter = rules.letter(id).expect("a listed toggle");
            (id.to_string(), letter.to_string())
        })
        .collect()
}

/// The rules a record of version 2 names. Every toggle must be known, have
/// a known letter and be present; the preset must be a known name and, if
/// it is not "custom", match the toggles. One exception: pagat.com and
/// Majority with the switch off, as they were before spec 037.
fn rules_of(preset: &str, toggles: &BTreeMap<String, String>) -> Result<Rules, RecordError> {
    let mut rules = Rules::DEFAULT;
    for (name, letter) in toggles {
        let Some(letters) = Rules::letters(name) else {
            return Err(RecordError::Header(format!(
                "toggle {name} is not known to this engine"
            )));
        };
        let mut chars = letter.chars();
        let one = match (chars.next(), chars.next()) {
            (Some(one), None) if letters.contains(one) => one,
            _ => {
                return Err(RecordError::Header(format!(
                    "toggle {name} has no value \"{letter}\""
                )));
            }
        };
        rules = rules
            .with(name, one)
            .map_err(|error| RecordError::Header(error.to_string()))?;
    }
    // A record of before engine 0.7.0 has no S41: the side's rule.
    let before_s41 = !toggles.contains_key(PagatUltimoWriter::ID);
    if before_s41 {
        rules = rules.before_s41();
    }
    if let Some(name) = Rules::TOGGLES
        .iter()
        .find(|&&id| !toggles.contains_key(id) && id != PagatUltimoWriter::ID)
    {
        return Err(RecordError::Header(format!("toggle {name} is missing")));
    }
    if preset != "custom" {
        let Some(named) = Rules::preset(preset) else {
            return Err(RecordError::Header(format!(
                "preset \"{preset}\" is not one of default, pagat, majority, taroknet or custom"
            )));
        };
        // pagat.com and Majority had the switch off until spec 037: a record
        // of before holds their name with S6 b, and its toggles count.
        // A record without S41 names its preset as it was before that switch.
        let before_the_switch = |id: &str| {
            (id == "S6" && named.extra_contracts) || (id == PagatUltimoWriter::ID && before_s41)
        };
        if let Some(id) = Rules::TOGGLES
            .iter()
            .find(|&&id| named.letter(id) != rules.letter(id) && !before_the_switch(id))
        {
            return Err(RecordError::Header(format!(
                "preset \"{preset}\" does not match the toggles: {id} is \"{}\"",
                toggles[*id]
            )));
        }
    }
    Ok(rules)
}

/// The option letters of the scoring toggles of the Default: what a
/// record of version 1 must hold.
fn toggles() -> BTreeMap<String, String> {
    SCORING_TOGGLES
        .iter()
        .map(|&(name, option, _)| {
            let letter = char::from(b'a' + option as u8);
            (name.to_string(), letter.to_string())
        })
        .collect()
}

impl Record {
    /// The record of a finished deal that was dealt from `seed`. The
    /// dealer and the actions are taken from the game; the deal is played
    /// again from the seed to collect the legal slots, and must come out
    /// the same.
    pub fn of_game(seed: u64, game: &Game) -> Result<Record, RecordError> {
        Record::of_deal(seed, &Deal::from_seed(seed), game)
    }

    /// The record of a finished deal that `seat` entered by hand (spec 029):
    /// the cards are written out, with the ones the seat never saw.
    pub fn of_entered(
        deal: &Deal,
        seat: Seat,
        unseen: CardSet,
        game: &Game,
    ) -> Result<Record, RecordError> {
        let index = |c: Card| c.index();
        Ok(Record {
            entered: Some(Entered {
                seat: seat.index() as u8,
                hands: deal.hands().map(|h| h.iter().map(index).collect()),
                talon: deal.talon().map(index).to_vec(),
                unseen: unseen.iter().map(index).collect(),
            }),
            ..Record::of_deal(0, deal, game)?
        })
    }

    fn of_deal(seed: u64, deal: &Deal, game: &Game) -> Result<Record, RecordError> {
        if game.phase() != Phase::Over {
            return Err(RecordError::NotFinished);
        }
        // Any rules, the switch included (spec 036, criterion 9; the
        // refusal of spec 010 reading 10 is gone).
        let rules = game.public().rules();
        let dealer = game.public().dealer();
        let radelci = game.public().radelci();
        let mut replay = Game::with_rules(deal, dealer, radelci, rules);
        let mut decisions = Vec::new();
        for (index, action) in game.full().actions().enumerate() {
            let Some(seat) = replay.to_act() else {
                return Err(RecordError::Mismatch {
                    decision: index,
                    what: "the deal is already over",
                });
            };
            let legal = replay.legal_actions();
            let slot = action.slot() as u16;
            if replay.apply(action).is_err() {
                return Err(RecordError::Illegal {
                    decision: index,
                    slot,
                });
            }
            decisions.push(Decision {
                seat: seat.index() as u8,
                legal: legal.iter().map(|legal| legal.slot() as u16).collect(),
                chosen: slot,
            });
        }
        if replay != *game {
            return Err(RecordError::Mismatch {
                decision: decisions.len(),
                what: "the deal of this seed is not the game that was played",
            });
        }
        let score = game.score().ok_or(RecordError::NotFinished)?;
        let rewards = encode::rewards(&score);
        Ok(Record {
            record_version: RECORD_VERSION,
            encoding_version: ENCODING_VERSION,
            engine_version: crate::VERSION.to_string(),
            seed: seed.to_string(),
            dealer: dealer.index() as u8,
            radelci,
            preset: rules.preset_name().to_string(),
            toggles: toggles_of(rules),
            decisions,
            entries: rewards.entries,
            parts: rewards.entry_parts,
            entered: None,
            agent: None,
        })
    }

    /// Plays the record again. Every decision must fit: the seat, the legal
    /// slots, a legal chosen slot. At the end the deal must be over and
    /// write the recorded entries. The error names the first decision that
    /// does not fit, counted from 0.
    ///
    /// A record of another engine version (D135) is played too. Its legal
    /// slots are not compared, only the seat and the chosen slot. If it
    /// does not replay, the error is [`RecordError::OtherEngine`] with both
    /// versions and the fault inside.
    pub fn replay(&self) -> Result<Game, RecordError> {
        if self.record_version != RECORD_VERSION && self.record_version != RECORD_VERSION_1 {
            return Err(RecordError::Version {
                field: "record_version",
                found: self.record_version,
                expected: RECORD_VERSION,
            });
        }
        for (field, found, expected) in
            [("encoding_version", self.encoding_version, ENCODING_VERSION)]
        {
            if found != expected {
                return Err(RecordError::Version {
                    field,
                    found,
                    expected,
                });
            }
        }
        let deal = self.deal()?;
        let dealer = Seat::new(self.dealer)
            .ok_or_else(|| RecordError::Header(format!("dealer {} is not a seat", self.dealer)))?;
        let rules = if self.record_version == RECORD_VERSION_1 {
            self.check_version_1()?;
            Rules::DEFAULT.before_s41()
        } else {
            rules_of(&self.preset, &self.toggles)?
        };

        let same_engine = self.engine_version == crate::VERSION;
        self.replay_decisions(&deal, dealer, same_engine, rules)
            .map_err(|error| {
                if same_engine {
                    error
                } else {
                    RecordError::OtherEngine {
                        recorded: self.engine_version.clone(),
                        running: crate::VERSION.to_string(),
                        error: Box::new(error),
                    }
                }
            })
    }

    /// The cards of the deal: those of the seed, or the entered ones.
    pub fn deal(&self) -> Result<Deal, RecordError> {
        // One written form only: what `of_game` writes. "+42" and "042"
        // would parse, and two texts would then name one deal.
        let seed = self
            .seed
            .parse::<u64>()
            .ok()
            .filter(|seed| seed.to_string() == self.seed)
            .ok_or_else(|| {
                RecordError::Header(format!(
                    "the seed \"{}\" is not a number from 0 to 2^64 - 1 in plain decimal digits",
                    self.seed
                ))
            })?;
        let Some(entered) = &self.entered else {
            return Ok(Deal::from_seed(seed));
        };
        let bad = || RecordError::Header("the entered cards are not a whole deal".to_string());
        if seed != 0 || Seat::new(entered.seat).is_none() {
            return Err(RecordError::Header(
                "an entered deal has the seed \"0\" and names its seat".to_string(),
            ));
        }
        let set = |cards: &[u8]| -> Option<CardSet> {
            let set: CardSet = cards
                .iter()
                .map(|&c| Card::from_index(c))
                .collect::<Option<Vec<Card>>>()?
                .into_iter()
                .collect();
            (set.len() as usize == cards.len()).then_some(set)
        };
        let mut hands = [CardSet::EMPTY; 4];
        for (hand, cards) in hands.iter_mut().zip(&entered.hands) {
            *hand = set(cards).ok_or_else(bad)?;
        }
        set(&entered.unseen).ok_or_else(bad)?;
        let talon: Vec<Card> = entered
            .talon
            .iter()
            .filter_map(|&c| Card::from_index(c))
            .collect();
        let talon: [Card; 6] = talon.try_into().map_err(|_| bad())?;
        Deal::new(hands, talon).map_err(|_| bad())
    }

    /// A record of version 1 holds the Default: the preset "default" and
    /// its nine scoring toggles.
    fn check_version_1(&self) -> Result<(), RecordError> {
        if self.preset != PRESET {
            return Err(RecordError::Header(format!(
                "preset \"{}\"; a record of version 1 plays \"{PRESET}\"",
                self.preset
            )));
        }
        // A record made under other toggles would replay to other
        // entries, so it is refused here, with the toggle named.
        let in_force = toggles();
        for (name, option) in &in_force {
            match self.toggles.get(name) {
                Some(found) if found == option => {}
                Some(found) => {
                    return Err(RecordError::Header(format!(
                        "toggle {name} is \"{found}\"; this engine plays \"{option}\""
                    )));
                }
                None => {
                    return Err(RecordError::Header(format!("toggle {name} is missing")));
                }
            }
        }
        if let Some(name) = self
            .toggles
            .keys()
            .find(|name| !in_force.contains_key(*name))
        {
            return Err(RecordError::Header(format!(
                "toggle {name} is not in a record of version 1"
            )));
        }
        Ok(())
    }

    /// The decisions played on `deal` under `rules`, and the
    /// entries compared. `strict` also compares the legal slots of every
    /// decision.
    fn replay_decisions(
        &self,
        deal: &Deal,
        dealer: Seat,
        strict: bool,
        rules: Rules,
    ) -> Result<Game, RecordError> {
        let mut game = Game::with_rules(deal, dealer, self.radelci, rules);
        for (index, decision) in self.decisions.iter().enumerate() {
            let Some(seat) = game.to_act() else {
                return Err(RecordError::Mismatch {
                    decision: index,
                    what: "the deal is already over",
                });
            };
            if usize::from(decision.seat) != seat.index() {
                return Err(RecordError::Mismatch {
                    decision: index,
                    what: "another seat is to act",
                });
            }
            let legal = game.legal_actions();
            let action = Action::from_slot(usize::from(decision.chosen))
                .filter(|&action| legal.contains(action))
                .ok_or(RecordError::Illegal {
                    decision: index,
                    slot: decision.chosen,
                })?;
            let slots: Vec<u16> = legal.iter().map(|legal| legal.slot() as u16).collect();
            if strict && decision.legal != slots {
                return Err(RecordError::Mismatch {
                    decision: index,
                    what: "the legal slots differ",
                });
            }
            if game.apply(action).is_err() {
                return Err(RecordError::Illegal {
                    decision: index,
                    slot: decision.chosen,
                });
            }
        }
        let score = game.score().ok_or(RecordError::NotFinished)?;
        let rewards = encode::rewards(&score);
        if rewards.entries != self.entries || rewards.entry_parts != self.parts {
            return Err(RecordError::Entries {
                expected: self.entries,
                found: rewards.entries,
            });
        }
        Ok(game)
    }

    /// The record as JSON on one line.
    pub fn to_json(&self) -> String {
        compact(self)
    }

    /// The record as JSON laid out for reading: one header field per line
    /// and one decision per line. It ends with a line break.
    pub fn to_json_pretty(&self) -> String {
        let mut text = String::from("{\n");
        text += &format!("  \"record_version\": {},\n", self.record_version);
        text += &format!("  \"encoding_version\": {},\n", self.encoding_version);
        text += &format!("  \"engine_version\": {},\n", compact(&self.engine_version));
        text += &format!("  \"seed\": {},\n", compact(&self.seed));
        text += &format!("  \"dealer\": {},\n", self.dealer);
        text += &format!("  \"radelci\": {},\n", compact(&self.radelci));
        text += &format!("  \"preset\": {},\n", compact(&self.preset));
        text += &format!("  \"toggles\": {},\n", compact(&self.toggles));
        text += "  \"decisions\": [\n";
        for (index, decision) in self.decisions.iter().enumerate() {
            let comma = if index + 1 < self.decisions.len() {
                ","
            } else {
                ""
            };
            text += &format!("    {}{comma}\n", compact(decision));
        }
        text += "  ],\n";
        text += &format!("  \"entries\": {},\n", compact(&self.entries));
        text += "  \"parts\": [\n";
        for (index, row) in self.parts.iter().enumerate() {
            let comma = if index + 1 < self.parts.len() {
                ","
            } else {
                ""
            };
            text += &format!("    {}{comma}\n", compact(row));
        }
        text += "  ]";
        if let Some(entered) = &self.entered {
            text += &format!(",\n  \"entered\": {}", compact(entered));
        }
        if let Some(agent) = &self.agent {
            text += &format!(",\n  \"agent\": {}", compact(agent));
        }
        text += "\n}\n";
        text
    }

    /// Reads a record from JSON, in either layout. It is not replayed; call
    /// [`Record::replay`] to check it.
    pub fn from_json(text: &str) -> Result<Record, RecordError> {
        serde_json::from_str(text).map_err(|error| RecordError::Json(error.to_string()))
    }
}

/// One value as JSON on one line.
fn compact<T: Serialize + ?Sized>(value: &T) -> String {
    // The values of a record are strings, numbers, arrays and maps with
    // string keys: writing them cannot fail.
    serde_json::to_string(value).unwrap_or_default()
}
