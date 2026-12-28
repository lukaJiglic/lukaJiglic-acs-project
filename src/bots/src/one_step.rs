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
