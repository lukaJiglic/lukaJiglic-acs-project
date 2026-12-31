//! What the network says about an action before it is made, and about every
//! decision of one seat in a finished deal (spec 026, criteria 4 to 7): the
//! JSON of the coach and of the grades. No threshold and no text: the rules
//! are in the app (`src/explain/judge.ts`).
//!
//! The information rule (D94): everything is read through [`explain_game`]
//! and [`answer`], so from the view of the seat that decides.

use std::sync::Arc;

use serde::Serialize;
use tarok_bots::{Model, SeatAgent, agent_choice};
use tarok_engine::{Action, Card, Game, Phase, Seat};

use crate::explain::{
    ActionView, CardAgainst, Explanation, PlayView, USER_LEVEL, action_views, answer, explain_game,
    searched, view_of,
};
use crate::review::{Replayed, ReviewError, replayed};
use crate::table::{TableError, USER};

/// One action against the network's own. A discard set has one step per card.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub slot: u16,
    pub pi: f64,
    /// The estimated result after the action, in relative points.
    pub q: f64,
    /// See [`ActionView::choosable`].
    pub choosable: bool,
    /// What the agent does at this step.
    pub choice: u16,
    pub choice_q: f64,
    /// A discard against the agent's on the same dealt hands (spec 047).
    /// `None` for the agent's own card and where it did not search.
    pub against: Option<CardAgainst>,
}

/// The JSON of `judge`, and one entry of `judgeRecord`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Judgement {
    /// The decision, as `explain` gives it: "Zakaj?" opens the panel with
    /// it. `taken` is the slot of the first step.
    pub explanation: Explanation,
    /// One step. For a discard set one per card, the most likely card first,
    /// each after the ones before it (reading 5).
    pub steps: Vec<Step>,
    /// Discard phase: the cards the agent would lay away, rising.
    pub own_set: Option<Vec<u8>>,
    /// Announcements: the network says the same later in this turn (reading
    /// 6). Always false for "naprej".
    pub same_later: bool,
}

impl Judgement {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a judgement serialises")
    }
}

fn step(actions: &[ActionView], choice: u16, slot: u16) -> Result<Step, TableError> {
    let find = |s: u16| actions.iter().find(|a| a.slot == s);
    let it = find(slot).ok_or(TableError::Illegal { slot })?;
    Ok(Step {
        slot,
        pi: it.pi,
        q: it.q,
        choosable: it.choosable,
        choice,
        choice_q: find(choice).expect("the choice is legal").q,
        against: None,
    })
}

/// The most likely of `slots` that is legal now; the lower slot in a tie.
fn likeliest(actions: &[ActionView], slots: &[u16]) -> Option<u16> {
    let mut best: Option<&ActionView> = None;
    for a in actions.iter().filter(|a| slots.contains(&a.slot)) {
        if best.is_none_or(|b| a.pi > b.pi) {
            best = Some(a);
        }
    }
    best.map(|a| a.slot)
}

/// The steps of a whole discard set, on a copy of the game: the agent's card
/// where it is in the set, else the likeliest one. While the set follows the
/// agent's own discards, its next choice is known and not searched again.
fn discard_steps(
    model: &Model,
    agent: &mut SeatAgent,
    game: &Game,
    first: &Explanation,
    slots: &[u16],
) -> Result<Vec<Step>, TableError> {
    let mut left = slots.to_vec();
    let mut copy = game.clone();
    let mut now = (first.actions.clone(), first.choice);
    let mut play = first.play.clone();
    let mut steps = Vec::with_capacity(slots.len());
    let mut chain = first.discard_chain.iter().flatten().skip(1);
    let mut follows = true;
    loop {
        let own = left.contains(&now.1).then_some(now.1);
        let slot = own
            .or_else(|| likeliest(&now.0, &left))
            .ok_or(TableError::Illegal { slot: left[0] })?;
        let cards = play.iter().flat_map(|p| &p.cards);
        steps.push(Step {
            against: cards.copied().find(|c| c.slot == slot && slot != now.1),
            ..step(&now.0, now.1, slot)?
        });
        follows &= own.is_some();
        // One card only: a card named twice stays and is illegal next time.
        left.swap_remove(left.iter().position(|&s| s == slot).expect("taken from it"));
        copy.apply(Action::from_slot(usize::from(slot)).expect("a legal slot"))
            .expect("the step is legal");
        if left.is_empty() {
            return Ok(steps);
        }
        if copy.phase() != Phase::Discard {
            return Err(TableError::Illegal { slot: left[0] });
        }
        let view = view_of(&copy)?;
        let answered = answer(model, agent, &view)?;
        let known = chain
            .next()
            .filter(|_| follows)
            .and_then(|link| Card::from_index(link.card))
            .map(|card| Action::Discard(card).slot() as u16)
            .filter(|slot| left.contains(slot));
        let choice = if let Some(slot) = known {
            play = None;
            slot
        } else {
            let search = searched(&answered, &view);
            play = search.as_ref().map(PlayView::of);
            let action = search.map_or_else(|| answered.most_likely(), |p| p.action);
            action.slot() as u16
        };
        now = (action_views(&view, &answered), choice);
    }
}

/// True if the agent, left to itself, takes `wanted` later in this turn.
fn says_later(
    model: &Model,
    agent: &mut SeatAgent,
    game: &Game,
    choice: u16,
    wanted: u16,
) -> Result<bool, TableError> {
    let seat = game.to_act();
    let mut copy = game.clone();
    let mut slot = choice;
    loop {
        let action = Action::from_slot(usize::from(slot)).expect("a legal slot");
        copy.apply(action).expect("the choice is legal");
        if action == Action::Done || copy.to_act() != seat || copy.phase() != game.phase() {
            return Ok(false);
        }
        let view = view_of(&copy)?;
        slot = agent_choice(&answer(model, agent, &view)?, &view).slot() as u16;
        if slot == wanted {
            return Ok(true);
        }
    }
}

/// What the network says about `slots` at the decision that `game` waits
/// for: one action, or all the discards still to make, in any order. An
/// illegal action or set is refused. The game does not change, and `agent`
/// keeps the tokens of the real game only. After an error the cache must be
/// thrown away.
pub fn judge_game(
    model: &Model,
    agent: &mut SeatAgent,
    game: &Game,
    decision: usize,
    level: Option<&'static str>,
    slots: &[u16],
) -> Result<Judgement, TableError> {
    let mut explanation = explain_game(model, agent, game, decision, level)?;
    let own_set = explanation.discard_chain.as_ref().map(|chain| {
        let mut cards: Vec<u8> = chain.iter().map(|link| link.card).collect();
        cards.sort_unstable();
        cards
    });
    let wanted = own_set.as_ref().map_or(1, Vec::len);
    if slots.len() != wanted {
        let slot = slots.last().copied().unwrap_or(u16::MAX);
        return Err(TableError::Illegal { slot });
    }
    let real = agent.len();
    let steps = if own_set.is_some() {
        discard_steps(model, agent, game, &explanation, slots)?
    } else {
        vec![step(&explanation.actions, explanation.choice, slots[0])?]
    };
    let same_later = game.phase() == Phase::Announcements
        && slots[0] != explanation.choice
        && Action::from_slot(usize::from(slots[0])) != Some(Action::Done)
        && says_later(model, agent, game, explanation.choice, slots[0])?;
    agent.truncate(real);
    explanation.taken = Some(steps[0].slot);
    Ok(Judgement {
        explanation,
        steps,
        own_set,
        same_later,
    })
}

/// The judgements of every decision that `seat` took in the finished deal
/// in a record, one at a time, so a worker can answer in between (spec 051,
/// criterion 12). A discard set is one judgement, at its first card.
pub struct RecordJudge {
    model: Arc<Model>,
    at: Game,
    actions: Vec<Action>,
    /// How many of `actions` are made.
    made: usize,
    seat: Seat,
    agent: SeatAgent,
}

impl RecordJudge {
    /// The record is refused as the review refuses it.
    pub fn new(model: Arc<Model>, record: &str, seat: Seat) -> Result<RecordJudge, ReviewError> {
        let Replayed { game, deal, .. } = replayed(record)?;
        let public = game.public();
        Ok(RecordJudge {
            at: Game::with_rules(&deal, public.dealer(), public.radelci(), public.rules()),
            actions: game.full().actions().collect(),
            made: 0,
            seat,
            agent: model.new_seat(),
            model,
        })
    }
}

/// `None` after the last judgement and after an error.
impl Iterator for RecordJudge {
    type Item = Result<Judgement, ReviewError>;

    fn next(&mut self) -> Option<Self::Item> {
        let level = (self.seat == USER).then_some(USER_LEVEL);
        while self.made < self.actions.len() {
            let left = &self.actions[self.made..];
            let mine = self.at.to_act() == Some(self.seat);
            let taken = if mine && self.at.phase() == Phase::Discard {
                left.iter()
                    .take_while(|a| matches!(a, Action::Discard(_)))
                    .count()
            } else {
                1
            };
            let slots: Vec<u16> = left[..taken].iter().map(|a| a.slot() as u16).collect();
            let judged = mine.then(|| {
                let agent = &mut self.agent;
                judge_game(&self.model, agent, &self.at, self.made, level, &slots)
            });
            if let Some(Err(e)) = judged {
                // The agent may have read half of it.
                self.made = self.actions.len();
                return Some(Err(ReviewError(e.to_string())));
            }
            for &action in &self.actions[self.made..self.made + taken] {
                self.at.apply(action).expect("the record replays");
            }
            self.made += taken;
            if let Some(Ok(judged)) = judged {
                return Some(Ok(judged));
            }
        }
        None
    }
}

/// All of [`RecordJudge`] at once, in order (criterion 6).
pub fn judge_record(
    model: &Arc<Model>,
    record: &str,
    seat: Seat,
) -> Result<Vec<Judgement>, ReviewError> {
    RecordJudge::new(Arc::clone(model), record, seat)?.collect()
}
