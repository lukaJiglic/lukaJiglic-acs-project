//! What the contracts a model never plays could be worth (spec 039, draft;
//! evidence for Batch 65). At a seat's first bid of a self-play auction,
//! every legal bid is played out on redraws of the hidden cards, and
//! `rule-v0` plays the rest in all four seats. The best bid is picked on
//! one half of the redraws and valued on the other half, both ways round,
//! so the gain is not inflated by the pick. The finisher plays and defends
//! plainly: the numbers rank the contracts and give their rough size, they
//! are not what a trained model would win.

use std::collections::BTreeMap;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_engine::{Action, CardSet, Contract, Game, Phase, Rules, Seat};

use crate::decision_loss::{Values, action_values, mean_se};
use crate::new_action_value::{Player, deal_of};
use crate::search::{Budget, SearchBot, rule_playout};
use crate::team_cost::playout_value;
use crate::{Bot, BotView, Choice, Key, Letter, RuleBot};

/// The bid of an action; `None` is a pass.
fn name(a: Action) -> String {
    match a {
        Action::Bid(c) => format!("{c:?}"),
        other => format!("{other:?}"),
    }
}

/// One first bid, played out.
#[derive(Clone, Debug)]
pub struct Spot {
    pub deal: u64,
    pub chosen: Action,
    /// Per half: the bid picked on the other half, and its value minus the
    /// chosen bid's on this half.
    pub picks: [(Action, f64); 2],
    /// Every bid's mean over all redraws minus the chosen bid's.
    pub means: Vec<(Action, f64)>,
    /// The seat's hand at the bid (spec 039, criterion 1).
    pub hand: CardSet,
    /// Every bid's value on the first and on the second half of the redraws.
    pub halves: Vec<(Action, [f64; 2])>,
}

impl Spot {
    /// One line of the spots file: the hand as card indexes, the model's bid,
    /// each legal bid's value on the two halves.
    pub fn line(&self) -> Value {
        let bids: serde_json::Map<String, Value> = self
            .halves
            .iter()
            .map(|(a, v)| (name(*a), json!(v)))
            .collect();
        json!({
            "deal": self.deal,
            "hand": self.hand.iter().map(|c| c.index()).collect::<Vec<u8>>(),
            "chosen": name(self.chosen),
            "bids": bids,
        })
    }
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// Picks on one half and values on the other, both ways round.
pub fn picks(v: &Values, chosen: usize) -> [(Action, f64); 2] {
    let n = v.values[0].len();
    let h = n / 2;
    [(0..h, h..n), (h..n, 0..h)].map(|(pick, on)| {
        let best = (0..v.actions.len())
            .max_by(|&a, &b| {
                let (x, y) = (
                    mean(&v.values[a][pick.clone()]),
                    mean(&v.values[b][pick.clone()]),
                );
                x.total_cmp(&y).then(b.cmp(&a))
            })
            .expect("a legal bid");
        (
            v.actions[best],
            mean(&v.values[best][on.clone()]) - mean(&v.values[chosen][on]),
        )
    })
}

/// Deal `d`: the auction by the player up to the first bid of one seat
/// (they take turns over the deals), then its playouts. `None` when the
/// auction ends before the seat bids or the redraws fail.
pub fn spot(player: &dyn Player, rules: Rules, seed: u64, d: u64, draws: usize) -> Option<Spot> {
    let dealer = Seat::ALL[(d % 4) as usize];
    let seat = Seat::ALL[((d / 4) % 4) as usize];
    let mut g = Game::with_rules(&deal_of(seed, d), dealer, [0; 4], rules);
    let mut bots: Vec<Box<dyn Bot>> = Seat::ALL.iter().map(|&s| player.bot(d, s)).collect();
    while g.phase() == Phase::Bidding {
        let s = g.to_act()?;
        let view = BotView::new(g.public(), g.private(s), g.legal_actions());
        // The model sees the auction in order, so its cache stays whole.
        let chosen = bots[s.index()].act(&view).action;
        if s == seat {
            let actions: Vec<Action> = g.legal_actions().iter().collect();
            let at = actions.iter().position(|&a| a == chosen)?;
            let finish = |game: &Game, seat: Seat| rule_playout(game, seat);
            let v = action_values(&g, seat, &actions, draws, seed ^ d, &finish)?;
            let base = mean(&v.values[at]);
            return Some(Spot {
                deal: d,
                chosen,
                picks: picks(&v, at),
                means: actions
                    .iter()
                    .zip(&v.values)
                    .map(|(&a, x)| (a, mean(x) - base))
                    .collect(),
                hand: g.private(s).hand(),
                halves: actions
                    .iter()
                    .zip(&v.values)
                    .map(|(&a, x)| {
                        let h = x.len() / 2;
                        (a, [mean(&x[..h]), mean(&x[h..])])
                    })
                    .collect(),
            });
        }
        g.apply(chosen).ok()?;
    }
    None
}

/// Deal `d` again up to the seat's first bid: the game, the seat.
fn at_first_bid(player: &dyn Player, rules: Rules, seed: u64, d: u64) -> Option<(Game, Seat)> {
    let dealer = Seat::ALL[(d % 4) as usize];
    let seat = Seat::ALL[((d / 4) % 4) as usize];
    let mut g = Game::with_rules(&deal_of(seed, d), dealer, [0; 4], rules);
    let mut bots: Vec<Box<dyn Bot>> = Seat::ALL.iter().map(|&s| player.bot(d, s)).collect();
    while g.phase() == Phase::Bidding {
        let s = g.to_act()?;
        if s == seat {
            return Some((g, seat));
        }
        let view = BotView::new(g.public(), g.private(s), g.legal_actions());
        let a = bots[s.index()].act(&view).action;
        g.apply(a).ok()?;
    }
    None
}

/// `rule-v0` before the first card, the playout bot in card play. The
/// playout bot alone says kontra on thin edges, and the multipliers then
/// swamp the value of the bid (first tried 2026-12-15: intervals of
/// hundreds of points). `rule-v0` never says kontra.
struct CardSearch {
    before: RuleBot,
    cards: SearchBot,
}

impl Bot for CardSearch {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        if view.public().phase() == Phase::Play {
            self.cards.act(view)
        } else {
            self.before.act(view)
        }
    }
}

/// The second look at the spots where both halves picked the same bid, not
/// the model's: that bid minus the model's on fresh redraws, the rest
/// played by [`CardSearch`] in all four seats. It defends better than
/// `rule-v0`, and fresh redraws take out what is left of the pick's luck.
/// At most `per_bid` spots of each bid.
fn second_look(
    player: &dyn Player,
    rules: Rules,
    seed: u64,
    spots: &[Spot],
    budget: Budget,
    per_bid: usize,
    draws: usize,
) -> Vec<Value> {
    let mut by_bid: BTreeMap<String, Vec<(&Spot, Action)>> = BTreeMap::new();
    for s in spots {
        let a = s.picks[0].0;
        if a == s.picks[1].0 && a != s.chosen {
            by_bid.entry(name(a)).or_default().push((s, a));
        }
    }
    by_bid
        .into_iter()
        .map(|(bid, list)| {
            let values: Vec<(u64, f64)> = list
                .par_iter()
                .take(per_bid)
                .filter_map(|&(s, a)| {
                    let (game, seat) = at_first_bid(player, rules, seed, s.deal)?;
                    let finish = |g: &Game, seat: Seat| {
                        playout_value(g, seat, &mut |x| {
                            let key = Key {
                                seed: seed ^ 0x2D,
                                deal: s.deal,
                                seat: x.index() as u8,
                                letter: Letter::A,
                            };
                            Box::new(CardSearch {
                                before: RuleBot::new(),
                                cards: SearchBot::new(budget, key),
                            })
                        })
                    };
                    let stream = (seed ^ s.deal).wrapping_add(0x5EC0_4D00_0000_0000);
                    let v = action_values(&game, seat, &[s.chosen, a], draws, stream, &finish)?;
                    Some((s.deal, mean(&v.values[1]) - mean(&v.values[0])))
                })
                .collect();
            let (m, se) = mean_se(&values);
            json!({
                "bid": bid,
                "spots_both_halves": list.len(),
                "share_of_first_bids": list.len() as f64 / spots.len().max(1) as f64,
                "spots_played": values.len(),
                "spots_where_better": values.iter().filter(|x| x.1 > 0.0).count(),
                "gain": m,
                "gain_low": m - 1.96 * se,
                "gain_high": m + 1.96 * se,
            })
        })
        .collect()
}

/// The settings of a second look: the playout bot's budget, the spots per
/// bid and the redraws per spot.
#[derive(Clone, Copy, Debug)]
pub struct SecondLook {
    pub budget: Budget,
    pub per_bid: usize,
    pub draws: usize,
}

/// The spots of the deals `0..deals`, in deal order.
pub fn spots_of(
    player: &dyn Player,
    rules: Rules,
    seed: u64,
    deals: u64,
    draws: usize,
) -> Vec<Spot> {
    (0..deals)
        .into_par_iter()
        .filter_map(|d| spot(player, rules, seed, d, draws))
        .collect()
}

/// The report over the deals `0..deals`.
pub fn report(
    player: &dyn Player,
    label: &str,
    rules: Rules,
    seed: u64,
    deals: u64,
    draws: usize,
    look: Option<SecondLook>,
) -> Value {
    let spots = spots_of(player, rules, seed, deals, draws);
    report_of(player, label, rules, seed, deals, draws, look, &spots)
}

/// [`report`] of spots already played out.
#[allow(clippy::too_many_arguments)]
pub fn report_of(
    player: &dyn Player,
    label: &str,
    rules: Rules,
    seed: u64,
    deals: u64,
    draws: usize,
    look: Option<SecondLook>,
    spots: &[Spot],
) -> Value {
    let n = spots.len().max(1) as f64;
    let mut chosen: BTreeMap<String, u64> = BTreeMap::new();
    // Per bid: how often it is picked (in halves), and the gain it brings
    // per first bid, zero where another bid is picked.
    let mut gains: BTreeMap<String, (f64, Vec<(u64, f64)>)> = BTreeMap::new();
    for s in spots {
        *chosen.entry(name(s.chosen)).or_default() += 1;
        for (a, gain) in s.picks {
            let e = gains.entry(name(a)).or_default();
            e.0 += 0.5;
            e.1.push((s.deal, gain / 2.0));
        }
    }
    let rows: Vec<Value> = gains
        .into_iter()
        .map(|(bid, (picked, parts))| {
            let mut by_deal: BTreeMap<u64, f64> = spots.iter().map(|s| (s.deal, 0.0)).collect();
            for (d, x) in &parts {
                *by_deal.get_mut(d).expect("a spot's deal") += x;
            }
            let all: Vec<(u64, f64)> = by_deal.into_iter().collect();
            let (m, se) = mean_se(&all);
            let total: f64 = parts.iter().map(|x| x.1).sum();
            json!({
                "bid": bid,
                "chosen_by_model": chosen.get(&bid).copied().unwrap_or(0) as f64 / n,
                "picked": picked / n,
                "gain_where_picked": total / picked,
                "gain_per_first_bid": m,
                "gain_low": m - 1.96 * se,
                "gain_high": m + 1.96 * se,
            })
        })
        .collect();
    let total: Vec<(u64, f64)> = spots
        .iter()
        .map(|s| (s.deal, (s.picks[0].1 + s.picks[1].1) / 2.0))
        .collect();
    let (m, se) = mean_se(&total);
    let second = look.map(|l| {
        json!({
            "finisher": format!("rule-v0 before the first card, the playout bot {} in card play, in all four seats", l.budget.name()),
            "draws": l.draws,
            "bids": second_look(player, rules, seed, spots, l.budget, l.per_bid, l.draws),
        })
    });
    json!({
        "model_label": label,
        "seed": seed,
        "deals": deals,
        "spots": spots.len(),
        "draws": draws,
        "rules": rules.to_string(),
        "finisher": "rule-v0 in all four seats",
        "unit": "points: the seat's entry minus the mean of the other three; the picked bid minus the model's",
        "bids": rows,
        "all": {"gain_per_first_bid": m, "gain_low": m - 1.96 * se, "gain_high": m + 1.96 * se},
        "second_look": second,
        "contracts_in_order": Contract::ALL.map(|c| format!("{c:?}")),
    })
}
