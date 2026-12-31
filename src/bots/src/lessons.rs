//! The lessons (spec 028): the tool that finds their steps in self-play,
//! and the check of a lesson file.
//!
//! **Finding (criterion 1).** Deal `d` of a run with seed `S` is
//! `arena::deal_of(S, d)` under the Default rules. The shipped model plays
//! all four seats with the search on even draws, as the app did before D384,
//! but in klop the rule bot makes the auction (reading 2). A decision of the learner's seat is a candidate of a topic
//! if [`spot`] says so and the move is clear (reading 3):
//!
//! 1. the network gives the played move at least [`MIN_SHARE`];
//! 2. on fresh draws of the hidden cards it beats the typical wrong move,
//!    the 95% interval above 0. The rule bot plays the draws out, but for
//!    the pagat the agent itself does ([`agent_gain`]);
//! 3. the shipped model with the app's draws and the other models of
//!    reading 8 play it too.
//!
//! [`spot`] reads the learner's [`BotView`] only, so no candidate rests on a
//! hidden card.
//!
//! **A lesson file** holds no text: the texts are in
//! `docs/lessons/028-texts.md`, and the app's own test asks that each step
//! has one. [`read_lesson`] replays the records and names what is wrong
//! (criterion 3); [`support`] asks a model about each step (criterion 4).

use std::ops::Range;
use std::sync::Arc;

use rayon::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use tarok_engine::record::Record;
use tarok_engine::{
    Action, Bonus, Card, CardSet, Contract, Deal, Game, Phase, PublicPartner, Rules, Seat,
};

use crate::arena::{deal_of, interval};
use crate::bid_labels::finish;
use crate::net::{ChoiceRule, Model, NetBot, exp_neg};
use crate::one_decision::{OneDecision, possible_partners};
use crate::play_choice::{agent_choice, view_stream};
use crate::random::{Key, Letter, mix};
use crate::redraw::{Redrawer, hidden_from_view};
use crate::rule_v0::{RuleBot, trick_winner};
use crate::search::{draw_stream, evaluate, paper_points};
use crate::view::{Bot, BotView};

/// The learner's seat: the app's `USER`, so the table needs no turning.
pub const LEARNER: Seat = Seat::ALL[0];

/// The model the app ships, as `src/app/src/model/shipped.ts` names it.
pub const SHIPPED: &str = "tarok-c6";

/// The network's least share for a taught move (reading 3).
pub const MIN_SHARE: f64 = 0.5;

/// The `format` field of a lesson file.
pub const FORMAT: &str = "tarok-lesson-1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Topic {
    /// "Štetje tarokov".
    Counting,
    /// "Kje je kralj?".
    King,
    /// "Varovanje monda".
    Mond,
    /// "Pagat ultimo".
    Pagat,
    /// "Klicana barva".
    CalledSuit,
    /// "Klop".
    Klop,
}

impl Topic {
    pub const ALL: [Topic; 6] = [
        Topic::Counting,
        Topic::King,
        Topic::Mond,
        Topic::Pagat,
        Topic::CalledSuit,
        Topic::Klop,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Topic::Counting => "counting",
            Topic::King => "king",
            Topic::Mond => "mond",
            Topic::Pagat => "pagat",
            Topic::CalledSuit => "called-suit",
            Topic::Klop => "klop",
        }
    }

    pub fn from_name(name: &str) -> Option<Topic> {
        Topic::ALL.into_iter().find(|t| t.name() == name)
    }
}

fn view_of(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

fn played(action: Action) -> Option<Card> {
    match action {
        Action::Play(card) => Some(card),
        _ => None,
    }
}

/// What the agent of `model` does at the decision of `view`, as in the app:
/// the search where the agent searches, else the network's most likely action.
pub fn choice_of(model: &Model, view: &BotView<'_>) -> Action {
    let decision = OneDecision::whole(model, view).expect("the network answers");
    agent_choice(&decision, view)
}

/// A decision that fits a topic: what kind of step it could be, and the
/// typical wrong move against the played one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub kind: &'static str,
    pub wrong: Action,
}

/// The likeliest action of `policy` besides `taught` that `fits`; the first
/// in a tie.
fn likeliest(
    policy: &[(Action, f64)],
    taught: Action,
    fits: impl Fn(Action) -> bool,
) -> Option<Action> {
    let mut best: Option<(Action, f64)> = None;
    for &(a, p) in policy {
        if a != taught && fits(a) && best.is_none_or(|(_, q)| p > q) {
            best = Some((a, p));
        }
    }
    best.map(|(a, _)| a)
}

/// Is the decision of `view`, where `taught` was played, one for `topic`?
/// `policy` is the network's: the wrong move is its likeliest action of the
/// other kind.
pub fn spot(
    topic: Topic,
    view: &BotView<'_>,
    taught: Action,
    policy: &[(Action, f64)],
) -> Option<Spot> {
    match topic {
        Topic::Counting => counting(view, taught, policy),
        Topic::King => king(view, taught, policy),
        Topic::Mond => mond(view, taught, policy),
        Topic::Pagat => pagat(view, taught, policy),
        Topic::CalledSuit => called_suit(view, taught, policy),
        Topic::Klop => klop(view, taught),
    }
}

fn is_tarok(action: Action) -> bool {
    played(action).is_some_and(Card::is_tarok)
}

/// Card play in a contract where card points decide.
fn points_play(view: &BotView<'_>) -> bool {
    view.public().phase() == Phase::Play
        && view
            .public()
            .contract()
            .is_some_and(|c| !c.is_negative() && c != Contract::Klop && !c.is_high())
}

fn leads(view: &BotView<'_>) -> bool {
    view.public().phase() == Phase::Play && view.public().current_trick().is_empty()
}

/// The lead of a tarok or of a suit, late, with few taroks out.
fn counting(view: &BotView<'_>, taught: Action, policy: &[(Action, f64)]) -> Option<Spot> {
    let out = (hidden_from_view(view.public(), view.own()) & CardSet::TAROKS).len();
    if !points_play(view) || !leads(view) || view.public().tricks().len() < 5 || out > 5 {
        return None;
    }
    let wrong = likeliest(policy, taught, |a| is_tarok(a) != is_tarok(taught))?;
    let kind = if is_tarok(taught) {
        "leads a tarok"
    } else {
        "leads a suit"
    };
    Some(Spot { kind, wrong })
}

/// The called king is not seen yet: what is led, and who gets points.
fn king(view: &BotView<'_>, taught: Action, policy: &[(Action, f64)]) -> Option<Spot> {
    let (public, own) = (view.public(), view.own());
    let king = public.called_king()?;
    if public.phase() != Phase::Play
        || public.partner() != PublicPartner::NotKnown
        || own.is_called_partner()
        || own.hand().contains(king)
        || !hidden_from_view(public, own).contains(king)
    {
        return None;
    }
    if leads(view) {
        let called = |a: Action| played(a).is_some_and(|c| c.suit() == king.suit());
        let wrong = likeliest(policy, taught, |a| called(a) != called(taught))?;
        let kind = match (called(taught), public.declarer() == Some(own.seat())) {
            (true, true) => "declarer leads the called suit",
            (false, true) => "declarer leads another card",
            (true, false) => "opponent leads the called suit",
            (false, false) => "opponent leads another card",
        };
        return Some(Spot { kind, wrong });
    }
    // Points to a seat whose side is not known for sure.
    let trick = public.current_trick();
    let winner = public.leader()?.plus(trick_winner(public, trick));
    if own.knows_side_of(winner).is_some() {
        return None;
    }
    let takes = |card: Card| {
        let mut full = trick.to_vec();
        full.push(card);
        trick_winner(public, &full) == trick.len()
    };
    let left = || {
        view.legal()
            .iter()
            .filter_map(played)
            .filter(|&c| !takes(c))
    };
    let most = left().map(Card::value).max()?;
    let least = left().map(Card::value).min()?;
    let card = played(taught)?;
    if most < least + 2 || takes(card) {
        return None;
    }
    let (kind, other) = match card.value() {
        v if v == most => ("gives points", least),
        v if v == least => ("keeps points", most),
        _ => return None,
    };
    let wrong = likeliest(policy, taught, |a| {
        played(a).is_some_and(|c| !takes(c) && c.value() == other)
    })?;
    Some(Spot { kind, wrong })
}

/// The learner holds the mond and the škis can still come.
fn mond(view: &BotView<'_>, taught: Action, policy: &[(Action, f64)]) -> Option<Spot> {
    let mond = Action::Play(Card::MOND);
    let out = hidden_from_view(view.public(), view.own());
    if !points_play(view) || !view.legal().contains(mond) || !out.contains(Card::SKIS) {
        return None;
    }
    if taught == mond {
        let wrong = likeliest(policy, taught, |_| true)?;
        return Some(Spot {
            kind: "plays the mond",
            wrong,
        });
    }
    let kind = if leads(view) {
        "leads another card"
    } else {
        "keeps the mond"
    };
    Some(Spot { kind, wrong: mond })
}

/// Pagat ultimo: announced or not, and after that attacked or defended.
fn pagat(view: &BotView<'_>, taught: Action, policy: &[(Action, f64)]) -> Option<Spot> {
    let (public, own) = (view.public(), view.own());
    let announce = Action::Announce(Bonus::PagatUltimo);
    if public.phase() == Phase::Announcements {
        if !view.legal().contains(announce) || !own.hand().contains(Card::PAGAT) {
            return None;
        }
        if taught == announce {
            return Some(Spot {
                kind: "announces",
                wrong: Action::Done,
            });
        }
        // A question only with taroks enough to think of it.
        return ((own.hand() & CardSet::TAROKS).len() >= 8).then_some(Spot {
            kind: "does not announce",
            wrong: announce,
        });
    }
    let by = public.announced(Bonus::PagatUltimo)?;
    if !leads(view) {
        return None;
    }
    let kind = if own.hand().contains(Card::PAGAT) {
        "defends"
    } else if own.knows_side_of(by)? != own.knows_side_of(own.seat())? {
        "attacks"
    } else {
        return None;
    };
    let wrong = likeliest(policy, taught, |a| is_tarok(a) != is_tarok(taught))?;
    Some(Spot { kind, wrong })
}

/// An opponent of the declarer leads and holds the called suit.
fn called_suit(view: &BotView<'_>, taught: Action, policy: &[(Action, f64)]) -> Option<Spot> {
    let (public, own) = (view.public(), view.own());
    let suit = public.called_suit()?;
    if !leads(view) || public.declarer() == Some(own.seat()) || own.is_called_partner() {
        return None;
    }
    let called = |a: Action| played(a).is_some_and(|c| c.suit() == Some(suit));
    let wrong = likeliest(policy, taught, |a| called(a) != called(taught))?;
    let kind = if called(taught) {
        "leads the called suit"
    } else {
        "leads another card"
    };
    Some(Spot { kind, wrong })
}

/// Klop: the highest or the lowest legal card of the played suit.
fn klop(view: &BotView<'_>, taught: Action) -> Option<Spot> {
    if view.public().phase() != Phase::Play || view.public().contract() != Some(Contract::Klop) {
        return None;
    }
    let card = played(taught)?;
    // In rising slots: from the lowest card to the highest.
    let row: Vec<Card> = view
        .legal()
        .iter()
        .filter_map(played)
        .filter(|c| c.suit() == card.suit())
        .collect();
    let (low, high) = (*row.first()?, *row.last()?);
    if low == high {
        None
    } else if card == high {
        Some(Spot {
            kind: "lets the high card go",
            wrong: Action::Play(low),
        })
    } else if card == low {
        Some(Spot {
            kind: "keeps the high card",
            wrong: Action::Play(high),
        })
    } else {
        None
    }
}

/// One clear move of the learner's seat.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub topic: Topic,
    pub kind: &'static str,
    /// The number of the deal in the run.
    pub deal: u64,
    /// The index of the decision in the record.
    pub decision: usize,
    pub taught: Action,
    pub wrong: Action,
    /// The network's share of the taught move.
    pub share: f64,
    /// The taught move minus the wrong one on the check's draws, in
    /// relative points, and its standard error.
    pub gain: f64,
    pub error: f64,
    /// What the network believes of the three other seats being the one
    /// teammate, by seat; 0 for the learner. For the person who writes the
    /// text: no text may state it as a fact.
    pub teammate: [f64; 4],
    /// The game record as JSON.
    pub record: String,
}

/// What a run gives.
#[derive(Clone, Debug)]
pub struct Found {
    pub seed: u64,
    pub deals: Range<u64>,
    pub play_draws: usize,
    pub check_draws: usize,
    pub agent_draws: usize,
    /// The search of the agent that was asked for the taught move.
    pub agent: String,
    pub candidates: Vec<Candidate>,
}

/// The search of one run.
pub struct Finder {
    pub shipped: Arc<Model>,
    /// The models that must play the taught move too (reading 8).
    pub also: Vec<Arc<Model>>,
    pub topics: Vec<Topic>,
    pub seed: u64,
    /// Even draws per card in the self-play. The move of a candidate is
    /// always asked again as the app's agent chooses ([`choice_of`]), so a run
    /// from before D384 can give other candidates.
    pub play_draws: usize,
    /// Fresh draws for the check against the wrong move.
    pub check_draws: usize,
    /// The same for a topic whose draws the agent plays out itself.
    pub agent_draws: usize,
}

/// `taught` minus `wrong` when the agent itself plays every seat to the end,
/// on `draws` draws of the hidden cards, and the standard error. Its search
/// takes [`crate::bid_labels::BID_DRAWS`] draws a card, not the app's 128: a
/// whole deal is played for each number. The rule bot
/// throws an announced pagat away, so its playouts say nothing about one.
/// `None` if fewer than half the draws could be made.
pub fn agent_gain(
    model: &Arc<Model>,
    view: &BotView<'_>,
    taught: Action,
    wrong: Action,
    draws: usize,
    stream: u64,
) -> Option<(f64, f64)> {
    let mut redrawer = Redrawer::from_view(view.public(), view.own());
    let mut differences = Vec::with_capacity(draws);
    for t in 0..4 * draws as u64 {
        if differences.len() == draws {
            break;
        }
        let Ok(drawn) = redrawer.draw(draw_stream(stream, t)) else {
            continue;
        };
        let [a, b] = [taught, wrong].map(|action| {
            let mut game = drawn.game.clone();
            game.apply(action).expect("a legal action of the seat");
            paper_points(&finish(model, game, &mut Vec::new()), view.seat())
        });
        differences.push(a - b);
    }
    if 2 * differences.len() < draws {
        return None;
    }
    Some(mean_and_error(&differences))
}

fn mean_and_error(differences: &[f64]) -> (f64, f64) {
    let i = interval(differences);
    (i.mean, i.sd / (differences.len() as f64).sqrt())
}

/// The network's belief that each seat is the one teammate, by seat.
fn teammate(decision: &OneDecision, view: &BotView<'_>) -> [f64; 4] {
    // After the logits, the q and the ten value outputs (`net::pack`).
    const PARTNER: usize = 330;
    let possible = possible_partners(view.public(), view.own());
    let out = decision.outputs();
    let logits: [f64; 4] = std::array::from_fn(|i| f64::from(out[PARTNER + i]));
    let max = (0..4)
        .filter(|&i| possible[i])
        .map(|i| logits[i])
        .fold(f64::NEG_INFINITY, f64::max);
    let weights: [f64; 4] = std::array::from_fn(|i| {
        if possible[i] {
            exp_neg(logits[i] - max)
        } else {
            0.0
        }
    });
    let total: f64 = weights.iter().sum();
    let mut by_seat = [0.0; 4];
    for (i, w) in weights.into_iter().enumerate() {
        by_seat[view.seat().plus(i).index()] = w / total;
    }
    by_seat
}

impl Finder {
    /// The deals `deals` of the run, in their order for any number of
    /// threads.
    pub fn run(&self, deals: Range<u64>) -> Found {
        let each: Vec<Vec<Candidate>> = deals
            .clone()
            .into_par_iter()
            .map(|d| self.deal(d))
            .collect();
        Found {
            seed: self.seed,
            deals,
            play_draws: self.play_draws,
            check_draws: self.check_draws,
            agent_draws: self.agent_draws,
            agent: ChoiceRule::agent_of(&self.shipped).name(),
            candidates: each.into_iter().flatten().collect(),
        }
    }

    /// The candidates of one deal: of the agent's game, and of the game that
    /// the rule bot's auction leads to, if that is klop.
    fn deal(&self, d: u64) -> Vec<Candidate> {
        let (seed, deal, dealer) = deal_of(self.seed, d);
        let mut out = Vec::new();
        for klop in [false, true] {
            let topics: Vec<Topic> = self
                .topics
                .iter()
                .copied()
                .filter(|&t| (t == Topic::Klop) == klop)
                .collect();
            if topics.is_empty() {
                continue;
            }
            if let Some(game) = self.play(&deal, dealer, d, klop) {
                let record = Record::of_game(seed, &game).expect("a finished game");
                out.extend(self.candidates(&topics, d, &deal, &game, &record.to_json()));
            }
        }
        out
    }

    /// The deal played to its end. With `klop` the rule bot bids, and a deal
    /// that does not end in klop is dropped.
    fn play(&self, deal: &Deal, dealer: Seat, d: u64, klop: bool) -> Option<Game> {
        let mut game = Game::with_rules(deal, dealer, [0; 4], Rules::DEFAULT);
        let draws = u16::try_from(self.play_draws).expect("a small number of draws");
        let mut bots = Seat::ALL.map(|seat| {
            let key = Key {
                seed: self.seed,
                deal: d,
                seat: seat.index() as u8,
                letter: Letter::A,
            };
            let rule = ChoiceRule::SearchWith(draws);
            NetBot::with_rule(Arc::clone(&self.shipped), key, rule)
        });
        let mut auction = RuleBot::new();
        while game.phase() != Phase::Over {
            let klopless = game.phase() == Phase::ContractChoice
                || game
                    .public()
                    .contract()
                    .is_some_and(|c| c != Contract::Klop);
            if klop && klopless {
                return None;
            }
            let seat = game.to_act().expect("a seat to act");
            let view = view_of(&game);
            let action = if klop && game.phase() == Phase::Bidding {
                auction.act(&view).action
            } else {
                bots[seat.index()].act(&view).action
            };
            game.apply(action).expect("a legal action");
        }
        Some(game)
    }

    /// The candidates of a finished game.
    fn candidates(
        &self,
        topics: &[Topic],
        d: u64,
        deal: &Deal,
        whole: &Game,
        record: &str,
    ) -> Vec<Candidate> {
        let public = whole.public();
        let mut game = Game::with_rules(deal, public.dealer(), public.radelci(), public.rules());
        let mut out = Vec::new();
        for (decision, taught) in whole.full().actions().enumerate() {
            if game.to_act() == Some(LEARNER) && game.legal_actions().len() > 1 {
                for clear in self.clear(topics, &view_of(&game), taught) {
                    out.push(Candidate {
                        deal: d,
                        decision,
                        record: record.to_string(),
                        ..clear
                    });
                }
            }
            game.apply(taught).expect("the game's own action");
        }
        out
    }

    /// The topics for which `taught` is a clear move at `view`. The place in
    /// the run is left empty.
    fn clear(&self, topics: &[Topic], view: &BotView<'_>, taught: Action) -> Vec<Candidate> {
        let decision = OneDecision::whole(&self.shipped, view).expect("the network answers");
        let policy = decision.probabilities();
        let share = policy
            .iter()
            .find(|(a, _)| *a == taught)
            .map_or(0.0, |p| p.1);
        if share < MIN_SHARE {
            return Vec::new();
        }
        let spots: Vec<(Topic, Spot)> = topics
            .iter()
            .filter_map(|&t| Some((t, spot(t, view, taught, &policy)?)))
            .collect();
        // Asked before the playouts: those of the agent take longer.
        let agree = !spots.is_empty()
            && std::iter::once(&self.shipped)
                .chain(&self.also)
                .all(|m| choice_of(m, view) == taught);
        if !agree {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (topic, Spot { kind, wrong }) in spots {
            let Some((gain, error)) = self.gain(topic, view, taught, wrong) else {
                continue;
            };
            if gain - 1.96 * error > 0.0 {
                out.push(Candidate {
                    topic,
                    kind,
                    deal: 0,
                    decision: 0,
                    taught,
                    wrong,
                    share,
                    gain,
                    error,
                    teammate: teammate(&decision, view),
                    record: String::new(),
                });
            }
        }
        out
    }

    /// `taught` minus `wrong` on draws that the choice did not use, and the
    /// standard error. `None` if fewer than half the draws could be made.
    fn gain(
        &self,
        topic: Topic,
        view: &BotView<'_>,
        taught: Action,
        wrong: Action,
    ) -> Option<(f64, f64)> {
        let fresh = mix(view_stream(view) ^ 0x1E55_0000_0000_0028);
        if topic == Topic::Pagat {
            return agent_gain(&self.shipped, view, taught, wrong, self.agent_draws, fresh);
        }
        let eval = evaluate(view, &[taught, wrong], self.check_draws, fresh);
        if 2 * eval.draws() < self.check_draws {
            return None;
        }
        let differences: Vec<f64> = eval.values[0]
            .iter()
            .zip(&eval.values[1])
            .map(|(a, b)| a - b)
            .collect();
        Some(mean_and_error(&differences))
    }
}

impl Found {
    /// The file of a run: the records once each, and the candidates.
    pub fn to_json(&self) -> Value {
        let mut records: Vec<&str> = Vec::new();
        let candidates: Vec<Value> = self
            .candidates
            .iter()
            .map(|c| {
                let known = records.iter().rposition(|r| *r == c.record);
                let record = known.unwrap_or_else(|| {
                    records.push(&c.record);
                    records.len() - 1
                });
                json!({
                    "topic": c.topic.name(),
                    "kind": c.kind,
                    "deal": c.deal,
                    "record": record,
                    "decision": c.decision,
                    "taught": c.taught.slot(),
                    "wrong": c.wrong.slot(),
                    "share": c.share,
                    "gain": c.gain,
                    "error": c.error,
                    "teammate": c.teammate,
                    "position": position(c),
                })
            })
            .collect();
        let records: Vec<Value> = records
            .iter()
            .map(|r| serde_json::from_str(r).expect("a record is JSON"))
            .collect();
        json!({
            "engine_version": tarok_engine::VERSION,
            "seed": self.seed,
            "deals": [self.deals.start, self.deals.end],
            "play_draws": self.play_draws,
            "check_draws": self.check_draws,
            "agent_draws": self.agent_draws,
            // Who was asked for the taught move (D384).
            "agent": self.agent,
            "candidates": candidates,
            "records": records,
        })
    }
}

/// The position as the learner sees it, for the person who writes the text.
fn position(c: &Candidate) -> Value {
    let record = Record::from_json(&c.record).expect("a record");
    let game = before(&record, c.decision).expect("a record that replays");
    let (public, own) = (game.public(), game.private(LEARNER));
    let names = |cards: &[Card]| {
        cards
            .iter()
            .map(|c| format!("{:?}", c.face()))
            .collect::<Vec<_>>()
    };
    let hand: Vec<Card> = own.hand().iter().collect();
    json!({
        "contract": public.contract().map(|c| format!("{c:?}")),
        "declarer": public.declarer().map(Seat::index),
        "called": public.called_king().map(|c| names(&[c])),
        "is_called_partner": own.is_called_partner(),
        "trick": public.tricks().len() + 1,
        "hand": names(&hand),
        "leader": public.leader().map(Seat::index),
        "table": names(public.current_trick()),
        "taroks_out": (hidden_from_view(public, own) & CardSet::TAROKS).len(),
        "tricks": public.tricks().iter().map(|t| json!({
            "leader": t.leader.index(),
            "cards": names(&t.cards),
            "winner": t.winner.index(),
        })).collect::<Vec<_>>(),
        "taught": format!("{:?}", c.taught),
        "wrong": format!("{:?}", c.wrong),
    })
}

/// The game of `record` before its decision `k`.
fn before(record: &Record, k: usize) -> Result<Game, String> {
    let bad = |e: &dyn std::fmt::Display| format!("the record: {e}");
    let whole = record.replay().map_err(|e| bad(&e))?;
    let deal = record.deal().map_err(|e| bad(&e))?;
    let public = whole.public();
    let mut game = Game::with_rules(&deal, public.dealer(), public.radelci(), public.rules());
    for action in whole.full().actions().take(k) {
        game.apply(action).expect("the record replays");
    }
    Ok(game)
}

/// What a step asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// "Koliko tarokov je še zunaj?" The right number comes from the app's
    /// `facts`, never from the file (criterion 6a).
    TaroksOut,
    /// A move, with the typical wrong one.
    Move { wrong: Action },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// The index of the decision in its record.
    pub decision: usize,
    pub ask: Ask,
}

#[derive(Clone, Debug)]
pub struct LessonDeal {
    pub record: Record,
    pub steps: Vec<Step>,
}

/// A lesson file that passed the check.
#[derive(Clone, Debug)]
pub struct Lesson {
    pub id: String,
    pub model: String,
    pub deals: Vec<LessonDeal>,
}

impl Lesson {
    pub fn steps(&self) -> usize {
        self.deals.iter().map(|d| d.steps.len()).sum()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileStep {
    decision: usize,
    ask: String,
    wrong: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileDeal {
    record: Value,
    steps: Vec<FileStep>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    format: String,
    id: String,
    engine_version: String,
    model: String,
    rules: String,
    deals: Vec<FileDeal>,
}

/// Reads a lesson file and checks it (criterion 3). The error names the
/// deal and the step.
pub fn read_lesson(text: &str) -> Result<Lesson, String> {
    let file: File = serde_json::from_str(text).map_err(|e| format!("not a lesson: {e}"))?;
    if file.format != FORMAT {
        return Err(format!(
            "the format is \"{}\", not \"{FORMAT}\"",
            file.format
        ));
    }
    let rules = crate::arena::rules_arg(&file.rules).map_err(|e| format!("the rules: {e}"))?;
    if file.deals.is_empty() {
        return Err("no deal".into());
    }
    let mut deals = Vec::new();
    for (i, d) in file.deals.iter().enumerate() {
        let deal = read_deal(d, rules, &file.engine_version)
            .map_err(|why| format!("deal {}: {why}", i + 1))?;
        deals.push(deal);
    }
    Ok(Lesson {
        id: file.id,
        model: file.model,
        deals,
    })
}

fn read_deal(d: &FileDeal, rules: Rules, engine_version: &str) -> Result<LessonDeal, String> {
    let record =
        Record::from_json(&d.record.to_string()).map_err(|e| format!("the record: {e}"))?;
    let game = record.replay().map_err(|e| format!("the record: {e}"))?;
    if game.public().rules() != rules {
        return Err("the record was played under other rules than the lesson's".into());
    }
    if record.engine_version != engine_version {
        return Err(format!("the record is of engine {}", record.engine_version));
    }
    if d.steps.is_empty() {
        return Err("no step".into());
    }
    let mut steps: Vec<Step> = Vec::new();
    for (n, s) in d.steps.iter().enumerate() {
        let step = read_step(s, &record).map_err(|why| format!("step {}: {why}", n + 1))?;
        // A number comes before the move of the same decision.
        let rises = steps.last().is_none_or(|last| {
            last.decision < step.decision
                || (last.decision == step.decision
                    && last.ask == Ask::TaroksOut
                    && step.ask != Ask::TaroksOut)
        });
        if !rises {
            return Err(format!(
                "step {}: the steps are not in the order of the deal",
                n + 1
            ));
        }
        steps.push(step);
    }
    Ok(LessonDeal { record, steps })
}

fn read_step(s: &FileStep, record: &Record) -> Result<Step, String> {
    let Some(decision) = record.decisions.get(s.decision) else {
        return Err(format!("no decision {} in the record", s.decision));
    };
    if usize::from(decision.seat) != LEARNER.index() || decision.legal.len() < 2 {
        return Err("not the learner's decision, or one with a single move".into());
    }
    let ask = match (s.ask.as_str(), s.wrong) {
        ("taroksOut", None) => Ask::TaroksOut,
        ("move", Some(slot)) => {
            let legal = decision.legal.iter().any(|&l| usize::from(l) == slot);
            let wrong = Action::from_slot(slot)
                .filter(|_| legal && usize::from(decision.chosen) != slot)
                .ok_or("the wrong move is not legal, or is the stored one")?;
            Ask::Move { wrong }
        }
        (other, _) => return Err(format!("cannot ask \"{other}\" so")),
    };
    Ok(Step {
        decision: s.decision,
        ask,
    })
}

/// One step that asks for a move, and what a model does there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Support {
    /// The deal of the lesson, from 0, and the decision in its record.
    pub deal: usize,
    pub decision: usize,
    pub taught: Action,
    pub plays: Action,
    /// The network's share of the taught move.
    pub share: f64,
}

impl Support {
    /// The model plays the taught move. The half of reading 3 is asked of the
    /// network when a step is chosen, not of every later model.
    pub fn holds(&self) -> bool {
        self.plays == self.taught
    }
}

/// What `model` does at each step of `lesson` that asks for a move
/// (criterion 4).
pub fn support(lesson: &Lesson, model: &Model) -> Result<Vec<Support>, String> {
    let mut out = Vec::new();
    for (i, d) in lesson.deals.iter().enumerate() {
        for step in d.steps.iter().filter(|s| s.ask != Ask::TaroksOut) {
            let game = before(&d.record, step.decision)?;
            let view = view_of(&game);
            let slot = usize::from(d.record.decisions[step.decision].chosen);
            let taught = Action::from_slot(slot).expect("a record that replays");
            let share = OneDecision::whole(model, &view)
                .map_err(|e| e.to_string())?
                .probabilities()
                .into_iter()
                .find(|(a, _)| *a == taught)
                .map_or(0.0, |p| p.1);
            out.push(Support {
                deal: i,
                decision: step.decision,
                taught,
                plays: choice_of(model, &view),
                share,
            });
        }
    }
    Ok(out)
}
