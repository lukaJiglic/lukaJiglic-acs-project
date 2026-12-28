//! Beside the single deals of [`Session::single`](crate::Session::single)
//! (spec 050): the deal of a date, and the agent in the user's seat.

use std::sync::Arc;

use tarok_bots::{Bot, BotView, Key, Letter, NetBot};
use tarok_engine::Seat;

use crate::seeds::{deal_seed, first_dealer};
use crate::session::{LoadedModel, SessionError, SingleDeal, levels, net_choice, net_of};
use crate::table::{DEFAULT_TEMPERATURE, Net, Table, TableError, USER};

/// The cards' seed and the dealer of "Igra dneva" on a date, written as the
/// number YYYYMMDD (criterion 7). A change here would give two devices two
/// deals on one day.
pub fn daily_deal(date: u32) -> (u64, Seat) {
    // Apart from the sessions' seeds: a session with the date as its seed
    // has other cards.
    let day = u64::from(date) | 0x0050_0000_0000_0000;
    (deal_seed(day, 1), first_dealer(day))
}

/// The agent at its strongest step in the user's seat, against the bots of a
/// single deal (criterion 8, reading 5). It moves one action at a time, so
/// the worker can answer in between.
pub struct AgentDeal {
    table: Table,
    agent: NetBot,
}

impl AgentDeal {
    /// The deal from its first bid; the moves of `deal` are not made.
    pub fn new(deal: &SingleDeal, model: LoadedModel) -> Result<AgentDeal, SessionError> {
        let strongest = Net {
            model: Arc::clone(&model.model),
            temperature: DEFAULT_TEMPERATURE,
        };
        let (model, temperature) = net_choice(deal.level, Some(model), deal.temperature)?;
        let table = Table::single(
            deal.cards,
            deal.dealer,
            deal.radelci,
            levels(deal.level),
            net_of(model.as_ref(), temperature),
            deal.rules,
            &[],
        )
        .map_err(SessionError::Table)?;
        let key = Key {
            seed: deal.cards,
            deal: 1,
            seat: USER.index() as u8,
            letter: Letter::A,
        };
        let agent = NetBot::with_rule(Arc::clone(&strongest.model), key, strongest.rule());
        Ok(AgentDeal { table, agent })
    }

    /// The next action, whoever is to act. True once the deal is over.
    pub fn step(&mut self) -> Result<bool, TableError> {
        match self.table.to_act() {
            None => return Ok(true),
            Some(USER) => {
                let game = self.table.game();
                let legal = game.legal_actions();
                let view = BotView::new(game.public(), game.private(USER), legal);
                let slot = self.agent.act(&view).action.slot() as u16;
                self.table.apply_user(slot)?;
            }
            Some(_) => {
                self.table.bot_step()?;
            }
        }
        Ok(self.table.is_over())
    }

    /// What each seat writes, once the deal is over.
    pub fn entries(&self) -> Option<[i32; 4]> {
        self.table.result().map(|r| r.entries)
    }

    /// Every action so far.
    pub fn actions(&self) -> Vec<u16> {
        self.table.actions()
    }
}
