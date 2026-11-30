//! Helpers for the tests of spec 011. Tests may hold the `Game`; the bots
//! may not (criterion 4).

#![allow(dead_code)]

use tarok_bots::{Bot, BotView, Choice};
use tarok_engine::{Action, Card, CardSet, Deal, Game, Phase, Seat};

/// The view of the seat to act.
pub fn view_of(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// One decision of a played game.
#[derive(Clone, Debug)]
pub struct Step {
    pub seat: Seat,
    pub phase: Phase,
    pub legal_len: u32,
    /// Position of the chosen action in the legal set (rising slots).
    pub position: u32,
    pub action: Action,
    pub line: Option<u8>,
}

/// Plays one deal with the four bots, by seat index. Panics on an illegal
/// action.
pub fn play(deal: &Deal, dealer: Seat, bots: &mut [Box<dyn Bot>]) -> (Game, Vec<Step>) {
    let mut game = Game::new(deal, dealer);
    let mut steps = Vec::new();
    while game.phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let legal = game.legal_actions();
        let phase = game.phase();
        let Choice { action, line } = bots[seat.index()].act(&view_of(&game));
        let position = legal
            .iter()
            .position(|a| a == action)
            .unwrap_or_else(|| panic!("illegal {action:?} in {phase:?}"))
            as u32;
        steps.push(Step {
            seat,
            phase,
            legal_len: legal.len(),
            position,
            action,
            line,
        });
        game.apply(action).unwrap();
    }
    (game, steps)
}

pub fn card(text: &str) -> Card {
    parse_card(text).unwrap_or_else(|| panic!("no card {text}"))
}

/// Cards as written in the spec: "I".."XXI", "skis", "kralj srce",
/// "dama pik", "kaval karo", "fant kriz", "1 srce".."4 srce", "7 pik"..
/// "10 pik".
pub fn parse_card(text: &str) -> Option<Card> {
    let all = Card::all().collect::<Vec<_>>();
    all.into_iter().find(|c| c.to_string() == text)
}

pub fn set(cards: &[&str]) -> CardSet {
    let mut s = CardSet::EMPTY;
    for c in cards {
        s.insert(card(c));
    }
    s
}
