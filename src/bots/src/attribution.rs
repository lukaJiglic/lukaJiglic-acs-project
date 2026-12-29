//! What the choice depends on, and the counterfactual (spec 027). Both ask
//! the agent about **changed hands**: one card of the seat's hand and one
//! card hidden from the seat change places, and the public play stays the
//! same (reading 1).
//!
//! Everything comes from the seat's own [`BotView`]: the hidden cards of a
//! changed hand are those of a redraw ([`Redrawer::from_view`]), never of
//! the real deal, and the random numbers come from the view's hash
//! (reading 7). So the same view gives the same cards and numbers.

use tarok_engine::encode::SuitOrder;
use tarok_engine::{Action, Card, CardSet, Deal, Game, Seat};

use crate::net::{Model, SeatAgent};
use crate::one_decision::OneDecision;
use crate::play_choice::{agent_choice, view_stream};
use crate::random::mix;
use crate::redraw::{Redraw, Redrawer, hidden_from_view, replay};
use crate::search::draw_stream;
use crate::view::BotView;

/// Replacements of a card in its attribution (reading 2).
pub const REPLACEMENTS: usize = 8;
/// Candidates of a counterfactual that get the agent's full choice
/// (reading 5).
pub const FULL_RUNS: usize = 8;
/// Redraws from which the changed hands are made. A change that replays on
/// none of them is taken as impossible.
const DRAWS: u64 = 16;

/// One changed card: `out` leaves the seat's hand and `into` enters it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swap {
    pub out: Card,
    pub into: Card,
}

/// What one card of the hand is worth to a choice (reading 2).
#[derive(Clone, Debug, PartialEq)]
pub struct Attribution {
    pub card: Card,
    /// The network's probability of the choice with the card.
    pub with: f64,
    /// Its mean over the changed hands without the card. 0 where the choice
    /// is not legal.
    pub without: f64,
    /// The cards that took its place.
    pub replacements: Vec<Card>,
}

impl Attribution {
    /// Positive: without the card the network takes the choice less often.
    pub fn value(&self) -> f64 {
        self.with - self.without
    }
}

/// The card an action names, if the action is a card of the hand.
fn card_of(action: Action) -> Option<Card> {
    match action {
        Action::Play(card) | Action::Discard(card) => Some(card),
        _ => None,
    }
}

/// The redraws of one view, from which its changed hands are made.
struct Changes<'a> {
    view: BotView<'a>,
    draws: Vec<Redraw>,
}

impl<'a> Changes<'a> {
    fn of(view: &BotView<'a>) -> Changes<'a> {
        let mut redrawer = Redrawer::from_view(view.public(), view.own());
        let stream = view_stream(view) ^ 0x0270;
        let draws = (0..DRAWS)
            .filter_map(|k| redrawer.draw(draw_stream(stream, k)).ok())
            .collect();
        Changes { view: *view, draws }
    }

    /// The cards of the hand that can change places: all but those that all
    /// four seats have seen (the packet in the declarer's hand, the open
    /// hand of odprti berač).
    fn leaving(&self) -> CardSet {
        let public = self.view.public();
        if public.declarer() == Some(self.view.seat()) && public.shown_hand().is_some() {
            return CardSet::EMPTY;
        }
        self.view.own().hand() - public.taken_cards()
    }

    /// The hidden cards that can change places.
    fn entering(&self) -> CardSet {
        let public = self.view.public();
        hidden_from_view(public, self.view.own()) - public.taken_cards()
    }

    /// Every change that replays, by the card that leaves, then by the card
    /// that enters.
    fn all(&self) -> Vec<Swap> {
        let entering = self.entering();
        self.leaving()
            .iter()
            .flat_map(|out| entering.iter().map(move |into| Swap { out, into }))
            .filter(|&swap| self.game(&[swap]).is_some())
            .collect()
    }

    /// A game at the same point with the changes made, on the first redraw
    /// on which it replays.
    fn game(&self, swaps: &[Swap]) -> Option<Game> {
        self.draws.iter().find_map(|r| self.on(r, swaps))
    }

    /// The changes made on one redraw: the deal before the first bid is
    /// changed and the actions are replayed on it. None if the deal cannot
    /// be made, an action is illegal or the public play differs.
    fn on(&self, redraw: &Redraw, swaps: &[Swap]) -> Option<Game> {
        let public = self.view.public();
        let seat = self.view.seat();
        let mut hands = redraw.deal.hands();
        let mut talon = redraw.deal.talon();
        for &Swap { out, into } in swaps {
            let own = &mut hands[seat.index()];
            if !own.contains(out) || own.contains(into) {
                return None;
            }
            *own = *own - CardSet::single(out);
            own.insert(into);
            let theirs = Seat::ALL
                .iter()
                .map(|s| s.index())
                .find(|&s| s != seat.index() && hands[s].contains(into));
            match theirs {
                Some(s) => {
                    hands[s] = hands[s] - CardSet::single(into);
                    hands[s].insert(out);
                }
                None => *talon.iter_mut().find(|c| **c == into)? = out,
            }
        }
        let deal = Deal::new(hands, talon).ok()?;
        let mut game = Game::with_rules(&deal, public.dealer(), public.radelci(), public.rules());
        // The discards the events do not show: the seat's own, or those the
        // redraw gave another declarer, renamed with a card that changed.
        let hidden: Vec<Card> = public.declarer().map_or_else(Vec::new, |d| {
            (redraw.game.private(d).discards() - public.shown_discards())
                .iter()
                .map(|card| {
                    swaps
                        .iter()
                        .find(|s| s.into == card)
                        .map_or(card, |s| s.out)
                })
                .collect()
        });
        replay(&mut game, public, &hidden)?;
        Some(game)
    }
}

/// The valid changed hands of the seat of `view` (criterion 1).
pub fn changed_hands(view: &BotView<'_>) -> Vec<Swap> {
    Changes::of(view).all()
}

/// A game at the point of `view` with `swaps` made in the seat's hand, its
/// other hidden cards from a redraw. None if no such game is found.
pub fn changed_hand(view: &BotView<'_>, swaps: &[Swap]) -> Option<Game> {
    Changes::of(view).game(swaps)
}

/// The view of the seat of `view` in a changed game.
fn seen<'g>(game: &'g Game, seat: Seat) -> BotView<'g> {
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// The network over many views of one decision. A cache keeps the tokens of
/// the public play, which the changed hands share; a changed hand can change
/// the suit order the network reads in, so there is one cache per order.
struct Asker<'m> {
    model: &'m Model,
    seats: Vec<(SuitOrder, SeatAgent)>,
}

impl<'m> Asker<'m> {
    fn new(model: &'m Model) -> Asker<'m> {
        Asker {
            model,
            seats: Vec::new(),
        }
    }

    /// The network's policy at `view`. The search cannot go on from it where
    /// the model has a belief network: see [`Asker::ask_with_guess`].
    fn ask(&mut self, view: &BotView<'_>) -> OneDecision {
        OneDecision::cached_by_order(self.model, &mut self.seats, view, false)
            .expect("the network reads a view of a game")
    }

    /// The decision as the bot reads it.
    fn ask_with_guess(&mut self, view: &BotView<'_>) -> OneDecision {
        OneDecision::cached_by_order(self.model, &mut self.seats, view, true)
            .expect("the network reads a view of a game")
    }
}

fn pi(decision: &OneDecision, action: Action) -> f64 {
    decision
        .probabilities()
        .into_iter()
        .find(|(a, _)| *a == action)
        .map_or(0.0, |(_, p)| p)
}

/// The agent's action at `view`: in card play the network and the search.
pub fn agent_action(model: &Model, view: &BotView<'_>) -> Action {
    agent_choice(&Asker::new(model).ask_with_guess(view), view)
}

/// What each card of the hand is worth to the network's `choice`, in the
/// order of the cards (reading 2). The card that is the choice is left out,
/// and a card for which no change replays.
pub fn attribution(model: &Model, view: &BotView<'_>, choice: Action) -> Vec<Attribution> {
    let changes = Changes::of(view);
    let mut asker = Asker::new(model);
    let with = pi(&asker.ask(view), choice);
    let stream = view_stream(view);
    let valid = changes.all();
    let mut out = Vec::new();
    for card in changes.leaving() {
        if card_of(choice) == Some(card) {
            continue;
        }
        let mut into: Vec<Card> = valid
            .iter()
            .filter(|s| s.out == card)
            .map(|s| s.into)
            .collect();
        if into.is_empty() {
            continue;
        }
        // The same view, the same replacements.
        into.sort_by_key(
            |c| mix(stream ^ mix(u64::from(card.index()) << 8 | u64::from(c.index()))),
        );
        into.truncate(REPLACEMENTS);
        let total: f64 = into
            .iter()
            .map(|&u| {
                let game = changes
                    .game(&[Swap { out: card, into: u }])
                    .expect("a valid change");
                pi(&asker.ask(&seen(&game, view.seat())), choice)
            })
            .sum();
        out.push(Attribution {
            card,
            with,
            without: total / into.len() as f64,
            replacements: into,
        });
    }
    out
}

/// The nearer change first: the same suit or taroks, then by the distance in
/// rank (reading 5).
fn distance(swap: &Swap) -> (bool, u8, u8, u8) {
    let Swap { out, into } = *swap;
    (
        out.suit() != into.suit(),
        out.index().abs_diff(into.index()),
        out.index(),
        into.index(),
    )
}

fn nearest(changes: &Changes<'_>, wanted: Action) -> Vec<Swap> {
    let mut list = changes.all();
    list.retain(|s| card_of(wanted) != Some(s.out));
    list.sort_by_key(distance);
    list
}

/// The changed hands that are tried for `wanted`, the nearest first. The
/// card of the move itself never leaves the hand.
pub fn candidates(view: &BotView<'_>, wanted: Action) -> Vec<Swap> {
    nearest(&Changes::of(view), wanted)
}

/// One changed card after which the agent takes `wanted` (reading 4), or
/// None. Only hands on which the network's most likely action is `wanted`
/// get the agent's full choice, at most [`FULL_RUNS`] of them; what is
/// returned has been verified by it.
pub fn counterfactual(model: &Model, view: &BotView<'_>, wanted: Action) -> Option<Swap> {
    let changes = Changes::of(view);
    let mut asker = Asker::new(model);
    let mut runs = 0;
    for swap in nearest(&changes, wanted) {
        let game = changes.game(&[swap]).expect("a valid change");
        let changed = seen(&game, view.seat());
        if !changed.legal().contains(wanted) {
            continue;
        }
        if asker.ask(&changed).most_likely() != wanted {
            continue;
        }
        if agent_choice(&asker.ask_with_guess(&changed), &changed) == wanted {
            return Some(swap);
        }
        runs += 1;
        if runs == FULL_RUNS {
            break;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tarok_engine::Phase;

    use super::*;
    use crate::{Bot, RuleBot};

    fn model() -> Model {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Model::from_bytes(&bytes).expect("loads").with_home_suits()
    }

    fn view(game: &Game) -> BotView<'_> {
        let seat = game.to_act().expect("a seat to act");
        BotView::new(game.public(), game.private(seat), game.legal_actions())
    }

    /// One cache over many changed hands answers as a new seat does, also
    /// where the change moves the called king in or out of the hand, which
    /// changes the seat's role (spec 027, "inferred; to be tested").
    #[test]
    fn a_shared_cache_answers_as_a_new_one() {
        let model = model();
        let (mut asked, mut king_moved) = (0, 0);
        for n in 27_500..27_512 {
            let mut game = Game::new(&Deal::from_seed(n), Seat::ALL[(n % 4) as usize]);
            let mut bot = RuleBot::new();
            let mut step = 0;
            while game.phase() != Phase::Over {
                if game.legal_actions().len() > 1 {
                    let seen = view(&game);
                    if let Some(king) = seen.public().called_king()
                        && step % 3 == 0
                    {
                        let changes = Changes::of(&seen);
                        let mut asker = Asker::new(&model);
                        asker.ask(&seen);
                        let all = changes.all();
                        let moves_king = |s: &&Swap| s.out == king || s.into == king;
                        for swap in all
                            .iter()
                            .filter(moves_king)
                            .take(3)
                            .chain(all.iter().take(3))
                        {
                            let other = changes.game(&[*swap]).expect("a valid change");
                            let changed = view(&other);
                            let cached = asker.ask(&changed).probabilities();
                            let fresh = OneDecision::whole(&model, &changed)
                                .unwrap()
                                .probabilities();
                            for (a, b) in cached.iter().zip(&fresh) {
                                assert_eq!(a.0, b.0);
                                assert!(
                                    (a.1 - b.1).abs() < 1e-6,
                                    "deal {n}, step {step}, {swap:?}: {a:?} {b:?}"
                                );
                            }
                            asked += 1;
                            king_moved += usize::from(moves_king(&swap));
                        }
                    }
                    step += 1;
                }
                let action = bot.act(&view(&game)).action;
                game.apply(action).unwrap();
            }
        }
        assert!(
            asked >= 200 && king_moved >= 40,
            "{asked} asked, {king_moved} moved the called king"
        );
    }

    /// The king call asks the network once per king, each time in another
    /// suit order. A cache per order gives the bits of a new seat, over the
    /// changed hands of one decision too, and is not read anew per king.
    #[test]
    fn a_king_call_keeps_a_cache_per_order_with_the_same_bits() {
        let model = model();
        let (mut calls, mut asked, mut reordered) = (0, 0, 0);
        for n in 27_600..27_680 {
            let mut game = Game::new(&Deal::from_seed(n), Seat::ALL[(n % 4) as usize]);
            let mut bot = RuleBot::new();
            while !matches!(game.phase(), Phase::KingCall | Phase::Over) {
                let action = bot.act(&view(&game)).action;
                game.apply(action).unwrap();
            }
            if game.phase() == Phase::Over || game.legal_actions().len() < 2 {
                continue;
            }
            calls += 1;
            let seen = view(&game);
            let changes = Changes::of(&seen);
            let mut asker = Asker::new(&model);
            let bits =
                |d: &OneDecision| d.outputs().iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(
                bits(&asker.ask(&seen)),
                bits(&OneDecision::whole(&model, &seen).unwrap()),
                "deal {n}"
            );
            assert_eq!(asker.seats.len() as u32, game.legal_actions().len());
            // Over the whole list: the low cards alone seldom change an order.
            let all = changes.all();
            for swap in all.iter().step_by((all.len() / 12).max(1)) {
                let other = changes.game(&[*swap]).expect("a valid change");
                let changed = view(&other);
                let (cached, fresh) = (
                    asker.ask(&changed),
                    OneDecision::whole(&model, &changed).unwrap(),
                );
                assert_eq!(bits(&cached), bits(&fresh), "deal {n}, {swap:?}");
                assert_eq!(cached.most_likely(), fresh.most_likely());
                asked += 1;
            }
            // A changed hand can sort the other suits anew: one more order,
            // and every order once.
            let orders: Vec<_> = asker.seats.iter().map(|(o, _)| *o).collect();
            assert!((1..orders.len()).all(|i| !orders[..i].contains(&orders[i])));
            reordered += u32::from(orders.len() as u32 > game.legal_actions().len());
            if calls == 12 {
                break;
            }
        }
        assert!(
            calls == 12 && asked >= 100 && reordered >= 6,
            "{calls} king calls, {asked} asked, {reordered} with a new order"
        );
    }

    /// The playing network with a small belief network beside it.
    fn with_belief() -> Model {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/belief/net.safetensors");
        model()
            .with_belief(&std::fs::read(path).unwrap())
            .expect("loads")
    }

    /// Decisions of card play with a choice, and what the network plays.
    fn card_decisions(model: &Model, seeds: std::ops::Range<u64>, every: usize) -> Vec<Game> {
        let mut out = Vec::new();
        for n in seeds {
            let mut game = Game::new(&Deal::from_seed(n), Seat::ALL[(n % 4) as usize]);
            let mut step = 0;
            while game.phase() != Phase::Over {
                if game.phase() == Phase::Play && game.legal_actions().len() > 2 {
                    step += 1;
                    if step % every == 0 {
                        out.push(game.clone());
                    }
                }
                let action = OneDecision::whole(model, &view(&game))
                    .unwrap()
                    .most_likely();
                game.apply(action).unwrap();
            }
        }
        out
    }

    /// With a belief network the attribution gives the numbers of whole
    /// decisions, bit for bit, and those of the playing network alone.
    #[test]
    fn a_belief_network_does_not_change_the_attribution() {
        let (plain, with) = (model(), with_belief());
        let mut rows = 0;
        for game in card_decisions(&plain, 27_700..27_704, 7) {
            let seen = view(&game);
            let choice = OneDecision::whole(&plain, &seen).unwrap().most_likely();
            let got = attribution(&with, &seen, choice);
            assert_eq!(got, attribution(&plain, &seen, choice));
            let whole = |v: &BotView<'_>| pi(&OneDecision::whole(&with, v).unwrap(), choice);
            for row in &got {
                assert!((row.with - whole(&seen)).abs() < 1e-6);
                let sum: f64 = (row.replacements.iter())
                    .map(|&into| {
                        let swap = Swap {
                            out: row.card,
                            into,
                        };
                        whole(&view(&changed_hand(&seen, &[swap]).unwrap()))
                    })
                    .sum();
                assert!((row.without - sum / row.replacements.len() as f64).abs() < 1e-6);
                rows += 1;
            }
        }
        assert!(rows > 50, "{rows} rows");
    }

    /// The counterfactual is the one of whole decisions: where the full
    /// choice is asked, it is the bot's, by the belief network's guess.
    #[test]
    fn a_counterfactual_goes_by_the_belief_networks_guess() {
        let with = with_belief();
        let (mut found, mut asked) = (0, 0);
        for game in card_decisions(&with, 27_710..27_716, 5) {
            let seen = view(&game);
            let own = agent_action(&with, &seen);
            let Some(wanted) = seen.legal().iter().find(|a| *a != own) else {
                continue;
            };
            asked += 1;
            let mut runs = 0;
            let slow = candidates(&seen, wanted).into_iter().find(|&swap| {
                if runs == FULL_RUNS {
                    return false;
                }
                let game = changed_hand(&seen, &[swap]).unwrap();
                let changed = view(&game);
                let decision = OneDecision::whole(&with, &changed).unwrap();
                if !changed.legal().contains(wanted) || decision.most_likely() != wanted {
                    return false;
                }
                runs += 1;
                agent_choice(&decision, &changed) == wanted
            });
            assert_eq!(counterfactual(&with, &seen, wanted), slow);
            found += usize::from(slow.is_some());
        }
        assert!(asked > 20 && found > 5, "{found} of {asked}");
    }

    /// A changed hand is read without the guess, and the search refuses it.
    #[test]
    #[should_panic(expected = "read without the guess")]
    fn a_decision_without_the_guess_is_refused_by_the_search() {
        let with = with_belief();
        let game = card_decisions(&with, 27_700..27_701, 7).remove(0);
        let _ = agent_choice(&Asker::new(&with).ask(&view(&game)), &view(&game));
    }
}
