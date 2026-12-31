//! The agent's card (spec 040): the network proposes, redrawn hands decide.
//!
//! In card play with two or more legal cards:
//!
//! 1. The network's most likely card is the base. Where little but the
//!    points is left to decide ([`points_card`]), the card of the points
//!    rule takes its place (reading 6).
//! 2. The cards hidden from the seat are dealt again [`REDRAWS`] times. Each
//!    legal card is played on every draw and `rule-v0` finishes the deal.
//!    The network's base gives way to the best mean plus [`LAMBDA`] times
//!    ln(the network's probability). The card of the points rule gives way
//!    only to a card that is better on the same draws by more than
//!    [`SURE`] standard errors.
//!
//! Everything comes from the seat's own [`BotView`], the random numbers of
//! the draws too ([`view_stream`]). So the bot, the hint, the coach, the
//! adviser and the review choose the same card for the same view (reading 2).
//!
//! [`choose_card_likely`] is the same choice on draws that fit the network's
//! guess about the hidden cards ([`crate::likely_hands`], spec 044), and
//! [`choose_card_exact`] on hands dealt straight from the guess
//! ([`crate::exact_draws`], spec 046). [`agent_card`] is the one function that
//! every place of the app asks: the exact draws for an agent with a belief
//! network, the likely ones (D384) for one without. [`choose_card`] keeps the even draws for the labels, the deals and
//! the measurements that were made with them.

use tarok_engine::{Action, Card, Contract, Phase};

use crate::finisher::drawn_value;
use crate::likely_hands::{Likely, POOL};
use crate::net::observe_views;
use crate::one_decision::{OneDecision, guesses};
use crate::random::mix;
use crate::rule_v0::trick_winner;
use crate::search::{evaluate_by, evaluate_exact, evaluate_likely, rule_playout};
use crate::view::BotView;

/// Draws per decision in the app (D343; 32 before it).
pub const REDRAWS: usize = 128;
/// The draws of the app's agent: 128 out of 512 even ones, by the square
/// root of the network's shares (spec 044, criterion 3; D384).
pub const LIKELY: Likely = Likely {
    pool: POOL,
    hundredths: 50,
};
/// The power of the shares of a belief network in the hands of the app's agent
/// (spec 046, criterion 3): `exact-0.67-128-2`.
pub const EXACT_POWER: f64 = 0.67;
/// The search of the app's agent before the first card (spec 047,
/// `ahead-td-256-1`): the talon pick and the discards as bits of [`AHEAD`],
/// the hands, and the weight of ln(the network's probability). Only with a
/// belief network, like [`EXACT_POWER`].
pub const AGENT_AHEAD: (u8, usize, f64) = (0b0110, 256, 1.0);
/// The weight of ln(the network's probability), in relative points.
pub const LAMBDA: f64 = 2.0;
/// Standard errors by which a card must beat the card of the points rule.
pub const SURE: f64 = 2.0;

/// Who decided the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decider {
    /// The network's most likely card stays.
    Network,
    /// The points rule.
    Points,
    /// The redrawn hands.
    Search,
}

/// One legal card against the chosen one, on the same draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Against {
    pub action: Action,
    /// What choosing it instead would lose, in relative points; negative if
    /// the draws alone speak for it.
    pub loss: f64,
    /// The standard error of `loss`.
    pub error: f64,
    /// The draws on which this card did better, and worse, than the chosen
    /// one (spec 027, criterion 4).
    pub better: usize,
    pub worse: usize,
}

/// The choice of one card.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayChoice {
    pub action: Action,
    pub decider: Decider,
    /// The network's most likely card.
    pub network: Action,
    /// The draws the choice rests on, each counted as often as it was taken;
    /// 0 if none was made, and then the base plays.
    pub draws: usize,
    /// The even draws that `draws` were taken from by weight (spec 044); 0
    /// where the even draws themselves are used.
    pub pool: usize,
    /// The hands followed the network's guess: taken from a pool by weight
    /// (`pool` above 0) or dealt straight from it (`pool` 0).
    pub guessed: bool,
    /// The draws on which `action` did better, and worse, than `network`.
    pub better: usize,
    pub worse: usize,
    /// Every legal card, the likeliest first. Empty without draws.
    pub cards: Vec<Against>,
}

/// The stream of a decision's draws: a hash of what the seat sees.
pub fn view_stream(view: &BotView<'_>) -> u64 {
    let (public, own) = (view.public(), view.own());
    let seen = observe_views(public, own, view.legal());
    let mut h = mix(0x5EA2_C400_0000_0040 ^ own.seat().index() as u64);
    h = mix(h ^ own.hand().bits());
    h = mix(h ^ own.discards().bits());
    for &field in &seen.tokens[..seen.n_tokens * tarok_engine::encode::TOKEN_FIELDS] {
        h = mix(h ^ field as u16 as u64);
    }
    h
}

/// Do card points decide the contract?
fn counts_points(contract: Option<Contract>) -> bool {
    matches!(
        contract,
        Some(
            Contract::Tri
                | Contract::Dve
                | Contract::Ena
                | Contract::SoloTri
                | Contract::SoloDve
                | Contract::SoloEna
                | Contract::SoloBrez
        )
    )
}

/// The card of the points rule, where it applies: the seat plays last, its
/// legal cards are all of one plain suit, none of them takes the trick, and
/// the seat knows whose side does. The highest card to a teammate, the
/// lowest to an opponent.
pub fn points_card(view: &BotView<'_>) -> Option<Card> {
    let public = view.public();
    if public.phase() != Phase::Play || !counts_points(public.contract()) {
        return None;
    }
    let trick = public.current_trick();
    if trick.len() != 3 {
        return None;
    }
    let legal: Vec<Card> = view
        .legal()
        .iter()
        .filter_map(|a| match a {
            Action::Play(card) => Some(card),
            _ => None,
        })
        .collect();
    let suit = legal.first()?.suit()?;
    if legal.len() < 2 || legal.iter().any(|c| c.suit() != Some(suit)) {
        return None;
    }
    let takes = |card: Card| {
        let mut full = trick.to_vec();
        full.push(card);
        trick_winner(public, &full) == 3
    };
    if legal.iter().any(|&c| takes(c)) {
        return None;
    }
    let winner = public.leader()?.plus(trick_winner(public, trick));
    let own = view.own();
    let teammate = own.knows_side_of(winner)? == own.knows_side_of(own.seat())?;
    // Within a suit a higher index is a stronger card, worth as much or more.
    let key = |c: &&Card| c.index();
    if teammate {
        legal.iter().max_by_key(key).copied()
    } else {
        legal.iter().min_by_key(key).copied()
    }
}

/// The mean and the standard error of `a - b` over the same draws, which
/// are worth `effective` different ones.
fn difference(a: &[f64], b: &[f64], effective: f64) -> (f64, f64) {
    let n = a.len() as f64;
    let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    let mean = d.iter().sum::<f64>() / n;
    if d.len() < 2 || effective <= 1.0 {
        // No spread to tell from one draw; finite, so it stays a number in JSON.
        return (mean, f64::MAX);
    }
    let spread = d.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
    // Exactly 1 when every draw is another one.
    let repeats = (n - 1.0) / (effective - 1.0);
    (mean, (spread / n * repeats).sqrt())
}

/// The card of the app's agent: the bots of the strongest step, the hint,
/// the coach, the adviser, the review, "Zakaj?" and the lessons all ask
/// here. `None` outside the card play and with one legal card.
///
/// With a belief network the hands are dealt straight from its guess
/// ([`EXACT_POWER`], spec 046). Without one the search stays that of D384, so
/// the app plays on if the file of the belief network does not load.
pub fn agent_card(decision: &OneDecision, view: &BotView<'_>) -> Option<PlayChoice> {
    if decision.has_belief() {
        choose_card_exact(decision, view, REDRAWS, EXACT_POWER, LAMBDA)
    } else {
        choose_card_likely(decision, view, REDRAWS, LIKELY)
    }
}

/// The action of the app's agent: [`agent_card`] in card play, the search of
/// [`AGENT_AHEAD`] at the talon pick and the discards if there is a belief
/// network, else the network's most likely one.
pub fn agent_choice(decision: &OneDecision, view: &BotView<'_>) -> Action {
    if let Some(card) = agent_card(decision, view) {
        return card.action;
    }
    agent_ahead(decision, view).map_or_else(|| decision.most_likely(), |c| c.action)
}

/// The agent's search before the first card, with its numbers in the form of
/// [`agent_card`]: every option against the chosen one on the same hands.
/// `None` where the network decides alone: outside the phases of
/// [`AGENT_AHEAD`], with one option, and in a model without a belief network.
pub fn agent_ahead(decision: &OneDecision, view: &BotView<'_>) -> Option<PlayChoice> {
    let (phases, redraws, lambda) = AGENT_AHEAD;
    if !decision.model_has_belief() || !searched_ahead(view, phases) {
        return None;
    }
    Some(Ahead::new(decision, view, redraws)?.choice(lambda))
}

/// The same choice on even draws, as the app played it before D384. `None`
/// outside the card play and with one legal card.
pub fn choose_card(decision: &OneDecision, view: &BotView<'_>) -> Option<PlayChoice> {
    choose_card_with(decision, view, REDRAWS)
}

/// [`choose_card`] with `redraws` draws in place of [`REDRAWS`].
pub fn choose_card_with(
    decision: &OneDecision,
    view: &BotView<'_>,
    redraws: usize,
) -> Option<PlayChoice> {
    choose_card_with_means(decision, view, redraws).map(|(choice, _)| choice)
}

/// [`choose_card_with`] and the mean result of each card over the draws, in
/// relative points, in the order of [`PlayChoice::cards`]. Empty without
/// draws. The labels of spec 042 are made from it.
pub fn choose_card_with_means(
    decision: &OneDecision,
    view: &BotView<'_>,
    redraws: usize,
) -> Option<(PlayChoice, Vec<f64>)> {
    choose(decision, view, redraws, Hands::Even, LAMBDA)
}

/// [`choose_card_with`] on draws that fit the network's guess (spec 044). In
/// klop and berač the draws stay even: the guess was not measured there.
pub fn choose_card_likely(
    decision: &OneDecision,
    view: &BotView<'_>,
    redraws: usize,
    likely: Likely,
) -> Option<PlayChoice> {
    choose(
        decision,
        view,
        redraws,
        if guesses(view) {
            Hands::Pool(likely)
        } else {
            Hands::Even
        },
        LAMBDA,
    )
    .map(|(choice, _)| choice)
}

/// [`choose_card_likely`] with `lambda` in place of [`LAMBDA`]: how much the
/// network's own opinion weighs against the draws. In klop and berač the
/// numbers of [`agent_card`] stay: other ones were not measured there.
pub fn choose_card_tuned(
    decision: &OneDecision,
    view: &BotView<'_>,
    redraws: usize,
    likely: Likely,
    lambda: f64,
) -> Option<PlayChoice> {
    choose_by(decision, view, redraws, Hands::Pool(likely), lambda)
}

/// [`choose_card_tuned`] on hands drawn straight from the guess, with no pool
/// (spec 046): `power` is the power of the shares.
pub fn choose_card_exact(
    decision: &OneDecision,
    view: &BotView<'_>,
    redraws: usize,
    power: f64,
    lambda: f64,
) -> Option<PlayChoice> {
    choose_by(decision, view, redraws, Hands::Exact(power), lambda)
}

/// The decisions before the first card that [`choose_ahead`] can search, each
/// with its letter in the name of the rule.
pub const AHEAD: [(char, Phase); 4] = [
    ('k', Phase::KingCall),
    ('t', Phase::TalonPick),
    ('d', Phase::Discard),
    ('o', Phase::Announcements),
];

/// The search for a decision before the first card (spec 047): the hidden
/// cards are dealt evenly `redraws` times, every option is played out by
/// `rule-v0` in all seats, and the best mean plus `lambda` times ln(the
/// network's probability) decides. `phases` has a bit per entry of
/// [`AHEAD`]. In the announcements only kontras are weighed against saying
/// nothing: `rule-v0` throws an announced pagat away, so its playouts say
/// nothing about a bonus. `None` where the network decides alone.
pub fn choose_ahead(
    decision: &OneDecision,
    view: &BotView<'_>,
    phases: u8,
    redraws: usize,
    lambda: f64,
) -> Option<Action> {
    searched_ahead(view, phases)
        .then(|| Ahead::new(decision, view, redraws))?
        .map(|a| a.best(lambda))
}

/// Is the phase of `view` one of the bits `phases` of [`AHEAD`]?
fn searched_ahead(view: &BotView<'_>, phases: u8) -> bool {
    let phase = view.public().phase();
    (AHEAD.iter().enumerate()).any(|(i, &(_, p))| p == phase && phases & (1 << i) != 0)
}

/// The options of a decision before the first card, the network's choice
/// first.
pub struct Ahead {
    /// Each with the network's probability and its mean over the dealt hands.
    options: Vec<(Action, f64, f64)>,
    /// The result of each on every dealt hand.
    values: Vec<Vec<f64>>,
}

impl Ahead {
    /// The option with the best mean plus `lambda` times ln(the network's
    /// probability); the network's choice in a tie.
    pub fn best(&self, lambda: f64) -> Action {
        self.options[self.best_at(lambda)].0
    }

    /// [`Ahead::best`] with the numbers of every option, the likeliest first.
    pub fn choice(&self, lambda: f64) -> PlayChoice {
        let best = self.best_at(lambda);
        let (chosen, network) = (&self.values[best], self.options[0].0);
        let (better, worse) = wins(chosen, &self.values[0]);
        let mut order: Vec<usize> = (0..self.options.len()).collect();
        order.sort_by(|&a, &b| self.options[b].1.total_cmp(&self.options[a].1));
        PlayChoice {
            action: self.options[best].0,
            decider: if best == 0 {
                Decider::Network
            } else {
                Decider::Search
            },
            network,
            draws: chosen.len(),
            pool: 0,
            guessed: false,
            better,
            worse,
            cards: order
                .into_iter()
                .map(|i| {
                    let draws = chosen.len() as f64;
                    against(self.options[i].0, &self.values[i], chosen, draws)
                })
                .collect(),
        }
    }

    fn best_at(&self, lambda: f64) -> usize {
        let score = |&(_, p, mean): &(Action, f64, f64)| mean + lambda * p.max(1e-6).ln();
        let mut best = 0;
        for i in 1..self.options.len() {
            if score(&self.options[i]) > score(&self.options[best]) {
                best = i;
            }
        }
        best
    }

    /// `None` where the network decides alone ([`choose_ahead`]).
    pub fn new(decision: &OneDecision, view: &BotView<'_>, redraws: usize) -> Option<Ahead> {
        let phase = view.public().phase();
        if !AHEAD.iter().any(|&(_, p)| p == phase) {
            return None;
        }
        let network = decision.most_likely();
        let weighed = |a: Action| {
            phase != Phase::Announcements || matches!(a, Action::Done | Action::Kontra(_))
        };
        let mut policy = decision.probabilities();
        policy.retain(|&(a, _)| weighed(a));
        if policy.len() < 2 || !weighed(network) {
            return None;
        }
        // The network's choice leads in a tie.
        policy.sort_by_key(|&(a, _)| (a != network, a.slot()));
        let actions: Vec<Action> = policy.iter().map(|p| p.0).collect();
        let eval = evaluate_by(view, &actions, redraws, view_stream(view), rule_playout);
        if eval.draws() == 0 {
            return None;
        }
        let options = policy.iter().zip(eval.means());
        Some(Ahead {
            options: options.map(|(&(a, p), mean)| (a, p, mean)).collect(),
            values: eval.values,
        })
    }
}

/// Where the hands of a decision come from.
#[derive(Clone, Copy)]
enum Hands {
    Even,
    Pool(Likely),
    Exact(f64),
}

fn choose_by(
    decision: &OneDecision,
    view: &BotView<'_>,
    redraws: usize,
    hands: Hands,
    lambda: f64,
) -> Option<PlayChoice> {
    let choice = if guesses(view) {
        choose(decision, view, redraws, hands, lambda)
    } else {
        choose(decision, view, REDRAWS, Hands::Even, LAMBDA)
    };
    choice.map(|(choice, _)| choice)
}

fn choose(
    decision: &OneDecision,
    view: &BotView<'_>,
    redraws: usize,
    hands: Hands,
    lambda: f64,
) -> Option<(PlayChoice, Vec<f64>)> {
    if view.public().phase() != Phase::Play || view.legal().len() < 2 {
        return None;
    }
    let network = decision.most_likely();
    // The likeliest first; the network's choice leads in a tie too.
    let mut policy = decision.probabilities();
    policy.sort_by(|a, b| {
        (b.1.total_cmp(&a.1))
            .then_with(|| (b.0 == network).cmp(&(a.0 == network)))
            .then_with(|| a.0.slot().cmp(&b.0.slot()))
    });
    let actions: Vec<Action> = policy.iter().map(|p| p.0).collect();
    let points = points_card(view).map(Action::Play);
    let stream = view_stream(view);
    let (eval, effective, pool) = match hands {
        Hands::Even => {
            let eval = evaluate_by(view, &actions, redraws, stream, |g, seat| {
                drawn_value(decision.finisher(), g, seat)
            });
            let draws = eval.draws() as f64;
            (eval, draws, 0)
        }
        Hands::Pool(likely) => evaluate_likely(decision, view, &actions, redraws, stream, likely),
        Hands::Exact(power) => {
            let eval = evaluate_exact(decision, view, &actions, redraws, stream, power);
            let draws = eval.draws() as f64;
            (eval, draws, 0)
        }
    };
    if eval.draws() == 0 {
        let choice = PlayChoice {
            action: points.unwrap_or(network),
            decider: match points {
                Some(card) if card != network => Decider::Points,
                _ => Decider::Network,
            },
            network,
            draws: 0,
            pool: 0,
            guessed: false,
            better: 0,
            worse: 0,
            cards: Vec::new(),
        };
        return Some((choice, Vec::new()));
    }
    let means = eval.means();
    let (best, decider) = if let Some(card) = points {
        let base = at(&actions, card);
        let mut best = base;
        for i in 0..actions.len() {
            let (gain, error) = difference(&eval.values[i], &eval.values[base], effective);
            if gain > 0.0 && gain > SURE * error && means[i] > means[best] {
                best = i;
            }
        }
        let decider = if best == base {
            Decider::Points
        } else {
            Decider::Search
        };
        (best, decider)
    } else {
        let score = |i: usize| means[i] + lambda * policy[i].1.max(1e-6).ln();
        let mut best = 0;
        for i in 1..actions.len() {
            if score(i) > score(best) {
                best = i;
            }
        }
        (best, Decider::Search)
    };
    let action = actions[best];
    let chosen = &eval.values[best];
    let before = &eval.values[at(&actions, network)];
    let (better, worse) = wins(chosen, before);
    let choice = PlayChoice {
        action,
        decider: if action == network {
            Decider::Network
        } else {
            decider
        },
        network,
        draws: eval.draws(),
        pool,
        guessed: !matches!(hands, Hands::Even),
        better,
        worse,
        cards: actions
            .iter()
            .zip(&eval.values)
            .map(|(&action, values)| against(action, values, chosen, effective))
            .collect(),
    };
    Some((choice, means))
}

/// The draws on which `a` did better, and worse, than `b`.
fn wins(a: &[f64], b: &[f64]) -> (usize, usize) {
    let count = |f: fn(&f64, &f64) -> bool| a.iter().zip(b).filter(|(x, y)| f(x, y)).count();
    (count(|x, y| x > y), count(|x, y| x < y))
}

/// `action` with its results `values` against the chosen option's.
fn against(action: Action, values: &[f64], chosen: &[f64], effective: f64) -> Against {
    let (loss, error) = difference(chosen, values, effective);
    let (better, worse) = wins(values, chosen);
    Against {
        action,
        loss,
        error,
        better,
        worse,
    }
}

fn at(actions: &[Action], action: Action) -> usize {
    actions
        .iter()
        .position(|&a| a == action)
        .expect("a legal card")
}
