//! The review of a finished deal (spec 023, criteria 1 to 3): everything
//! about the deal, rebuilt from its record by the engine. Shown only after
//! the deal is over, so the hands and the hidden discards are in it.

use serde::Serialize;
use tarok_engine::record::{Entered, Record};
use tarok_engine::{Action, CardSet, Contract, Deal, Game, points};

use crate::table::{DealResult, USER, result_of, result_on};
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
    /// A deal entered at a real table (spec 029), with the cards whose place
    /// nobody told: they are left out of every list above.
    pub entered: Option<EnteredView>,
}

/// What is special about an entered deal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EnteredView {
    pub seat: u8,
    pub unseen: Vec<u8>,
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
    let Replayed {
        game,
        deal,
        entered,
    } = replayed(record)?;
    let result = result_on(&game, &deal, record.to_string())
        .expect("a record that replays is of a whole deal");
    let mut out = review_on(&game, &deal, result);
    if let Some(e) = entered {
        let seen = |c: &u8| !e.unseen.contains(c);
        for list in out.hands.iter_mut().chain([
            &mut out.talon,
            &mut out.discards,
            &mut out.declarer_pile,
            &mut out.opponents_pile,
        ]) {
            list.retain(seen);
        }
        // The rows beside the discards go with them.
        if out.decisions.discards.len() != out.discards.len() {
            out.decisions.discards.clear();
        }
        out.entered = Some(EnteredView {
            seat: e.seat,
            unseen: e.unseen,
        });
    }
    Ok(out)
}

/// A record played again.
pub(crate) struct Replayed {
    pub game: Game,
    /// The cards before the first bid.
    pub deal: Deal,
    /// The cards of a deal that was entered by hand.
    pub entered: Option<Entered>,
}

/// The finished game of a record, and its cards.
pub(crate) fn replayed(record: &str) -> Result<Replayed, ReviewError> {
    let rec = Record::from_json(record)
        .map_err(|e| ReviewError(format!("the record does not replay: {e}")))?;
    let game = rec
        .replay()
        .map_err(|e| ReviewError(format!("the record does not replay: {e}")))?;
    let deal = rec.deal().map_err(|e| ReviewError(e.to_string()))?;
    Ok(Replayed {
        game,
        deal,
        entered: rec.entered,
    })
}

/// The decisions behind the rows, from the deal played again on `start`.
/// The deal in `record` as it stood at decision `k`, and the action taken
/// there. The record is replayed as the review replays it and refused as the
/// review refuses it (D135).
pub(crate) fn at_decision(record: &str, k: usize) -> Result<(Game, Action), ReviewError> {
    let Replayed {
        game,
        deal,
        entered,
    } = replayed(record)?;
    let full = game.full();
    let Some(taken) = full.actions().nth(k) else {
        return Err(ReviewError(format!("the deal has no decision {k}")));
    };
    let public = game.public();
    let mut at = Game::with_rules(&deal, public.dealer(), public.radelci(), public.rules());
    for action in full.actions().take(k) {
        at.apply(action).expect("the record replays");
    }
    // An entered deal that ended early: another seat's hand is not known, so
    // nothing can be said about its choice (spec 029, reading 2).
    let acting = at.to_act().expect("a decision of the deal");
    if entered.is_some_and(|e| {
        usize::from(e.seat) != acting.index()
            && at
                .full()
                .hand(acting)
                .iter()
                .any(|c| e.unseen.contains(&c.index()))
    }) {
        return Err(ReviewError("the hand of that seat is not known".into()));
    }
    Ok((at, taken))
}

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
    review_on(game, &Deal::from_seed(seed), result)
}

fn review_on(game: &Game, deal: &Deal, result: DealResult) -> DealReview {
    let public = game.public();
    let full = game.full();
    let start = Game::with_rules(deal, public.dealer(), public.radelci(), public.rules());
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
        entered: None,
    }
}

impl DealReview {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a review serialises")
    }
}
