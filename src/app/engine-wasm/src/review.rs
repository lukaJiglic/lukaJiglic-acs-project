//! The review of a finished deal (spec 023, criteria 1 to 3): everything
//! about the deal, rebuilt from its record by the engine. Shown only after
//! the deal is over, so the hands and the hidden discards are in it.

use serde::Serialize;
use tarok_engine::record::Record;
use tarok_engine::{CardSet, Contract, Deal, Game, points};

use crate::table::{DealResult, USER, result_of};
use crate::view::{EventView, TrickView, UserView, cards};

/// Where the talon cards the declarer did not take went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TalonTo {
    /// To the opponents' pile.
    Opponents,
    /// Won by the declarer's side (the called king in the talon, or all
    /// twelve tricks; D133).
    Declarer,
    /// Klop: one card to each of the first six tricks.
    Tricks,
}

/// The review of one deal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DealReview {
    /// The result, as the table showed it.
    pub result: DealResult,
    pub dealer: u8,
    /// Each seat's twelve cards at the start of the deal.
    pub hands: [Vec<u8>; 4],
    /// The six talon cards in the order they lay.
    pub talon: Vec<u8>,
    /// The packet size of the contract: 3, 2 or 1; none without a pick.
    pub packet_size: Option<u8>,
    pub taken_packet: Option<u8>,
    /// All the declarer's discards, hidden ones included.
    pub discards: Vec<u8>,
    pub talon_to: TalonTo,
    pub called_king: Option<u8>,
    /// Every public event in order, as the table showed them.
    pub events: Vec<EventView>,
    /// Every trick, as the table showed them.
    pub tricks: Vec<TrickView>,
    /// The cards that count for each side at the end. Empty in klop.
    pub declarer_pile: Vec<u8>,
    pub opponents_pile: Vec<u8>,
    /// Klop only: each seat's points (its tricks and the talon cards given
    /// to them), counted as the engine counts.
    pub seat_points: Option<[u8; 4]>,
}

/// Why a review could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewError(pub String);

impl std::fmt::Display for ReviewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ReviewError {}

/// The review of the deal in `record` (criterion 1). A record that does
/// not replay gives an error and no partial review (criterion 3).
pub fn review(record: &str) -> Result<DealReview, ReviewError> {
    let rec = Record::from_json(record)
        .map_err(|e| ReviewError(format!("the record does not replay: {e}")))?;
    let game = rec
        .replay()
        .map_err(|e| ReviewError(format!("the record does not replay: {e}")))?;
    let seed: u64 = rec
        .seed
        .parse()
        .map_err(|_| ReviewError("the record's seed is not a number".into()))?;
    Ok(review_of(&game, seed))
}

/// The review of a finished `game` dealt from `seed`.
///
/// # Panics
///
/// If the deal is not over.
pub fn review_of(game: &Game, seed: u64) -> DealReview {
    let result = result_of(game, seed).expect("the deal is over");
    let public = game.public();
    let full = game.full();
    let start = Game::with_rules(
        &Deal::from_seed(seed),
        public.dealer(),
        public.radelci(),
        public.rules(),
    );
    let hands = start.full().hands().map(cards);
    let view = UserView::of(game, USER);
    let contract = public.contract();
    let klop = contract == Some(Contract::Klop);
    let high = contract.is_some_and(Contract::is_high);
    let talon_to = if klop {
        TalonTo::Tricks
    } else if !high && full.talon_rest_won() {
        TalonTo::Declarer
    } else {
        TalonTo::Opponents
    };
    let seat_points = klop.then(|| {
        let mut piles = [CardSet::EMPTY; 4];
        for (i, trick) in public.tricks().iter().enumerate() {
            let pile = &mut piles[trick.winner.index()];
            *pile = *pile | trick.cards.into_iter().collect();
            if let Some(gift) = public.klop_gift(i + 1) {
                pile.insert(gift);
            }
        }
        piles.map(points::count)
    });
    let (declarer_pile, opponents_pile) = if klop {
        (Vec::new(), Vec::new())
    } else {
        (cards(full.declarer_pile()), cards(full.opponents_pile()))
    };
    DealReview {
        result,
        dealer: public.dealer().index() as u8,
        hands,
        talon: full.talon().iter().map(|c| c.index()).collect(),
        packet_size: public.packet_size().map(|n| n as u8),
        taken_packet: public.taken_packet().map(|p| p.index() as u8),
        discards: cards(full.discards()),
        talon_to,
        called_king: public.called_king().map(|c| c.index()),
        events: view.events,
        tricks: view.tricks,
        declarer_pile,
        opponents_pile,
        seat_points,
    }
}

impl DealReview {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a review serialises")
    }
}
