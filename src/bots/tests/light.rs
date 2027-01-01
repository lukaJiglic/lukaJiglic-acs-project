//! The light player (spec 049): what it reads, and that it plays by it.

use std::collections::BTreeMap;

use tarok_bots::light::{FORMAT, Light, NUMBERS, question};
use tarok_bots::{Bot, BotView, RuleBot};
use tarok_engine::net::weights::{Tensor, write};
use tarok_engine::{Action, Contract, Deal, Game, Phase, Seat};

/// A light player with one number of weight 1 for the card of `rule-v0`: the
/// first 9 of the last 36 numbers say that a card is that one.
fn echo() -> Light {
    let mut first = vec![0.0; NUMBERS];
    first[NUMBERS - 36..NUMBERS - 27].fill(1.0);
    let one = |shape: &[usize], x: f32| Tensor::f32(shape.to_vec(), vec![x]);
    let tensors = [
        ("first.weight", Tensor::f32(vec![NUMBERS, 1], first)),
        ("bias", one(&[1], 0.0)),
        ("second.weight", one(&[1, 1], 1.0)),
        ("second.bias", one(&[1], 0.0)),
        ("last.weight", one(&[1], 1.0)),
    ]
    .map(|(name, t)| (name.to_string(), t));
    let format = BTreeMap::from([("format".to_string(), FORMAT.to_string())]);
    Light::from_bytes(&write(&tensors, &format)).unwrap()
}

#[test]
fn it_reads_the_view_and_plays_by_its_numbers() {
    let light = echo();
    let (mut asked, mut left) = (0, 0);
    for d in 0..300 {
        let mut game = Game::new(&Deal::from_seed(4_409_500 + d), Seat::ALL[(d % 4) as usize]);
        let mut bot = RuleBot::new();
        while let Some(seat) = game.to_act() {
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let action = bot.act(&view).action;
            match question(&view) {
                Some(q) => {
                    asked += 1;
                    let cards: Vec<Action> =
                        q.cards[..q.n].iter().map(|&c| Action::Play(c)).collect();
                    assert_eq!(cards, view.legal().iter().collect::<Vec<_>>());
                    assert_eq!(cards[q.rule], action);
                    assert!(
                        q.shared
                            .iter()
                            .chain(q.own[..q.n].iter().flatten())
                            .all(|&x| usize::from(x) < NUMBERS)
                    );
                    // Each field has its own rows, so the numbers of a card rise.
                    for own in &q.own[..q.n] {
                        let all: Vec<u16> = q.shared.iter().chain(own).copied().collect();
                        assert!(all.is_sorted_by(|a, b| a < b), "{all:?}");
                    }
                    assert_eq!(light.card(&view), Some(action));
                }
                None => {
                    assert_eq!(light.card(&view), None);
                    let other = game
                        .public()
                        .contract()
                        .is_some_and(|c| matches!(c, Contract::Klop | Contract::Berac));
                    assert!(game.phase() != Phase::Play || view.legal().len() == 1 || other);
                    left += usize::from(other);
                }
            }
            game.apply(action).unwrap();
        }
    }
    assert!(asked > 3000 && left > 100, "{asked} {left}");
}
