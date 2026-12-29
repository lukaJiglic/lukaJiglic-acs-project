//! What one changed card is worth (spec 044, the runs after part 2): a quick
//! comparison of ways to pick a card, for choosing between candidates.
//!
//! One game is played by the first style in all four seats. At every card
//! decision with a choice, outside klop and berač, each style is asked for
//! its card in the same position. Where a style picks another card than the
//! first, the deal is finished on the true hands by the first network, once
//! after each card, with the choice rule `ending` in all four seats. The
//! difference, summed over the decisions of the deal, is what the style
//! gains if it changes one card at a time. It leaves out how changed cards
//! work together, so it picks candidates and releases nothing: criteria 14
//! and 16 do that.
//!
//! The ending matters. With `likely-everywhere` the network plays on alone.
//! That is quick, but a style whose search is trained on such endings (spec
//! 045) is then judged by its own goal. For those the ending is the search
//! that the agent plays with.
//!
//! The true hands are read only to finish the deal, after the cards are
//! chosen.

use std::sync::Arc;

use tarok_engine::{Action, Game, Rules, Seat};

use crate::Model;
use crate::arena::deal_of;
use crate::net::{ChoiceRule, NetBot, SeatAgent};
use crate::one_decision::{OneDecision, guesses};
use crate::random::{Key, Letter};
use crate::search::paper_points;
use crate::side_table::defends;
use crate::view::{Bot, BotView};

/// A network and how it picks its card.
#[derive(Clone)]
pub struct Way {
    pub model: Arc<Model>,
    pub rule: ChoiceRule,
}

/// One deal: for each way after the first, what it gains on the declarer's
/// side and in defence, and how many cards it changed there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// Decisions with a choice, by side: the declarer's, the defence.
    pub decisions: [u32; 2],
    /// By way, then by side.
    pub gain: Vec<[f64; 2]>,
    pub changed: Vec<[u32; 2]>,
    /// The gain again, by way and third of the play: tricks 1 to 4, 5 to 8,
    /// 9 to 12.
    pub thirds: Vec<[f64; 3]>,
}

impl Row {
    /// One line of text: the deal, then the bits of every number, so it comes
    /// back the same.
    pub fn to_line(&self, deal: u64) -> String {
        let bits = |x: &f64| x.to_bits();
        let gain: Vec<[u64; 2]> = self.gain.iter().map(|g| g.each_ref().map(bits)).collect();
        let thirds: Vec<[u64; 3]> = self.thirds.iter().map(|g| g.each_ref().map(bits)).collect();
        serde_json::to_string(&(deal, self.decisions, gain, &self.changed, thirds)).expect("json")
    }

    /// `None` for a line that was cut off.
    pub fn from_line(line: &str) -> Option<(u64, Row)> {
        type Bits = (u64, [u32; 2], Vec<[u64; 2]>, Vec<[u32; 2]>, Vec<[u64; 3]>);
        let (deal, decisions, gain, changed, thirds): Bits = serde_json::from_str(line).ok()?;
        let row = Row {
            decisions,
            gain: gain.iter().map(|g| g.map(f64::from_bits)).collect(),
            changed,
            thirds: thirds.iter().map(|g| g.map(f64::from_bits)).collect(),
        };
        Some((deal, row))
    }
}

/// The rows that a stopped run has left: the lines after the first, up to one
/// that was cut off. An error if the first line is not `head`, for then the
/// file belongs to another run, or if the deals do not follow each other.
pub fn rows_left(text: &str, head: &str) -> Result<Vec<Row>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(head) {
        return Err("the rows belong to another run".into());
    }
    let mut rows = Vec::new();
    for (deal, row) in lines.map_while(Row::from_line) {
        if deal != rows.len() as u64 {
            return Err(format!("deal {deal} stands at place {}", rows.len()));
        }
        rows.push(row);
    }
    Ok(rows)
}

fn view(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// `seat`'s result when four agents like `way` play the deal to its end.
fn finish(way: &Way, game: &Game, action: Action, key: Key, seat: Seat) -> f64 {
    let mut game = game.clone();
    game.apply(action).expect("a legal card");
    let mut bots = Seat::ALL.map(|s| {
        let seat = s.index() as u8;
        NetBot::with_rule(Arc::clone(&way.model), Key { seat, ..key }, way.rule)
    });
    while let Some(s) = game.to_act() {
        let action = bots[s.index()].act(&view(&game)).action;
        game.apply(action).expect("a legal action");
    }
    paper_points(&game, seat)
}

/// Deal `d` of `seed` with every way; the first one plays it, and its
/// network finishes it by the rule `ending`.
pub fn measure(ways: &[Way], ending: ChoiceRule, seed: u64, d: u64) -> Row {
    let last = Way {
        model: Arc::clone(&ways[0].model),
        rule: ending,
    };
    let (_, deal, dealer) = deal_of(seed, d);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
    let key = Key {
        seed,
        deal: d,
        seat: 0,
        letter: Letter::A,
    };
    let mut seats: Vec<[SeatAgent; 4]> = (ways.iter())
        .map(|w| Seat::ALL.map(|_| w.model.new_seat()))
        .collect();
    let mut row = Row {
        decisions: [0; 2],
        gain: vec![[0.0; 2]; ways.len() - 1],
        changed: vec![[0; 2]; ways.len() - 1],
        thirds: vec![[0.0; 3]; ways.len() - 1],
    };
    while let Some(seat) = game.to_act() {
        let v = view(&game);
        let asks = guesses(&v);
        let mut pick = |i: usize| -> Action {
            let w = &ways[i];
            let decision = OneDecision::cached(&w.model, &mut seats[i][seat.index()], &v)
                .expect("the network answers");
            (w.rule.card(&decision, &v)).map_or_else(|| decision.most_likely(), |c| c.action)
        };
        let played = pick(0);
        if asks {
            let side = usize::from(defends(&v));
            row.decisions[side] += 1;
            // Two ways with the same other card share its playout.
            let mut values: Vec<(Action, f64)> = Vec::new();
            for i in 1..ways.len() {
                let action = pick(i);
                if action == played {
                    continue;
                }
                let mut value = |a: Action| match values.iter().find(|x| x.0 == a) {
                    Some(x) => x.1,
                    None => {
                        let x = finish(&last, &game, a, key, seat);
                        values.push((a, x));
                        x
                    }
                };
                let gain = value(action) - value(played);
                row.gain[i - 1][side] += gain;
                row.thirds[i - 1][v.public().tricks().len() / 4] += gain;
                row.changed[i - 1][side] += 1;
            }
        }
        game.apply(played).expect("a legal action");
    }
    row
}
