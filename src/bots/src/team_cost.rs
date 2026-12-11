//! Spec 038, part 1 (D270): what team-play errors cost.
//!
//! A *spot* is E7's spot (`team_play::spot`): a teammate wins the trick so
//! far and the seat has more than one legal card. At a spot the hidden
//! cards are dealt again R times from the seat's knowledge (`redraw`). On
//! each draw every legal card is played and the deal finished by a
//! *finisher* (in the binary: the network in all four seats by its likely
//! choice). A card's value on a draw is the seat's paper reward × 50.
//! Every card uses the same draws (reading 1).
//!
//! The best card is picked on one half of the draws and measured on the
//! other; then the halves swap and the two are averaged (reading 2). The
//! measured best is at or below the true best, so the losses are
//! conservative. Losses (reading 3): of the card the game played, of the
//! policy's expected choice, of `rule-v0`'s card and of the highest-point
//! card. A second check plays the true deal (reading 5): one playout per
//! card, no best picked, so no selection bias.
//!
//! Like the rest of the evaluation suite, this file reads the whole game:
//! it measures games and plays no seat.

use tarok_engine::encode::rewards;
use tarok_engine::{Action, Card, Game, Phase, Seat};

use crate::random::mix;
use crate::redraw::Redrawer;
use crate::rule_v0::RuleBot;
use crate::team_play::{Group, Spot, choice, spot, start_deal};
use crate::view::{Bot, BotView};

/// E7's five rows of the smearing table: group, the seat is on the
/// declarer's side, the partner is public.
pub const ROWS: [(Group, bool, bool); 5] = [
    (Group::Partner, true, false),
    (Group::Partner, true, true),
    (Group::Partner, false, false),
    (Group::Partner, false, true),
    (Group::Alone, false, true),
];

/// The names of the rows, as in spec 033's E7 table.
pub const ROW_NAMES: [&str; 5] = [
    "with a partner, declarer's side, partner hidden",
    "with a partner, declarer's side, partner known",
    "with a partner, opponents, partner hidden",
    "with a partner, opponents, partner known",
    "declarer alone, opponents, partner known",
];

/// The row of a spot, `None` for a spot outside the five rows.
pub fn row(spot: &Spot) -> Option<usize> {
    ROWS.iter()
        .position(|&r| r == (spot.group, spot.declarer_side, spot.partner_public))
}

/// One sampled spot.
#[derive(Clone, Debug)]
pub struct Sampled {
    pub row: usize,
    /// The deal number in the self-play.
    pub deal: u64,
    /// The true game at the spot, before the card.
    pub game: Game,
    pub spot: Spot,
    /// The card the game played.
    pub played: Card,
    /// `rule-v0`'s card in the same view (one `rule-v0` per game, asked at
    /// spots only, as E7 asks it).
    pub rule_card: Card,
}

/// The spots of a set of games.
#[derive(Clone, Debug)]
pub struct Sample {
    /// The first `per_row` spots of each row, in deal order.
    pub spots: Vec<Sampled>,
    /// The count of all spots of each row in all the games.
    pub counts: [u64; 5],
    /// Spots outside the five rows (E7 has none).
    pub outside: u64,
}

/// The first `per_row` spots of each row in deal order, and the count of
/// all spots of each row in all the games. `games` must hold every deal
/// played, klop included, so the counts give spots per seat-deal.
pub fn sample_spots(games: &[(u64, Game)], per_row: usize) -> Sample {
    let mut out = Vec::new();
    let mut taken = [0usize; 5];
    let mut counts = [0u64; 5];
    let mut outside = 0u64;
    for (d, game) in games {
        if crate::team_play::group(game).is_none() {
            continue;
        }
        let public = game.public();
        let mut g = Game::with_rules(
            &start_deal(game),
            public.dealer(),
            public.radelci(),
            public.rules(),
        );
        let mut rule = RuleBot::new();
        for action in game.full().actions() {
            if let (Some(s), Action::Play(played)) = (spot(&g), action) {
                // rule-v0 is asked at every spot, as in E7, so its memory
                // within the deal is the same.
                let view = BotView::new(g.public(), g.private(s.seat), g.legal_actions());
                let Action::Play(rule_card) = rule.act(&view).action else {
                    unreachable!("rule-v0 plays a card in the card play")
                };
                if row(&s).is_none() {
                    outside += 1;
                }
                if let Some(r) = row(&s) {
                    counts[r] += 1;
                    if taken[r] < per_row {
                        taken[r] += 1;
                        out.push(Sampled {
                            row: r,
                            deal: *d,
                            game: g.clone(),
                            spot: s,
                            played,
                            rule_card,
                        });
                    }
                }
            }
            g.apply(action).expect("the game's own action");
        }
    }
    Sample {
        spots: out,
        counts,
        outside,
    }
}

/// The policy's probabilities of the legal cards of a spot in the true
/// view, from a fresh network bot.
pub fn policy(model: &std::sync::Arc<crate::net::Model>, s: &Sampled) -> Vec<(Card, f64)> {
    let g = &s.game;
    let seat = s.spot.seat;
    let key = crate::random::Key {
        seed: 0,
        deal: s.deal,
        seat: seat.index() as u8,
        letter: crate::random::Letter::A,
    };
    let mut bot = crate::net::NetBot::with_rule(
        std::sync::Arc::clone(model),
        key,
        crate::net::ChoiceRule::LikelyEverywhere,
    );
    let view = BotView::new(g.public(), g.private(seat), g.legal_actions());
    let out = bot
        .outputs(&view)
        .expect("the network reads the engine's encoding");
    crate::net::probabilities(&out[..tarok_engine::encode::N_ACTIONS], g.legal_actions())
        .into_iter()
        .map(|(slot, p)| match Action::from_slot(slot) {
            Some(Action::Play(c)) => (c, p),
            _ => unreachable!("a card at a spot"),
        })
        .collect()
}

/// Plays a game to its end with a fresh bot per seat; the seat's paper
/// reward × 50.
pub fn playout_value(game: &Game, seat: Seat, make: &mut dyn FnMut(Seat) -> Box<dyn Bot>) -> f64 {
    let mut g = game.clone();
    let mut bots: Vec<Box<dyn Bot>> = Seat::ALL.iter().map(|&s| make(s)).collect();
    while g.phase() != Phase::Over {
        let s = g.to_act().expect("a seat to act before the end");
        let legal = g.legal_actions();
        let view = BotView::new(g.public(), g.private(s), legal);
        let action = bots[s.index()].act(&view).action;
        g.apply(action).expect("the finisher plays legally");
    }
    let score = g.score().expect("a finished game has a score");
    f64::from(rewards(&score).paper_reward[seat.index()]) * 50.0
}

/// The values of the cards of a spot: `values[card][draw]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Values {
    pub cards: Vec<Card>,
    pub values: Vec<Vec<f64>>,
}

/// The finisher: the game after the card, and the seat; the seat's value.
pub type Finish<'a> = dyn Fn(&Game, Seat) -> f64 + Sync + 'a;

/// Redraws the spot `draws` times (stream `stream`) and plays each card of
/// `cards` on every draw. Draws that fail are skipped, up to four times
/// `draws` tries; `None` if not enough draws are made.
pub fn card_values(
    game: &Game,
    seat: Seat,
    cards: &[Card],
    draws: usize,
    stream: u64,
    finish: &Finish<'_>,
) -> Option<Values> {
    let mut redrawer = Redrawer::new(game, seat);
    let mut values = vec![Vec::with_capacity(draws); cards.len()];
    let mut made = 0;
    let mut tries = 0u64;
    while made < draws {
        if tries >= 4 * draws as u64 {
            return None;
        }
        let r = redrawer.draw(mix(stream ^ mix(tries)));
        tries += 1;
        let Ok(r) = r else { continue };
        for (i, &card) in cards.iter().enumerate() {
            let mut g = r.game.clone();
            g.apply(Action::Play(card))
                .expect("a legal card of the spot");
            values[i].push(finish(&g, seat));
        }
        made += 1;
    }
    Some(Values {
        cards: cards.to_vec(),
        values,
    })
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// The two folds: (picking half, measuring half) as ranges of draws.
fn folds(n: usize) -> [(std::ops::Range<usize>, std::ops::Range<usize>); 2] {
    let h = n / 2;
    [(0..h, h..n), (h..n, 0..h)]
}

/// The index of the best card among `among` on the draws `on`; the first
/// one on a tie.
fn best_on(v: &Values, among: &[usize], on: &std::ops::Range<usize>) -> usize {
    let mut best = among[0];
    let mut top = f64::NEG_INFINITY;
    for &i in among {
        let m = mean(&v.values[i][on.clone()]);
        if m > top {
            top = m;
            best = i;
        }
    }
    best
}

/// The cross-fitted loss of every card (reading 2).
pub fn cross_fit_losses(v: &Values) -> Vec<f64> {
    let n = v.values[0].len();
    let all: Vec<usize> = (0..v.cards.len()).collect();
    let mut loss = vec![0.0; v.cards.len()];
    for (pick, measure) in folds(n) {
        let b = best_on(v, &all, &pick);
        let top = mean(&v.values[b][measure.clone()]);
        for (i, l) in loss.iter_mut().enumerate() {
            *l += (top - mean(&v.values[i][measure.clone()])) / 2.0;
        }
    }
    loss
}

/// The share of the two folds in which `card` is the best: 0, 0.5 or 1.
pub fn played_is_best(v: &Values, card: Card) -> f64 {
    let n = v.values[0].len();
    let all: Vec<usize> = (0..v.cards.len()).collect();
    let Some(c) = v.cards.iter().position(|&x| x == card) else {
        return 0.0;
    };
    folds(n)
        .iter()
        .map(|(pick, _)| f64::from(u8::from(best_on(v, &all, pick) == c)) / 2.0)
        .sum()
}

/// The loss of the highest-point card, ties among highest-point cards
/// broken on each fold's picking half.
pub fn highest_loss(v: &Values) -> f64 {
    let n = v.values[0].len();
    let all: Vec<usize> = (0..v.cards.len()).collect();
    let top_value = v.cards.iter().map(|c| c.value()).max().unwrap_or(0);
    let highest: Vec<usize> = all
        .iter()
        .copied()
        .filter(|&i| v.cards[i].value() == top_value)
        .collect();
    folds(n)
        .iter()
        .map(|(pick, measure)| {
            let b = best_on(v, &all, pick);
            let h = best_on(v, &highest, pick);
            (mean(&v.values[b][measure.clone()]) - mean(&v.values[h][measure.clone()])) / 2.0
        })
        .sum()
}

/// The policy's expected loss: each card's loss weighted by its
/// probability, the probabilities normalised over the cards given.
pub fn expected_loss(losses: &[f64], cards: &[Card], probs: &[(Card, f64)]) -> f64 {
    let total: f64 = probs.iter().map(|p| p.1).sum();
    probs
        .iter()
        .map(|&(c, p)| {
            let i = cards
                .iter()
                .position(|&x| x == c)
                .expect("a card of the spot");
            losses[i] * p / total
        })
        .sum()
}

/// The measures of one spot.
#[derive(Clone, Debug, PartialEq)]
pub struct SpotCost {
    pub row: usize,
    pub deal: u64,
    /// The legal cards differ in value.
    pub values_differ: bool,
    /// Some legal card takes the trick and some leaves it.
    pub take_or_keep: bool,
    pub loss_played: f64,
    pub loss_expected: f64,
    pub loss_rule: f64,
    pub loss_highest: f64,
    /// The share of the folds where the played card is the best.
    pub played_best: f64,
    /// On the true deal (reading 5): `rule-v0`'s card's value minus the
    /// played card's, one playout each.
    pub true_rule_minus_played: f64,
    /// On the true deal: the highest-point card's value minus the played
    /// card's. Ties among highest-point cards broken by the mean over all
    /// draws.
    pub true_highest_minus_played: f64,
}

/// Measures one spot. `probs`: the policy's probabilities of the legal
/// cards in the true view.
pub fn measure(
    s: &Sampled,
    probs: &[(Card, f64)],
    draws: usize,
    stream: u64,
    finish: &Finish<'_>,
) -> Option<SpotCost> {
    let seat = s.spot.seat;
    let v = card_values(&s.game, seat, &s.spot.legal, draws, stream, finish)?;
    let loss = cross_fit_losses(&v);
    let at = |c: Card| v.cards.iter().position(|&x| x == c).expect("a legal card");
    let m = choice(&s.spot, s.played);
    let top_value = v.cards.iter().map(|c| c.value()).max().unwrap_or(0);
    let highest = (0..v.cards.len())
        .filter(|&i| v.cards[i].value() == top_value)
        .fold(None::<(usize, f64)>, |acc, i| {
            let m = mean(&v.values[i]);
            match acc {
                Some((_, best)) if best >= m => acc,
                _ => Some((i, m)),
            }
        })
        .expect("a highest card")
        .0;
    let on_true = |c: Card| {
        let mut g = s.game.clone();
        g.apply(Action::Play(c)).expect("a legal card of the spot");
        finish(&g, seat)
    };
    let played_true = on_true(s.played);
    Some(SpotCost {
        row: s.row,
        deal: s.deal,
        values_differ: m.values_differ,
        take_or_keep: m.take_or_keep,
        loss_played: loss[at(s.played)],
        loss_expected: expected_loss(&loss, &v.cards, probs),
        loss_rule: loss[at(s.rule_card)],
        loss_highest: highest_loss(&v),
        played_best: played_is_best(&v, s.played),
        true_rule_minus_played: on_true(s.rule_card) - played_true,
        true_highest_minus_played: on_true(v.cards[highest]) - played_true,
    })
}
