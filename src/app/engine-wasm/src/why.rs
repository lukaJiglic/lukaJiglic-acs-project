//! What the choice depends on, and the counterfactual (spec 027): the JSON of
//! layers 2 and 3 of the explanation panel, computed only when the panel asks
//! (criterion 8). No text and no threshold: both are in the app.
//!
//! The information rule (D94): both are asked of `tarok_bots::attribution`
//! through the [`tarok_bots::BotView`] of the seat that decides.

use serde::Serialize;
use tarok_bots::attribution::{attribution, counterfactual};
use tarok_bots::{Model, SeatAgent};
use tarok_engine::{Action, Game};

use crate::explain::{answer, view_of};
use crate::review::{ReviewError, at_decision};
use crate::table::TableError;

/// One card of the hand against the choice.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CardWeight {
    pub card: u8,
    /// The network's probability of the choice with the card, 0 to 1.
    pub with: f64,
    /// Its mean over the hands without it.
    pub without: f64,
}

/// One changed card after which the agent takes the learner's move.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Changed {
    pub out: u8,
    pub into: u8,
}

/// The JSON of `why`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Why {
    /// The index of the decision in the deal's record.
    pub decision: u32,
    /// In the order of the cards. Empty where the network's card is not the
    /// agent's, so its probabilities do not explain the choice, and where
    /// only one action is legal.
    pub attribution: Vec<CardWeight>,
    /// Only where `wanted` was asked and a change was found and verified.
    pub counterfactual: Option<Changed>,
}

impl Why {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a why serialises")
    }
}

/// Both for the seat that `game` waits for. `choice` is the agent's action as
/// `explain` gave it, so the search is not run again; `wanted` is the
/// learner's move. Both must be legal. `agent` is that seat's cache.
pub fn why_game(
    model: &Model,
    agent: &mut SeatAgent,
    game: &Game,
    decision: usize,
    choice: u16,
    wanted: Option<u16>,
) -> Result<Why, TableError> {
    let view = view_of(game)?;
    let legal = |slot: u16| {
        Action::from_slot(usize::from(slot))
            .filter(|&a| view.legal().contains(a))
            .ok_or(TableError::Illegal { slot })
    };
    let choice = legal(choice)?;
    let wanted = wanted.map(legal).transpose()?;
    let network = answer(model, agent, &view)?.most_likely();
    let rows = if network == choice && view.legal().iter().count() > 1 {
        attribution(model, &view, choice)
    } else {
        Vec::new()
    };
    let changed = wanted
        .filter(|&w| w != choice)
        .and_then(|w| counterfactual(model, &view, w));
    Ok(Why {
        decision: decision as u32,
        attribution: rows
            .iter()
            .map(|a| CardWeight {
                card: a.card.index(),
                with: a.with,
                without: a.without,
            })
            .collect(),
        counterfactual: changed.map(|s| Changed {
            out: s.out.index(),
            into: s.into.index(),
        }),
    })
}

/// [`why_game`] for decision `k` of the finished deal in `record`, refused as
/// `explainRecord` refuses it.
pub fn why_record(
    model: &Model,
    record: &str,
    k: usize,
    choice: u16,
    wanted: Option<u16>,
) -> Result<Why, ReviewError> {
    let (at, _) = at_decision(record, k)?;
    why_game(model, &mut model.new_seat(), &at, k, choice, wanted)
        .map_err(|e| ReviewError(e.to_string()))
}
