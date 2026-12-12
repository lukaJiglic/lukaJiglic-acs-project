//! E2: the loss of a decision (spec 033, criteria 5 and 6; reading 2;
//! D256).
//!
//! A position is a decision of the model's self-play with more than one
//! legal action. Its kind is one of six: bids (with the choice of the
//! contract), king calls, talon picks, discards, claims and kontras (the
//! round of announcements), card plays. The *chosen* action is the model's
//! most likely one in the true view.
//!
//! At a position the cards hidden from the seat are redrawn R times
//! (`redraw`), the same redraws for every action. On each, each candidate
//! action is played and the deal finished by a *finisher* (in the binary:
//! the model in all four seats by its most likely choice). An action's
//! value on a redraw is the seat's paper reward × 50, E1's unit. With more
//! legal actions than the cap, the candidates are the most likely ones by
//! the model's policy; the chosen one is always among them.
//!
//! **The loss** (reading 2) is the best candidate's mean minus the chosen
//! one's, on all redraws: never below zero. Picking the best on the same
//! redraws that measure it biases the loss up, so a second, cross-fitted
//! loss is given: the best picked on one half of the redraws and measured
//! on the other, the halves swapped and averaged (as spec 038 part 1). It
//! can fall below zero and is biased down. The playout noise is given as
//! the standard error of the paired difference of the best and the chosen
//! action over the redraws.
//!
//! Like the rest of the evaluation suite, this file reads the whole game:
//! it measures games and plays no seat.

use std::sync::Arc;

use serde_json::{Value, json};

use tarok_engine::encode::N_ACTIONS;
use tarok_engine::{Action, Game, Phase, Seat};

use crate::net::{ChoiceRule, Model, NetBot, probabilities};
use crate::random::{Key, Letter, mix};
use crate::redraw::Redrawer;
use crate::view::{Bot, BotView};

/// The six kinds of decision of criterion 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Bid,
    KingCall,
    TalonPick,
    Discard,
    Announcement,
    Card,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Bid,
        Kind::KingCall,
        Kind::TalonPick,
        Kind::Discard,
        Kind::Announcement,
        Kind::Card,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Kind::Bid => "bids",
            Kind::KingCall => "king calls",
            Kind::TalonPick => "talon picks",
            Kind::Discard => "discards",
            Kind::Announcement => "claims and kontras",
            Kind::Card => "card plays",
        }
    }

    /// The kind of a decision in `phase`; `None` once the deal is over.
    pub const fn of(phase: Phase) -> Option<Kind> {
        Some(match phase {
            Phase::Bidding | Phase::ContractChoice => Kind::Bid,
            Phase::KingCall => Kind::KingCall,
            Phase::TalonPick => Kind::TalonPick,
            Phase::Discard => Kind::Discard,
            Phase::Announcements => Kind::Announcement,
            Phase::Play => Kind::Card,
            Phase::Over => return None,
        })
    }
}

/// One position of E2.
#[derive(Clone, Debug)]
pub struct Position {
    pub kind: Kind,
    /// The deal number in the self-play, and the index of the action in it.
    pub deal: u64,
    pub step: usize,
    /// The true game before the decision.
    pub game: Game,
    pub seat: Seat,
}

/// The decisions of a game with more than one legal action, in order.
pub fn decisions(deal: u64, game: &Game) -> Vec<Position> {
    let public = game.public();
    let mut g = Game::with_rules(
        &crate::team_play::start_deal(game),
        public.dealer(),
        public.radelci(),
        public.rules(),
    );
    let mut out = Vec::new();
    for (step, action) in game.full().actions().enumerate() {
        if g.legal_actions().len() > 1 {
            let seat = g.to_act().expect("a seat to act");
            let kind = Kind::of(g.phase()).expect("a decision before the end");
            out.push(Position {
                kind,
                deal,
                step,
                game: g.clone(),
                seat,
            });
        }
        g.apply(action).expect("the game's own action");
    }
    out
}

/// The fixed set of positions: per deal and kind, one of the deal's
/// decisions of that kind (picked by `seed`), until each kind has
/// `per_kind`. Deals in the order given.
pub fn sample_positions(games: &[(u64, Game)], per_kind: usize, seed: u64) -> Vec<Position> {
    let mut out = Vec::new();
    let mut taken = [0usize; 6];
    for (d, game) in games {
        let all = decisions(*d, game);
        for (k, kind) in Kind::ALL.iter().enumerate() {
            if taken[k] >= per_kind {
                continue;
            }
            let of_kind: Vec<&Position> = all.iter().filter(|p| p.kind == *kind).collect();
            if of_kind.is_empty() {
                continue;
            }
            let pick = mix(seed ^ mix(*d ^ ((k as u64 + 1) << 40))) % of_kind.len() as u64;
            out.push(of_kind[pick as usize].clone());
            taken[k] += 1;
        }
        if taken.iter().all(|&t| t >= per_kind) {
            break;
        }
    }
    out
}

/// A fresh net bot for a seat of deal `deal`.
fn net_bot(model: &Arc<Model>, deal: u64, seat: Seat, rule: ChoiceRule) -> NetBot {
    let key = Key {
        seed: 0,
        deal,
        seat: seat.index() as u8,
        letter: Letter::A,
    };
    NetBot::with_rule(Arc::clone(model), key, rule)
}

/// The model's choice at a position by its most likely action, and its
/// policy over the legal actions, most likely first.
pub fn model_choice(model: &Arc<Model>, p: &Position) -> (Action, Vec<(Action, f64)>) {
    let g = &p.game;
    let view = BotView::new(g.public(), g.private(p.seat), g.legal_actions());
    let chosen = net_bot(model, p.deal, p.seat, ChoiceRule::LikelyEverywhere)
        .act(&view)
        .action;
    let out = net_bot(model, p.deal, p.seat, ChoiceRule::LikelyEverywhere)
        .outputs(&view)
        .expect("the network reads the engine's encoding");
    let mut policy: Vec<(Action, f64)> = probabilities(&out[..N_ACTIONS], g.legal_actions())
        .into_iter()
        .map(|(slot, prob)| (Action::from_slot(slot).expect("a legal slot"), prob))
        .collect();
    policy.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.slot().cmp(&b.0.slot())));
    (chosen, policy)
}

/// The candidates: the chosen action, then the most likely others, at
/// most `cap` in all.
pub fn candidates(chosen: Action, policy: &[(Action, f64)], cap: usize) -> Vec<Action> {
    let mut out = vec![chosen];
    for &(a, _) in policy {
        if out.len() >= cap {
            break;
        }
        if a != chosen {
            out.push(a);
        }
    }
    out
}

/// The finisher: the game after the action, and the seat; the seat's value.
pub type Finish<'a> = dyn Fn(&Game, Seat) -> f64 + Sync + 'a;

/// The values of the actions at a position: `values[action][redraw]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Values {
    pub actions: Vec<Action>,
    pub values: Vec<Vec<f64>>,
}

/// Redraws the position `draws` times from stream `stream` and plays each
/// action on every redraw. Failed redraws are skipped, up to four times
/// `draws` tries; `None` if not enough are made.
pub fn action_values(
    game: &Game,
    seat: Seat,
    actions: &[Action],
    draws: usize,
    stream: u64,
    finish: &Finish<'_>,
) -> Option<Values> {
    let mut redrawer = Redrawer::new(game, seat);
    let mut values = vec![Vec::with_capacity(draws); actions.len()];
    let mut made = 0;
    let mut tries = 0u64;
    while made < draws {
        if tries >= 4 * draws as u64 {
            return None;
        }
        let r = redrawer.draw(mix(stream ^ mix(tries)));
        tries += 1;
        let Ok(r) = r else { continue };
        for (i, &action) in actions.iter().enumerate() {
            let mut g = r.game.clone();
            g.apply(action).expect("a legal action of the position");
            values[i].push(finish(&g, seat));
        }
        made += 1;
    }
    Some(Values {
        actions: actions.to_vec(),
        values,
    })
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// The index of the best action on the redraws `on`; the first on a tie.
fn best_on(v: &Values, on: std::ops::Range<usize>) -> usize {
    let mut best = 0;
    let mut top = f64::NEG_INFINITY;
    for i in 0..v.actions.len() {
        let m = mean(&v.values[i][on.clone()]);
        if m > top {
            top = m;
            best = i;
        }
    }
    best
}

/// The loss of the action at index `chosen` (reading 2): the best mean
/// minus the chosen one's, on all redraws; with the index of the best.
pub fn loss(v: &Values, chosen: usize) -> (f64, usize) {
    let n = v.values[0].len();
    let b = best_on(v, 0..n);
    (mean(&v.values[b]) - mean(&v.values[chosen]), b)
}

/// The cross-fitted loss of the action at index `chosen`.
pub fn cross_fit_loss(v: &Values, chosen: usize) -> f64 {
    let n = v.values[0].len();
    let h = n / 2;
    [(0..h, h..n), (h..n, 0..h)]
        .into_iter()
        .map(|(pick, measure)| {
            let b = best_on(v, pick);
            (mean(&v.values[b][measure.clone()]) - mean(&v.values[chosen][measure])) / 2.0
        })
        .sum()
}

/// The standard error of the mean of the paired difference of actions
/// `a` and `b` over the redraws.
pub fn paired_se(v: &Values, a: usize, b: usize) -> f64 {
    let d: Vec<f64> = v.values[a]
        .iter()
        .zip(&v.values[b])
        .map(|(x, y)| x - y)
        .collect();
    let n = d.len() as f64;
    if n < 2.0 {
        return f64::NAN;
    }
    let m = mean(&d);
    let var = d.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0);
    (var / n).sqrt()
}

/// The measures of one position.
#[derive(Clone, Debug, PartialEq)]
pub struct PositionLoss {
    pub kind: Kind,
    pub deal: u64,
    pub step: usize,
    pub seat: Seat,
    pub legal: usize,
    pub chosen: Action,
    pub best: Action,
    pub actions: Vec<Action>,
    pub means: Vec<f64>,
    pub draws: usize,
    /// Reading 2: best mean minus chosen mean, never below zero.
    pub loss: f64,
    pub loss_cross: f64,
    /// The playout noise: the standard error of best minus chosen.
    pub noise: f64,
}

/// Measures the loss of `chosen` at a position, among `actions` (the
/// chosen one first).
pub fn measure(
    p: &Position,
    chosen: Action,
    actions: &[Action],
    draws: usize,
    stream: u64,
    finish: &Finish<'_>,
) -> Option<PositionLoss> {
    let v = action_values(&p.game, p.seat, actions, draws, stream, finish)?;
    let c = actions
        .iter()
        .position(|&a| a == chosen)
        .expect("the chosen action is a candidate");
    let (loss, b) = loss(&v, c);
    Some(PositionLoss {
        kind: p.kind,
        deal: p.deal,
        step: p.step,
        seat: p.seat,
        legal: p.game.legal_actions().len() as usize,
        chosen,
        best: actions[b],
        actions: actions.to_vec(),
        means: v.values.iter().map(|x| mean(x)).collect(),
        draws: v.values[0].len(),
        loss,
        loss_cross: cross_fit_loss(&v, c),
        noise: paired_se(&v, b, c),
    })
}

/// The model in all four seats by its most likely choice, to the end; the
/// seat's paper reward × 50.
pub fn model_finish(model: &Arc<Model>, game: &Game, seat: Seat) -> f64 {
    crate::team_cost::playout_value(game, seat, &mut |s| {
        Box::new(net_bot(model, 0, s, ChoiceRule::LikelyEverywhere))
    })
}

/// Mean and standard error, clustered by deal (Liang and Zeger's sandwich
/// with the factor G / (G - 1)).
pub fn mean_se(v: &[(u64, f64)]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().map(|x| x.1).sum::<f64>() / n;
    let mut clusters: std::collections::BTreeMap<u64, f64> = std::collections::BTreeMap::new();
    for &(d, x) in v {
        *clusters.entry(d).or_default() += x - m;
    }
    let g = clusters.len() as f64;
    if g < 2.0 {
        return (m, f64::NAN);
    }
    let ss: f64 = clusters.values().map(|e| e * e).sum();
    (m, (g / (g - 1.0) * ss).sqrt() / n)
}

/// The words of a position for the table of the worst ones.
pub fn loss_row(l: &PositionLoss) -> Value {
    json!({
        "deal": l.deal,
        "step": l.step,
        "seat": l.seat.index(),
        "legal": l.legal,
        "chosen": format!("{:?}", l.chosen),
        "best": format!("{:?}", l.best),
        "loss": l.loss,
        "loss_cross_fitted": l.loss_cross,
        "noise": l.noise,
        "means": l.actions.iter().zip(&l.means)
            .map(|(a, m)| json!({"action": format!("{a:?}"), "mean": m}))
            .collect::<Vec<_>>(),
    })
}

pub fn loss_stats(v: &[(u64, f64)]) -> Value {
    if v.len() < 2 {
        return json!({"n": v.len(), "mean": v.first().map(|x| x.1)});
    }
    let (m, se) = mean_se(v);
    json!({"n": v.len(), "mean": m, "se": se, "low": m - 1.96 * se, "high": m + 1.96 * se})
}

/// The numbers of one kind (criterion 6).
pub fn kind_block(kind: Kind, losses: &[&PositionLoss]) -> Value {
    let col =
        |f: fn(&PositionLoss) -> f64| losses.iter().map(|l| (l.deal, f(l))).collect::<Vec<_>>();
    let over5 = losses.iter().filter(|l| l.loss > 5.0).count();
    let over5_cross = losses.iter().filter(|l| l.loss_cross > 5.0).count();
    let chosen_best = losses.iter().filter(|l| l.chosen == l.best).count();
    let mut worst: Vec<&&PositionLoss> = losses.iter().collect();
    worst.sort_by(|a, b| b.loss.total_cmp(&a.loss).then(a.deal.cmp(&b.deal)));
    let n = losses.len().max(1) as f64;
    json!({
        "kind": kind.name(),
        "positions": losses.len(),
        "loss": loss_stats(&col(|l| l.loss)),
        "loss_cross_fitted": loss_stats(&col(|l| l.loss_cross)),
        "mean_noise": losses.iter().map(|l| l.noise).sum::<f64>() / n,
        "share_over_5": over5 as f64 / n,
        "share_over_5_cross_fitted": over5_cross as f64 / n,
        "share_chosen_is_best": chosen_best as f64 / n,
        "mean_candidates": losses.iter().map(|l| l.actions.len()).sum::<usize>() as f64 / n,
        "mean_legal": losses.iter().map(|l| l.legal).sum::<usize>() as f64 / n,
        "worst_ten": worst.iter().take(10).map(|l| loss_row(l)).collect::<Vec<_>>(),
    })
}
