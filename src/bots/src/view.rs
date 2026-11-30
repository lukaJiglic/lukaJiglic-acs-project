//! What a bot sees and what it answers (spec 011, "How a bot sees the
//! game").

use tarok_engine::game::{PrivateView, PublicView};
use tarok_engine::{Action, ActionSet, Seat};

/// Everything a bot may read at one of its decisions: the public view,
/// the private view of its own seat, and the legal set. The arena (the
/// referee) builds it; a bot never gets the game, the full view, the
/// cards of the deal or another seat's private view (criteria 4 and 5).
#[derive(Clone, Copy, Debug)]
pub struct BotView<'a> {
    public: PublicView<'a>,
    own: PrivateView<'a>,
    legal: ActionSet,
}

impl<'a> BotView<'a> {
    /// The view of the seat of `own`. `legal` must be the legal set of that
    /// seat's turn.
    pub fn new(public: PublicView<'a>, own: PrivateView<'a>, legal: ActionSet) -> BotView<'a> {
        BotView { public, own, legal }
    }

    /// What all four seats see.
    pub fn public(&self) -> PublicView<'a> {
        self.public
    }

    /// What only this seat sees: its hand, its own discards, whether it
    /// holds the called king, which sides it knows.
    pub fn own(&self) -> PrivateView<'a> {
        self.own
    }

    /// The legal actions, in rising slot order.
    pub fn legal(&self) -> ActionSet {
        self.legal
    }

    /// The seat to act.
    pub fn seat(&self) -> Seat {
        self.own.seat()
    }
}

/// A bot's answer: the action and, for the rule bot, the number of the
/// heuristic line that decided it (criterion 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub action: Action,
    pub line: Option<u8>,
}

/// A player of one seat for one deal. The arena makes a fresh bot for each
/// seat of each game; a bot keeps nothing from one deal to the next.
pub trait Bot {
    fn act(&mut self, view: &BotView<'_>) -> Choice;
}
