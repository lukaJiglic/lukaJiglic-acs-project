//! The playout bot (spec 033, criterion 16; D251; reading 4).
//!
//! At each decision with more than one legal action it redraws the cards
//! hidden from its seat ([`Redrawer::from_view`]: its own view only), plays
//! each candidate action on every draw and finishes the deal with `rule-v0`
//! in all four seats. It takes the action with the best mean of its seat's
//! paper reward × 50 (its side's score, E1's unit). Every action uses the
//! same draws.
//!
//! **The budget** is fixed per decision: the redraws per action, and a cap
//! on the actions. With more legal actions than the cap, the actions are
//! taken in `rule-v0`'s order: `rule-v0` is asked again with its earlier
//! answers taken out of the legal set. `rule-v0`'s own choice is always a
//! candidate, and a tie goes to the action earlier in that order.
//!
//! **Seeded**: the draws of a decision come from the bot's key and its
//! count of decisions in the deal, so a seed gives the same play.
//!
//! The bot gets a [`BotView`] only, as every bot. It names the game only to
//! play out its redrawn deals.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use tarok_engine::encode::rewards;
use tarok_engine::{Action, Game, Phase, Seat};

use crate::exact_draws::Places;
use crate::finisher::drawn_value;
use crate::light::Light;
use crate::likely_hands::{Guess, Likely, effective, resample};
use crate::net::exp_neg;
use crate::one_decision::OneDecision;
use crate::random::{Key, mix};
use crate::redraw::Redrawer;
use crate::rule_v0::RuleBot;
use crate::view::{Bot, BotView, Choice};

/// The budget of one decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Budget {
    /// Redraws per action; every action is played on the same redraws.
    pub redraws: usize,
    /// At most this many actions are played out.
    pub cap: usize,
}

impl Budget {
    /// The name in the files: `search:<redraws>:<cap>`.
    pub fn name(self) -> String {
        format!("search:{}:{}", self.redraws, self.cap)
    }

    /// Reads `search:<redraws>:<cap>`; both at least 1.
    pub fn from_name(name: &str) -> Option<Budget> {
        let mut parts = name.split(':');
        if parts.next()? != "search" {
            return None;
        }
        let redraws: usize = parts.next()?.parse().ok()?;
        let cap: usize = parts.next()?.parse().ok()?;
        (parts.next().is_none() && redraws >= 1 && cap >= 1).then_some(Budget { redraws, cap })
    }
}

/// Counts over all decisions of all search bots that share them.
#[derive(Debug, Default)]
pub struct SearchStats {
    /// Decisions with more than one legal action.
    pub searched: AtomicU64,
    /// Decisions with one legal action.
    pub forced: AtomicU64,
    /// Searched decisions where no redraw was made: `rule-v0` chose.
    pub fallbacks: AtomicU64,
    /// Redraws made and playouts played.
    pub redraws: AtomicU64,
    pub playouts: AtomicU64,
    /// Wall time in the searched decisions, in nanoseconds.
    pub nanos: AtomicU64,
}

fn bump(field: &AtomicU64, n: u64) {
    field.fetch_add(n, Ordering::Relaxed);
}

/// The actions to play out: all legal actions if they fit the cap, with
/// `rule-v0`'s choice first and the rest in slot order; else the first
/// `cap` in `rule-v0`'s order.
pub fn candidates(view: &BotView<'_>, cap: usize) -> Vec<Action> {
    let legal = view.legal();
    let first = RuleBot::new().act(view).action;
    let mut out = vec![first];
    if legal.len() as usize <= cap {
        out.extend(legal.iter().filter(|&a| a != first));
        return out;
    }
    let mut left = legal;
    left = without(left, first);
    while out.len() < cap {
        let v = BotView::new(view.public(), view.own(), left);
        // Not `act`: its legality check would fire on an answer outside
        // the narrowed set, which is handled here.
        let next = crate::rule_v0::decide(&v).action;
        if !left.contains(next) {
            // rule-v0 answers outside a narrowed set: the rest by slot.
            out.extend(left.iter().take(cap - out.len()));
            break;
        }
        out.push(next);
        left = without(left, next);
    }
    out
}

fn without(set: tarok_engine::ActionSet, action: Action) -> tarok_engine::ActionSet {
    let mut out = tarok_engine::ActionSet::EMPTY;
    for a in set.iter().filter(|&a| a != action) {
        out.insert(a);
    }
    out
}

/// Plays a game to its end with `rule-v0` in all seats; `seat`'s paper
/// reward × 50.
pub fn rule_playout(game: &Game, seat: Seat) -> f64 {
    playout(None, game, seat)
}

/// [`rule_playout`] with the cards of the light player, where there is one and
/// it knows the contract.
pub(crate) fn playout(light: Option<&Light>, game: &Game, seat: Seat) -> f64 {
    let mut g = game.clone();
    let mut bot = RuleBot::new();
    while g.phase() != Phase::Over {
        let s = g.to_act().expect("a seat to act before the end");
        let view = BotView::new(g.public(), g.private(s), g.legal_actions());
        let action = light
            .and_then(|l| l.card(&view))
            .unwrap_or_else(|| bot.act(&view).action);
        g.apply(action).expect("a playout plays legally");
    }
    paper_points(&g, seat)
}

/// `seat`'s paper reward × 50 in a finished game: its entry minus the mean
/// of the other three.
pub(crate) fn paper_points(game: &Game, seat: Seat) -> f64 {
    let score = game.score().expect("a finished game has a score");
    f64::from(rewards(&score).paper_reward[seat.index()]) * 50.0
}

/// The playout values of the candidates of one decision.
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation {
    pub actions: Vec<Action>,
    /// `values[i][k]`: action i on redraw k.
    pub values: Vec<Vec<f64>>,
}

impl Evaluation {
    pub fn draws(&self) -> usize {
        self.values.first().map_or(0, Vec::len)
    }

    pub fn means(&self) -> Vec<f64> {
        self.values
            .iter()
            .map(|v| v.iter().sum::<f64>() / v.len().max(1) as f64)
            .collect()
    }

    /// The action with the best mean; a tie goes to the earlier one.
    /// `None` without draws.
    pub fn best(&self) -> Option<Action> {
        if self.draws() == 0 {
            return None;
        }
        let means = self.means();
        let mut best = 0;
        for (i, &m) in means.iter().enumerate() {
            if m > means[best] {
                best = i;
            }
        }
        Some(self.actions[best])
    }
}

/// The stream of try `tries` of a decision with stream `stream`.
pub fn draw_stream(stream: u64, tries: u64) -> u64 {
    mix(stream ^ mix(tries))
}

/// The search of one decision: the candidates played out, and the best.
/// `rule-v0`'s choice if no redraw is made.
pub fn decide(view: &BotView<'_>, budget: Budget, stream: u64) -> (Action, Evaluation) {
    let actions = candidates(view, budget.cap);
    let eval = evaluate(view, &actions, budget.redraws, stream);
    (eval.best().unwrap_or(actions[0]), eval)
}

/// Redraws the seat's hidden cards `redraws` times from stream `stream`
/// (failed draws skipped, at most four tries per draw) and plays each of
/// `actions` on every draw, finished by `rule-v0`.
pub fn evaluate(view: &BotView<'_>, actions: &[Action], redraws: usize, stream: u64) -> Evaluation {
    evaluate_by(view, actions, redraws, stream, rule_playout)
}

/// [`evaluate`] with another end of the drawn deals: `value` says what a
/// seat has from a deal after its card.
pub fn evaluate_by(
    view: &BotView<'_>,
    actions: &[Action],
    redraws: usize,
    stream: u64,
    value: impl Fn(&Game, Seat) -> f64,
) -> Evaluation {
    let seat = view.seat();
    let mut redrawer = Redrawer::from_view(view.public(), view.own());
    let mut values = vec![Vec::with_capacity(redraws); actions.len()];
    let mut made = 0;
    let mut tries = 0u64;
    while made < redraws && tries < 4 * redraws as u64 {
        let r = redrawer.draw(draw_stream(stream, tries));
        tries += 1;
        let Ok(r) = r else { continue };
        for (i, &action) in actions.iter().enumerate() {
            let mut g = r.game.clone();
            g.apply(action).expect("a legal action of the seat");
            values[i].push(value(&g, seat));
        }
        made += 1;
    }
    Evaluation {
        actions: actions.to_vec(),
        values,
    }
}

/// [`evaluate`] on draws that fit the network's guess (spec 044): a pool of
/// even draws is made from the same stream, and `redraws` of them are taken
/// by weight ([`resample`]). A draw taken more than once counts as often.
/// Also the number of different draws the result is worth ([`effective`])
/// and the number of draws in the pool.
pub fn evaluate_likely(
    decision: &OneDecision,
    view: &BotView<'_>,
    actions: &[Action],
    redraws: usize,
    stream: u64,
    likely: Likely,
) -> (Evaluation, f64, usize) {
    let seat = view.seat();
    let mut redrawer = Redrawer::from_view(view.public(), view.own());
    let guess = Guess::with_places(decision, view, |card| redrawer.places(card));
    let power = likely.power();
    let (mut games, mut weights) = (Vec::with_capacity(likely.pool), Vec::new());
    let mut tries = 0u64;
    while games.len() < likely.pool && tries < 4 * likely.pool as u64 {
        let r = redrawer.draw(draw_stream(stream, tries));
        tries += 1;
        let Ok(r) = r else { continue };
        let hands = Seat::ALL.map(|s| r.game.private(s).hand());
        weights.push(power * guess.ln_weight(&hands));
        games.push(r.game);
    }
    let mut values = vec![Vec::with_capacity(redraws); actions.len()];
    let u = (draw_stream(stream, u64::MAX) >> 11) as f64 / (1u64 << 53) as f64;
    let counts = resample(&weights, redraws.min(games.len()), u);
    for (game, &count) in games.iter().zip(&counts) {
        if count == 0 {
            continue;
        }
        for (i, &action) in actions.iter().enumerate() {
            let mut g = game.clone();
            g.apply(action).expect("a legal action of the seat");
            let value = drawn_value(decision, &g, seat);
            values[i].extend(std::iter::repeat_n(value, count as usize));
        }
    }
    let evaluation = Evaluation {
        actions: actions.to_vec(),
        values,
    };
    (evaluation, effective(&counts), games.len())
}

/// [`evaluate`] on `redraws` hands drawn straight from the guess, each card
/// weighted by its share to the power `power` ([`crate::exact_draws`], spec
/// 046). The same hands drawn twice are played out once and count twice. The
/// draws are independent, so the result is worth all of them.
pub fn evaluate_exact(
    decision: &OneDecision,
    view: &BotView<'_>,
    actions: &[Action],
    redraws: usize,
    stream: u64,
    power: f64,
) -> Evaluation {
    let seat = view.seat();
    let redrawer = Redrawer::from_view(view.public(), view.own());
    let guess = Guess::with_places(decision, view, |card| redrawer.places(card));
    let mut values = vec![Vec::with_capacity(redraws); actions.len()];
    let draws = redrawer.exact(|card, place| exp_neg(power * guess.ln_at(card, place)));
    let mut seen: HashMap<Places, usize> = HashMap::new();
    if let Some(draws) = draws {
        let mut tries = 0u64;
        while values[0].len() < redraws && tries < 4 * redraws as u64 {
            let made = redrawer.draw_exact(&draws, draw_stream(stream, tries));
            tries += 1;
            let Ok((r, places)) = made else { continue };
            let at = *seen.entry(places).or_insert(values[0].len());
            for (i, &action) in actions.iter().enumerate() {
                let value = if at < values[i].len() {
                    values[i][at]
                } else {
                    let mut g = r.game.clone();
                    g.apply(action).expect("a legal action of the seat");
                    drawn_value(decision, &g, seat)
                };
                values[i].push(value);
            }
        }
    }
    Evaluation {
        actions: actions.to_vec(),
        values,
    }
}

/// The playout bot of one seat for one deal.
pub struct SearchBot {
    budget: Budget,
    key: Key,
    decisions: u64,
    stats: Option<Arc<SearchStats>>,
}

impl SearchBot {
    pub fn new(budget: Budget, key: Key) -> SearchBot {
        SearchBot {
            budget,
            key,
            decisions: 0,
            stats: None,
        }
    }

    /// The same bot, counting into `stats`.
    pub fn with_stats(budget: Budget, key: Key, stats: Arc<SearchStats>) -> SearchBot {
        SearchBot {
            stats: Some(stats),
            ..SearchBot::new(budget, key)
        }
    }

    /// The stream of the next decision.
    fn stream(&self) -> u64 {
        let k = &self.key;
        mix(mix(mix(k.seed ^ 0x5EA2_C400_0000_0033) ^ k.deal)
            ^ (u64::from(k.seat) << 8 | k.letter.index() as u64)
            ^ self.decisions.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }
}

impl Bot for SearchBot {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let legal = view.legal();
        if legal.len() == 1 {
            if let Some(s) = &self.stats {
                bump(&s.forced, 1);
            }
            let action = legal.iter().next().expect("one legal action");
            return Choice { action, line: None };
        }
        let start = Instant::now();
        let stream = self.stream();
        self.decisions += 1;
        let (action, eval) = decide(view, self.budget, stream);
        if let Some(s) = &self.stats {
            bump(&s.searched, 1);
            bump(&s.fallbacks, u64::from(eval.draws() == 0));
            bump(&s.redraws, eval.draws() as u64);
            bump(&s.playouts, (eval.draws() * eval.actions.len()) as u64);
            bump(&s.nanos, start.elapsed().as_nanos() as u64);
        }
        Choice { action, line: None }
    }
}

/// Makes playout bots of one budget for the arena, all counting into one
/// [`SearchStats`].
#[derive(Clone, Debug)]
pub struct SearchMaker {
    pub budget: Budget,
    pub stats: Arc<SearchStats>,
}

impl SearchMaker {
    pub fn new(budget: Budget) -> SearchMaker {
        SearchMaker {
            budget,
            stats: Arc::new(SearchStats::default()),
        }
    }
}

#[cfg(feature = "arena")]
impl crate::arena::Maker for SearchMaker {
    fn name(&self) -> String {
        self.budget.name()
    }

    fn make(&self, key: Key) -> Box<dyn Bot> {
        Box::new(SearchBot::with_stats(
            self.budget,
            key,
            Arc::clone(&self.stats),
        ))
    }
}
