//! `tarok-bots`: fixed opponents and a fair way to measure against them
//! (spec 011).
//!
//! - [`OneDecision`]: the network's answer at one decision (spec 025).
//! - [`attribution`]: which cards of the hand a choice depends on, and the
//!   counterfactual, from changed hands (spec 027).
//! - [`play_choice`]: the agent's card: the network proposes, redrawn
//!   hands decide (spec 040).
//! - [`likely_hands`]: the draws that fit the network's guess (spec 044).
//! - [`RandomBot`]: `random` and `silent-random`.
//! - [`RuleBot`]: the rule bot v0, the numbered heuristics of spec 011.
//! - [`SearchBot`]: the playout bot of spec 033 (D251): `rule-v0`
//!   playouts on redrawn deals, at a fixed [`Budget`] per decision.
//! - [`arena`] (feature `arena`): seeded deals in the eight seatings of
//!   D25, compared by half the paired difference (D158).
//!
//! A bot sees a [`BotView`] only: the public view, its own seat's private
//! view and the legal set.

pub mod attribution;
pub mod bid_labels;
pub mod exact_draws;
pub mod finisher;
pub mod labels;
pub mod light;
pub mod likely_hands;
pub mod model_rules;
pub mod net;
pub mod one_decision;
pub mod play_choice;
pub mod random;
pub mod redraw;
pub mod rule_v0;
pub mod search;
pub mod set_contract;
pub mod stand_in;
pub mod view;

#[cfg(feature = "arena")]
pub mod arena;
#[cfg(feature = "arena")]
pub mod belief_deals;
#[cfg(feature = "arena")]
pub mod contract_prize;
#[cfg(feature = "arena")]
pub mod decision_loss;
#[cfg(feature = "arena")]
pub mod eval_tables;
#[cfg(feature = "arena")]
pub mod guess_judge;
#[cfg(feature = "arena")]
pub mod lessons;
#[cfg(feature = "arena")]
pub mod new_action_value;
#[cfg(feature = "arena")]
pub mod one_step;
#[cfg(feature = "arena")]
pub mod open_value;
#[cfg(feature = "arena")]
pub mod rule_probe;
#[cfg(feature = "arena")]
pub mod side_table;
#[cfg(feature = "arena")]
pub mod team_cost;
#[cfg(feature = "arena")]
pub mod team_play;
#[cfg(feature = "arena")]
pub mod test_hands;
#[cfg(feature = "arena")]
pub mod user_games;

pub use model_rules::{ModelRules, RuleValues};
pub use net::{Model, NetBot, NetMaker, SeatAgent};
pub use one_decision::{OneDecision, possible_partners};
pub use play_choice::{Decider, PlayChoice, agent_ahead, agent_card, agent_choice, choose_card};
pub use random::{Key, Letter, RandomBot};
pub use rule_v0::RuleBot;
pub use search::{Budget, SearchBot, SearchMaker};
pub use view::{Bot, BotView, Choice};

/// The version of this crate, written into the arena's summary files.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The bots by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BotKind {
    Random,
    SilentRandom,
    RuleV0,
}

impl BotKind {
    pub const ALL: [BotKind; 3] = [BotKind::Random, BotKind::SilentRandom, BotKind::RuleV0];

    pub const fn name(self) -> &'static str {
        match self {
            BotKind::Random => "random",
            BotKind::SilentRandom => "silent-random",
            BotKind::RuleV0 => "rule-v0",
        }
    }

    pub fn from_name(name: &str) -> Option<BotKind> {
        BotKind::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// A fresh bot for one seat of one game.
    pub fn make(self, key: Key) -> Box<dyn Bot> {
        match self {
            BotKind::Random => Box::new(RandomBot::new(key)),
            BotKind::SilentRandom => Box::new(RandomBot::silent(key)),
            BotKind::RuleV0 => Box::new(RuleBot::new()),
        }
    }
}
