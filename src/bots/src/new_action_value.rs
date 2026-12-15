//! Spec 037, criterion 10: the value of the model's new actions. Switch-on
//! self-play of a player (the model, most likely everywhere) collects the
//! decisions where it bids odprti berač and where it raises to barvni
//! valat. At each, the deal is played out twice on the true cards: once
//! with that action and once with the player's most likely other action,
//! the rest by the player. The paired difference in the seat's reward
//! × 50 says whether the new action is worth its risk.
//!
//! Spec 039, criterion 3a: a [`Setup`] asks the same of any contract bid
//! under any rules. Of such a bid a deal gives one decision, the seat's
//! first: at the contract choice after it only higher contracts are left,
//! and the pair would measure those.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_engine::{Action, Contract, Deal, Game, Phase, Rules, Seat};

use crate::decision_loss::{Position, mean_se, model_choice};
use crate::net::ChoiceRule;
use crate::team_cost::playout_value;
use crate::{Bot, BotView, Key, Letter, Model, NetBot};

/// The two new actions, or a contract's bid (spec 039).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewAction {
    OdprtiBerac,
    Raise,
    Bid(Contract),
}

impl NewAction {
    pub const ALL: [NewAction; 2] = [NewAction::OdprtiBerac, NewAction::Raise];

    pub const fn action(self) -> Action {
        match self {
            NewAction::OdprtiBerac => Action::Bid(Contract::OdprtiBerac),
            NewAction::Raise => Action::BarvniValat,
            NewAction::Bid(c) => Action::Bid(c),
        }
    }

    pub fn name(self) -> String {
        match self {
            NewAction::OdprtiBerac => "odprti berac".to_string(),
            NewAction::Raise => "barvni valat raise".to_string(),
            NewAction::Bid(c) => format!("{c:?}"),
        }
    }

    pub fn of(action: Action) -> Option<NewAction> {
        NewAction::ALL.into_iter().find(|n| n.action() == action)
    }
}

/// What a run measures: the rules of its self-play and the actions.
#[derive(Clone, Debug)]
pub struct Setup {
    pub rules: Rules,
    pub actions: Vec<NewAction>,
}

impl Setup {
    /// Spec 037, criterion 10: the two new actions with the switch on.
    pub fn new_contracts() -> Setup {
        Setup {
            rules: switch_on(),
            actions: NewAction::ALL.to_vec(),
        }
    }

    /// Spec 039, criterion 3a: one contract's bid under `rules`.
    pub fn bid(contract: Contract, rules: Rules) -> Setup {
        Setup {
            rules,
            actions: vec![NewAction::Bid(contract)],
        }
    }

    fn of(&self, action: Action) -> Option<NewAction> {
        self.actions.iter().copied().find(|n| n.action() == action)
    }
}

/// A player of the self-play and the playouts.
pub trait Player: Sync {
    /// A bot for `seat` of self-play deal `deal`; deterministic.
    fn bot(&self, deal: u64, seat: Seat) -> Box<dyn Bot>;
    /// The player's legal actions at the seat's decision, most likely
    /// first.
    fn ranking(&self, deal: u64, game: &Game, seat: Seat) -> Vec<Action>;
}

/// The model, most likely everywhere.
pub struct ModelPlayer(pub Arc<Model>);

impl Player for ModelPlayer {
    fn bot(&self, deal: u64, seat: Seat) -> Box<dyn Bot> {
        let key = Key {
            seed: 0,
            deal,
            seat: seat.index() as u8,
            letter: Letter::A,
        };
        Box::new(NetBot::with_rule(
            Arc::clone(&self.0),
            key,
            ChoiceRule::LikelyEverywhere,
        ))
    }

    fn ranking(&self, deal: u64, game: &Game, seat: Seat) -> Vec<Action> {
        let p = Position {
            kind: crate::decision_loss::Kind::Bid,
            deal,
            step: 0,
            game: game.clone(),
            seat,
        };
        let (chosen, policy) = model_choice(&self.0, &p);
        let mut out = vec![chosen];
        out.extend(policy.into_iter().map(|x| x.0).filter(|&a| a != chosen));
        out
    }
}

/// One collected decision.
#[derive(Clone, Debug)]
pub struct Decision {
    pub new: NewAction,
    pub deal: u64,
    pub step: usize,
    pub seat: Seat,
    /// For odprti berač: made at the contract choice after the auction,
    /// not as a bid in it.
    pub at_choice: bool,
    /// The true game before the decision.
    pub game: Game,
}

/// The rules of the self-play: the table's defaults with the switch on.
pub fn switch_on() -> Rules {
    Rules::parse("S6=a").expect("S6 is a toggle")
}

/// The deal of self-play deal `d` under `seed`.
pub fn deal_of(seed: u64, d: u64) -> Deal {
    Deal::from_seed(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ d)
}

/// Plays self-play deal `d` and returns its new-action decisions.
pub fn decisions_of(player: &dyn Player, seed: u64, d: u64) -> Vec<Decision> {
    decisions_in(player, &Setup::new_contracts(), seed, d)
}

/// [`decisions_of`] for any setup.
pub fn decisions_in(player: &dyn Player, setup: &Setup, seed: u64, d: u64) -> Vec<Decision> {
    let dealer = Seat::ALL[(d % 4) as usize];
    let mut g = Game::with_rules(&deal_of(seed, d), dealer, [0; 4], setup.rules);
    let mut bots: Vec<Box<dyn Bot>> = Seat::ALL.iter().map(|&s| player.bot(d, s)).collect();
    let mut out: Vec<Decision> = Vec::new();
    let mut step = 0;
    while g.phase() != Phase::Over {
        let s = g.to_act().expect("a seat to act before the end");
        let before = g.clone();
        let view = BotView::new(g.public(), g.private(s), g.legal_actions());
        let a = bots[s.index()].act(&view).action;
        let again = |new| matches!(new, NewAction::Bid(_)) && out.iter().any(|x| x.seat == s);
        if let Some(new) = setup.of(a).filter(|&new| !again(new)) {
            out.push(Decision {
                new,
                deal: d,
                step,
                seat: s,
                at_choice: before.phase() == Phase::ContractChoice,
                game: before,
            });
        }
        g.apply(a).expect("the player plays legally");
        step += 1;
    }
    out
}

/// A decision played out: the new action's value, the other action and
/// its value, for the deciding seat (reward × 50).
#[derive(Clone, Debug)]
pub struct Valued {
    pub decision: Decision,
    pub other: Action,
    pub with_new: f64,
    pub with_other: f64,
}

impl Valued {
    pub fn difference(&self) -> f64 {
        self.with_new - self.with_other
    }
}

/// The seat's value after `action` at `game`, the rest by the player.
pub fn playout(player: &dyn Player, deal: u64, game: &Game, seat: Seat, action: Action) -> f64 {
    let mut g = game.clone();
    g.apply(action).expect("a legal action");
    if g.phase() == Phase::Over {
        let score = g.score().expect("a finished game has a score");
        return f64::from(tarok_engine::encode::rewards(&score).paper_reward[seat.index()]) * 50.0;
    }
    playout_value(&g, seat, &mut |s| player.bot(deal, s))
}

/// Plays a decision out with its new action and with the player's most
/// likely other action.
pub fn value(player: &dyn Player, d: &Decision) -> Valued {
    let ranking = player.ranking(d.deal, &d.game, d.seat);
    let other = ranking
        .into_iter()
        .find(|&a| a != d.new.action())
        .expect("another legal action");
    Valued {
        decision: d.clone(),
        other,
        with_new: playout(player, d.deal, &d.game, d.seat, d.new.action()),
        with_other: playout(player, d.deal, &d.game, d.seat, other),
    }
}

/// The limits of a run.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Decisions per new action (criterion 10: 500).
    pub per_action: usize,
    /// Self-play deals at most.
    pub max_deals: u64,
    /// The time cap (criterion 10: 6 hours), by the wall clock, which on
    /// the threads of one machine bounds the CPU time from above. Collection
    /// stops at half of it; the valuation of what was collected then runs
    /// to its end, and `Run::capped` says when the cap was passed.
    pub cap: Duration,
    /// Deals per parallel batch.
    pub batch: u64,
}

/// What a run found.
pub struct Run {
    pub deals: u64,
    pub capped: bool,
    pub valued: Vec<Valued>,
}

/// Collects up to `per_action` decisions of each kind in deal order, then
/// values them. The same seed and limits give the same decisions unless
/// the time cap stops the run.
pub fn run(player: &dyn Player, seed: u64, limits: Limits) -> Run {
    run_in(player, &Setup::new_contracts(), seed, limits)
}

/// [`run`] for any setup.
pub fn run_in(player: &dyn Player, setup: &Setup, seed: u64, limits: Limits) -> Run {
    let start = Instant::now();
    let mut found: Vec<Decision> = Vec::new();
    let mut deals = 0u64;
    let mut capped = false;
    let full = |found: &[Decision]| {
        setup
            .actions
            .iter()
            .all(|n| found.iter().filter(|d| d.new == *n).count() >= limits.per_action)
    };
    while deals < limits.max_deals && !full(&found) {
        if start.elapsed() > limits.cap / 2 {
            capped = true;
            break;
        }
        let end = (deals + limits.batch.max(1)).min(limits.max_deals);
        let batch: Vec<Vec<Decision>> = (deals..end)
            .into_par_iter()
            .map(|d| decisions_in(player, setup, seed, d))
            .collect();
        for ds in batch {
            for d in ds {
                if found.iter().filter(|x| x.new == d.new).count() < limits.per_action {
                    found.push(d);
                }
            }
        }
        deals = end;
    }
    let valued: Vec<Valued> = found.par_iter().map(|d| value(player, d)).collect();
    if start.elapsed() > limits.cap {
        capped = true;
    }
    Run {
        deals,
        capped,
        valued,
    }
}

/// Count, mean paired difference and its 95% interval (clustered by deal).
pub fn summary(valued: &[Valued], new: NewAction) -> (usize, f64, f64, f64) {
    summary_of(valued, &|d| d.new == new)
}

/// A filter of decisions.
pub type Keep<'a> = dyn Fn(&Decision) -> bool + 'a;

/// [`summary`] of the decisions that `keep` keeps.
pub fn summary_of(valued: &[Valued], keep: &Keep) -> (usize, f64, f64, f64) {
    let v: Vec<(u64, f64)> = valued
        .iter()
        .filter(|x| keep(&x.decision))
        .map(|x| (x.decision.deal, x.difference()))
        .collect();
    if v.is_empty() {
        return (0, f64::NAN, f64::NAN, f64::NAN);
    }
    let (m, se) = mean_se(&v);
    (v.len(), m, m - 1.96 * se, m + 1.96 * se)
}

/// The file of a run: everything but the time, so a seeded run gives the
/// same file twice.
pub fn report(player: &dyn Player, label: &str, seed: u64, limits: Limits) -> Value {
    report_in(player, &Setup::new_contracts(), label, seed, limits)
}

/// [`report`] for any setup. A contract's bid gets one row and the file
/// names the rules; the two new contracts keep the file of spec 037.
pub fn report_in(
    player: &dyn Player,
    setup: &Setup,
    label: &str,
    seed: u64,
    limits: Limits,
) -> Value {
    let r = run_in(player, setup, seed, limits);
    let mut per_action = serde_json::Map::new();
    let bids: Vec<NewAction> = setup
        .actions
        .iter()
        .copied()
        .filter(|n| matches!(n, NewAction::Bid(_)))
        .collect();
    let odprti = |d: &Decision| d.new == NewAction::OdprtiBerac;
    let finite = |x: f64| if x.is_finite() { json!(x) } else { Value::Null };
    let mut row = |name: String, keep: &Keep| {
        let (n, mean, lo, hi) = summary_of(&r.valued, keep);
        per_action.insert(
            name,
            json!({"count": n, "mean_difference": finite(mean), "ci95": [finite(lo), finite(hi)]}),
        );
    };
    let rows: [(&str, &Keep); 4] = [
        ("odprti berac", &odprti),
        ("odprti berac, bid in the auction", &|d| {
            odprti(d) && !d.at_choice
        }),
        ("odprti berac, at the contract choice", &|d| {
            odprti(d) && d.at_choice
        }),
        ("barvni valat raise", &|d| d.new == NewAction::Raise),
    ];
    if bids.is_empty() {
        for (name, keep) in rows {
            row(name.to_string(), keep);
        }
    }
    for &bid in &bids {
        row(bid.name(), &|d| d.new == bid);
    }
    let decisions: Vec<Value> = r
        .valued
        .iter()
        .map(|v| {
            json!({
                "action": v.decision.new.name(),
                "deal": v.decision.deal,
                "step": v.decision.step,
                "seat": v.decision.seat.index(),
                "at_contract_choice": v.decision.at_choice,
                "other": format!("{:?}", v.other),
                "with_action": v.with_new,
                "with_other": v.with_other,
            })
        })
        .collect();
    let mut file = json!({
        "spec": "037 criterion 10",
        "label": label,
        "seed": seed,
        "engine_version": tarok_engine::VERSION,
        "bots_version": crate::VERSION,
        "per_action_cap": limits.per_action,
        "deals": r.deals,
        "time_capped": r.capped,
        "value_unit": "seat reward x 50, new action minus the most likely other",
        "per_action": per_action,
        "decisions": decisions,
    });
    if !bids.is_empty() {
        file["spec"] = json!("039 criterion 3a");
        file["rules"] = json!(setup.rules.to_string());
    }
    file
}
