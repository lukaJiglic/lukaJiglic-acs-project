//! One deal of a lesson (spec 028): a stored game played again move by move,
//! seen from the learner's seat. The learner never changes the deal: it goes
//! on with the stored moves (D320), so every later step stays valid.
//!
//! The page asks for the next move with [`LessonDeal::step`], and at the
//! learner's decision for the agent's word on a move the learner thinks of
//! ([`LessonDeal::judge`]). It gets [`LessonState`], which holds the
//! learner's own view and the facts counted from it (criterion 6a), and never
//! the seed, another hand or what will be played (criterion 7). The learner's
//! own stored move is told only with a judgement, so after the answer.
//!
//! The practice of the bidding (spec 051) is the same with a deal that ends
//! at the learner's first bid ([`LessonDeal::bidding`]).

use std::sync::Arc;

use serde::Serialize;
use tarok_bots::{Model, SeatAgent};
use tarok_engine::{Action, Game, Rules};

use crate::explain::{Facts, USER_LEVEL, facts};
use crate::judge::{Judgement, judge_game};
use crate::review::{Replayed, ReviewError, replayed};
use crate::seeds::{deal_seed, first_dealer};
use crate::session::{LoadedModel, SessionError, levels, net_of};
use crate::table::{DEFAULT_TEMPERATURE, Level, Table, TableError, USER};
use crate::view::UserView;
use crate::why::{Why, why_game};

/// What the page shows of the deal so far.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonState {
    pub view: UserView,
    /// The learner's legal slots; empty when another seat is to act.
    pub legal: Vec<u16>,
    /// The moves made so far: the index of the decision to come.
    pub decision: u32,
    pub facts: Facts,
    pub is_over: bool,
}

/// The agent's word on a move, and the move the deal goes on with.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonAnswer {
    pub judgement: Judgement,
    /// None where no move is stored: at a hand of the bidding practice.
    pub stored: Option<u16>,
}

/// A stored deal, some moves in.
pub struct LessonDeal {
    actions: Vec<Action>,
    game: Game,
    made: usize,
    /// The learner's seat of the model that answered last.
    agent: Option<(Arc<Model>, SeatAgent)>,
}

impl LessonDeal {
    /// The deal of `record`, before its first move. Refused as the review
    /// refuses a record.
    pub fn new(record: &str) -> Result<LessonDeal, ReviewError> {
        let Replayed { game, deal, .. } = replayed(record)?;
        let public = game.public();
        Ok(LessonDeal {
            actions: game.full().actions().collect(),
            game: Game::with_rules(&deal, public.dealer(), public.radelci(), public.rules()),
            made: 0,
            agent: None,
        })
    }

    /// Hand `n` of a round of bidding practice (spec 051, criterion 5): a
    /// fresh deal of the Default, in which the agents before the learner have
    /// bid. A deal that leaves the learner one bid only is passed over.
    pub fn bidding(seed: u64, n: u32, model: LoadedModel) -> Result<LessonDeal, SessionError> {
        let of_hand = deal_seed(seed, u64::from(n) + 1);
        for k in 1.. {
            let mut table = Table::single(
                deal_seed(of_hand, k),
                first_dealer(of_hand),
                [0; 4],
                levels(Level::Net),
                net_of(Some(&model), Some(DEFAULT_TEMPERATURE)),
                Rules::DEFAULT,
                &[],
            )
            .map_err(SessionError::Table)?;
            while table.to_act() != Some(USER) {
                table.bot_step().map_err(SessionError::Table)?;
            }
            let game = table.game().clone();
            if game.legal_actions().iter().count() > 1 {
                let actions: Vec<Action> = game.full().actions().collect();
                return Ok(LessonDeal {
                    made: actions.len(),
                    actions,
                    game,
                    agent: None,
                });
            }
        }
        unreachable!("some deal leaves the learner a choice")
    }

    pub fn state(&self) -> LessonState {
        let learner = self.game.to_act() == Some(USER);
        LessonState {
            view: UserView::of(&self.game, USER),
            legal: self
                .game
                .legal_actions()
                .iter()
                .filter(|_| learner)
                .map(|a| a.slot() as u16)
                .collect(),
            decision: self.made as u32,
            facts: facts(self.game.public(), self.game.private(USER)),
            is_over: self.game.to_act().is_none(),
        }
    }

    /// Makes the next stored move, the learner's too.
    pub fn step(&mut self) -> Result<(), TableError> {
        let action = *self.actions.get(self.made).ok_or(TableError::Over)?;
        self.game.apply(action).expect("the record replays");
        self.made += 1;
        Ok(())
    }

    /// What `model` says about `slots` at the learner's decision, as in
    /// coached play. The deal does not move.
    pub fn judge(&mut self, model: &Arc<Model>, slots: &[u16]) -> Result<LessonAnswer, TableError> {
        match self.game.to_act() {
            None => return Err(TableError::Over),
            Some(USER) => {}
            Some(_) => return Err(TableError::NotYourTurn),
        }
        let mut agent = self.seat_of(model);
        let judgement = judge_game(
            model,
            &mut agent,
            &self.game,
            self.made,
            Some(USER_LEVEL),
            slots,
        )?;
        self.agent = Some((Arc::clone(model), agent));
        Ok(LessonAnswer {
            judgement,
            stored: self.actions.get(self.made).map(|a| a.slot() as u16),
        })
    }

    /// What the agent's `choice` depends on, and what would make it take
    /// `wanted` (spec 027), at the learner's decision.
    pub fn why(
        &mut self,
        model: &Arc<Model>,
        choice: u16,
        wanted: Option<u16>,
    ) -> Result<Why, TableError> {
        match self.game.to_act() {
            None => return Err(TableError::Over),
            Some(USER) => {}
            Some(_) => return Err(TableError::NotYourTurn),
        }
        let mut agent = self.seat_of(model);
        let why = why_game(model, &mut agent, &self.game, self.made, choice, wanted)?;
        self.agent = Some((Arc::clone(model), agent));
        Ok(why)
    }

    /// The learner's seat of `model`. Taken out, so an error drops the
    /// cache. Another model starts anew.
    fn seat_of(&mut self, model: &Arc<Model>) -> SeatAgent {
        match self.agent.take() {
            Some((of, agent)) if Arc::ptr_eq(&of, model) => agent,
            _ => model.new_seat(),
        }
    }
}
