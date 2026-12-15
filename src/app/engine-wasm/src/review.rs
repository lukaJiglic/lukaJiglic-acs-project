//! The review of a finished deal (spec 023, criteria 1 to 3): everything
//! about the deal, rebuilt from its record by the engine. Shown only after
//! the deal is over, so the hands and the hidden discards are in it.

use serde::Serialize;
use tarok_engine::record::Record;
use tarok_engine::{Action, CardSet, Contract, Deal, Game, points};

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
    /// The index in the record of the decision behind each row.
    pub decisions: RowDecisions,
}

/// The record's decision index of every row of the review (spec 025,
/// criterion 8). "Zakaj?" asks `explainRecord` with it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct RowDecisions {
    /// Beside `events`. None for what no seat decided: the start, a talon
    /// card turned up, the klop that the auction ends in, the hand laid open.
    pub events: Vec<Option<u32>>,
    /// Beside `discards`.
    pub discards: Vec<u32>,
    /// Beside `tricks`: the four cards in the order of play.
    pub tricks: Vec<[u32; 4]>,
    /// The seats that said nothing in the round of announcements, in the
    /// order they spoke.
    pub silent: Vec<SilentSeat>,
}

/// A seat that announced nothing and raised nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SilentSeat {
    pub seat: u8,
    /// Its first decision in the round.
    pub decision: u32,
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
    let (game, seed) = replayed(record)?;
    Ok(review_of(&game, seed))
}

/// The finished game of a record, and the seed of its cards.
pub(crate) fn replayed(record: &str) -> Result<(Game, u64), ReviewError> {
    let rec = Record::from_json(record)
        .map_err(|e| ReviewError(format!("the record does not replay: {e}")))?;
    let game = rec
        .replay()
        .map_err(|e| ReviewError(format!("the record does not replay: {e}")))?;
    let seed: u64 = rec
        .seed
        .parse()
        .map_err(|_| ReviewError("the record's seed is not a number".into()))?;
    Ok((game, seed))
}

/// The decisions behind the rows, from the deal played again on `start`.
fn row_decisions(mut start: Game, game: &Game) -> RowDecisions {
    let mut rows = RowDecisions::default();
    let discards = game.full().discards();
    let mut laid = vec![0u32; discards.len() as usize];
    let mut plays = Vec::new();
    // Per seat: its first decision in the round, and whether it spoke.
    let mut round: Vec<(SilentSeat, bool)> = Vec::new();
    rows.events.resize(start.public().events().len(), None);
    for (k, action) in (0u32..).zip(game.full().actions()) {
        let seat = start.to_act().expect("the deal goes on").index() as u8;
        match action {
            Action::Discard(card) => {
                let place = discards.iter().position(|c| c == card);
                laid[place.expect("a discard of the deal")] = k;
            }
            Action::Play(_) => plays.push(k),
            Action::Announce(_) | Action::Kontra(_) | Action::BarvniValat | Action::Done => {
                let spoke = action != Action::Done;
                match round.iter_mut().find(|(s, _)| s.seat == seat) {
                    Some((_, said)) => *said |= spoke,
                    None => round.push((SilentSeat { seat, decision: k }, spoke)),
                }
            }
            _ => {}
        }
        let before = rows.events.len();
        start.apply(action).expect("the deal's own action");
        // What an action shows is its first new event. Later ones are the
        // engine's: the talon, the klop, a gift, the open hand.
        rows.events.resize(start.public().events().len(), None);
        if let Some(event) = rows.events.get_mut(before) {
            *event = Some(k);
        }
    }
    rows.discards = laid;
    // A deal that ends early ends with a whole trick (D163).
    rows.tricks = plays
        .chunks_exact(4)
        .map(|t| [t[0], t[1], t[2], t[3]])
        .collect();
    rows.silent = round
        .into_iter()
        .filter(|(_, said)| !said)
        .map(|(seat, _)| seat)
        .collect();
    rows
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
        decisions: row_decisions(start, game),
    }
}

impl DealReview {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a review serialises")
    }
}
