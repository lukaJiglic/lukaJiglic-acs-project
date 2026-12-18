//! A set contract: klop and berač, which the network does not bid itself
//! (spec 042, reading 6 and D338).
//!
//! In klop the three seats after forehand pass and forehand names klop.
//! In berač one seat is dealt a berač hand and bids berač, and the others
//! pass. Everything else is the player's own.

use tarok_engine::{Action, Card, CardSet, Contract, Deal, Phase, Seat, shuffled_deck};

use crate::rule_v0::is_berac_hand;
use crate::view::BotView;

/// How the contract of a deal comes about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetContract {
    /// The seats bid themselves.
    Natural,
    Klop,
    /// This seat declares berač, with a hand made for it ([`berac_hands`]).
    Berac(Seat),
}

impl SetContract {
    /// The byte of the label file: 0 natural, 1 klop, 2 to 5 berač by seat
    /// 0 to 3.
    pub fn code(self) -> u8 {
        match self {
            SetContract::Natural => 0,
            SetContract::Klop => 1,
            SetContract::Berac(seat) => 2 + seat.index() as u8,
        }
    }

    pub fn from_code(code: u8) -> Option<SetContract> {
        match code {
            0 => Some(SetContract::Natural),
            1 => Some(SetContract::Klop),
            _ => Seat::new(code - 2).map(SetContract::Berac),
        }
    }

    /// The deal of `seed` under this contract.
    pub fn deal(self, seed: u64) -> Deal {
        match self {
            SetContract::Berac(declarer) => berac_hands(seed, declarer),
            _ => Deal::from_seed(seed),
        }
    }

    /// The bid that brings the contract about; `None` where the seat
    /// decides itself.
    pub fn bid(self, view: &BotView<'_>) -> Option<Action> {
        if !matches!(
            view.public().phase(),
            Phase::Bidding | Phase::ContractChoice
        ) {
            return None;
        }
        let named = match self {
            SetContract::Natural => return None,
            SetContract::Klop => Some(Action::Bid(Contract::Klop)),
            SetContract::Berac(seat) => {
                (seat == view.seat()).then_some(Action::Bid(Contract::Berac))
            }
        };
        let legal = view.legal();
        Some(match named {
            Some(bid) if legal.contains(bid) => bid,
            _ if legal.contains(Action::Pass) => Action::Pass,
            _ => legal.iter().next().expect("a legal action"),
        })
    }
}

/// The deal of `seed`, dealt so that `declarer` gets a berač hand by
/// `rule-v0`'s line 2 ([`is_berac_hand`]): the first twelve cards of the
/// shuffled deck that fit it. The rest go to the other seats and the talon
/// in deck order. Such a hand comes to about one deal in ten thousand, so
/// it is made, not waited for.
pub fn berac_hands(seed: u64, declarer: Seat) -> Deal {
    let mut own = CardSet::EMPTY;
    let mut rest = Vec::with_capacity(42);
    for card in shuffled_deck(seed) {
        // The rule is closed under taking cards away, so a hand that can
        // still grow into a berač hand is one that fits it so far.
        let with = own.union(CardSet::single(card));
        if own.len() < 12 && is_berac_hand(with) {
            own = with;
        } else {
            rest.push(card);
        }
    }
    let mut hands = [CardSet::EMPTY; 4];
    hands[declarer.index()] = own;
    let mut cards = rest.into_iter();
    for seat in Seat::ALL.into_iter().filter(|&s| s != declarer) {
        for card in cards.by_ref().take(12) {
            hands[seat.index()].insert(card);
        }
    }
    let talon: Vec<Card> = cards.collect();
    let talon = [talon[0], talon[1], talon[2], talon[3], talon[4], talon[5]];
    Deal::new(hands, talon).expect("a whole deal")
}
