//! The rule probe (spec 036, criterion 20): does a network read its rule
//! inputs?
//!
//! Positions come from the model's self-play (all four seats, choice rule
//! likely-before-play) under random rules: each deal's rules are drawn by a
//! plan with every play and scoring toggle (`default_share` 0,
//! `play_share` 0.5). Each deal gives at most one position per phase, one
//! of its decisions with more than one action the model may take, picked
//! by a seeded hash; deals are taken in order until each phase has
//! `positions` of them or `max_deals` deals were played.
//!
//! For each toggle, the position's rule inputs are set to each of the
//! toggle's values in turn, the other inputs and the rest of the state
//! unchanged, and the most likely action is taken. A position counts as
//! changed when the values do not all give the same action. Per toggle and
//! phase the file gives the share of changed positions; for S31 also the
//! share of bidding positions whose most likely action is the solo brez
//! bid, under a and under b (of the positions where that bid is legal).
//!
//! The legal actions and the game never change: only the inputs do. The
//! file holds no time, so a seeded run gives the same file twice.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_engine::encode::N_ACTIONS;
use tarok_engine::rules_plan::{PLAY_TOGGLES, RulesPlan, SCORING_TOGGLES};
use tarok_engine::{Action, ActionSet, Contract, Game, Phase, Rules, Seat};

use crate::arena::deal_of;
use crate::model_rules::write_rule_inputs;
use crate::net::{ChoiceRule, most_likely, observe_views_in, order_for};
use crate::random::{Key, Letter, mix};
use crate::view::{Bot, BotView};
use crate::{Model, NetMaker};

/// The phases with a decision, in game order.
pub const PHASES: [Phase; 7] = [
    Phase::Bidding,
    Phase::ContractChoice,
    Phase::KingCall,
    Phase::TalonPick,
    Phase::Discard,
    Phase::Announcements,
    Phase::Play,
];

/// The probe's size and seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Positions per phase.
    pub positions: usize,
    pub seed: u64,
    /// At most this many deals are played.
    pub max_deals: u64,
}

/// The plan the self-play draws its rules from.
pub fn plan() -> RulesPlan {
    let toggles: Vec<&str> = SCORING_TOGGLES
        .iter()
        .chain(&PLAY_TOGGLES)
        .copied()
        .collect();
    RulesPlan::new(0.0, 0.5, &toggles).expect("a valid plan")
}

pub fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Bidding => "bidding",
        Phase::ContractChoice => "contract choice",
        Phase::KingCall => "king call",
        Phase::TalonPick => "talon pick",
        Phase::Discard => "discard",
        Phase::Announcements => "announcements",
        Phase::Play => "card play",
        Phase::Over => "over",
    }
}

/// One position as the network reads it.
struct Position {
    deal: u64,
    step: u32,
    phase: Phase,
    rules: Rules,
    tokens: Vec<i16>,
    n_tokens: usize,
    state: Vec<f32>,
    mask: Vec<bool>,
    /// The actions the model may take, in the network's suit order.
    legal: ActionSet,
}

/// The self-play of deal `d` under its drawn rules, and the one position
/// per phase it gives.
fn deal_positions(model: &Arc<Model>, settings: &Settings, d: u64) -> Vec<Position> {
    let rules = plan().draw(settings.seed, d, 0);
    let (_, deal, dealer) = deal_of(settings.seed, d);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
    let maker = NetMaker {
        model: Arc::clone(model),
        name: String::new(),
        rule: ChoiceRule::LikelyBeforePlay,
    };
    let mut bots: Vec<Box<dyn Bot>> = Seat::ALL
        .iter()
        .map(|s| {
            maker.make(Key {
                seed: settings.seed,
                deal: d,
                seat: s.index() as u8,
                letter: Letter::A,
            })
        })
        .collect();
    // Every decision with a choice, by phase: (step, game before it).
    let mut spots: BTreeMap<usize, Vec<(u32, Game)>> = BTreeMap::new();
    let mut step = 0u32;
    while game.phase() != Phase::Over {
        let seat = game.to_act().expect("a seat to act");
        let legal = game.legal_actions();
        if model.rules().choosable(legal).len() > 1 {
            let phase = PHASES
                .iter()
                .position(|&p| p == game.phase())
                .expect("a phase");
            spots.entry(phase).or_default().push((step, game.clone()));
        }
        let view = BotView::new(game.public(), game.private(seat), legal);
        let action = bots[seat.index()].act(&view).action;
        game.apply(action).expect("the model plays legally");
        step += 1;
    }
    spots
        .into_iter()
        .map(|(phase, list)| {
            let pick = mix(mix(settings.seed ^ d.rotate_left(17)) ^ phase as u64);
            let (step, g) = &list[(pick % list.len() as u64) as usize];
            position(model, d, *step, g)
        })
        .collect()
}

fn position(model: &Model, deal: u64, step: u32, game: &Game) -> Position {
    let seat = game.to_act().expect("a seat to act");
    let (public, own) = (game.public(), game.private(seat));
    let order = order_for(model.encoding_version(), public, own);
    let legal = model.rules().choosable(game.legal_actions());
    // The game's own rule inputs: the probe sets them, not the model's
    // view of them.
    let o = observe_views_in(public, own, legal, order);
    Position {
        deal,
        step,
        phase: game.phase(),
        rules: public.rules(),
        tokens: o.tokens,
        n_tokens: o.n_tokens,
        state: o.state,
        mask: o.mask,
        legal: legal.iter().map(|a| order.action(a)).collect(),
    }
}

/// The most likely action with the rule inputs of `rules`.
fn choice(model: &Model, p: &Position, rules: Rules, memo: &mut HashMap<Rules, usize>) -> usize {
    if let Some(&slot) = memo.get(&rules) {
        return slot;
    }
    let mut state = p.state.clone();
    write_rule_inputs(rules, &mut state);
    let out = model
        .prefix(&p.tokens, p.n_tokens, &state, &p.mask)
        .expect("the network reads the engine's own encoding");
    let slot = most_likely(&out[..N_ACTIONS], p.legal);
    memo.insert(rules, slot);
    slot
}

/// Per toggle: changed or not; for S31 the solo brez bid under a and b.
struct Answer {
    changed: Vec<bool>,
    solo_brez: Option<(bool, bool)>,
}

fn answer(model: &Model, p: &Position) -> Answer {
    let mut memo = HashMap::new();
    let changed = Rules::TOGGLES
        .iter()
        .map(|id| {
            let slots: Vec<usize> = Rules::letters(id)
                .expect("a toggle")
                .chars()
                .map(|l| choice(model, p, p.rules.with(id, l).expect("a letter"), &mut memo))
                .collect();
            slots.iter().any(|&s| s != slots[0])
        })
        .collect();
    let bid = Action::Bid(Contract::SoloBrez);
    let solo_brez = (p.phase == Phase::Bidding && p.legal.contains(bid)).then(|| {
        let mut under =
            |l| choice(model, p, p.rules.with("S31", l).expect("S31"), &mut memo) == bid.slot();
        (under('a'), under('b'))
    });
    Answer { changed, solo_brez }
}

/// Runs the probe on the current rayon pool and gives the file's content.
pub fn probe(model: &Arc<Model>, label: &str, settings: &Settings) -> Value {
    let mut by_phase: Vec<Vec<Position>> = PHASES.iter().map(|_| Vec::new()).collect();
    let mut next = 0u64;
    const CHUNK: u64 = 100;
    while next < settings.max_deals && by_phase.iter().any(|v| v.len() < settings.positions) {
        let end = (next + CHUNK).min(settings.max_deals);
        let mut chunk: Vec<(u64, Vec<Position>)> = (next..end)
            .into_par_iter()
            .map(|d| (d, deal_positions(model, settings, d)))
            .collect();
        chunk.sort_by_key(|(d, _)| *d);
        for (_, list) in chunk {
            for p in list {
                let i = PHASES.iter().position(|&q| q == p.phase).expect("a phase");
                if by_phase[i].len() < settings.positions {
                    by_phase[i].push(p);
                }
            }
        }
        next = end;
    }
    let positions: Vec<&Position> = by_phase.iter().flatten().collect();
    let answers: Vec<Answer> = positions.par_iter().map(|p| answer(model, p)).collect();
    // A fingerprint of which positions were taken.
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for p in &positions {
        for x in [p.deal, u64::from(p.step)] {
            hash = (hash ^ x).wrapping_mul(0x0100_0000_01b3);
        }
    }
    let count: BTreeMap<&str, usize> = PHASES
        .iter()
        .zip(&by_phase)
        .map(|(&ph, v)| (phase_name(ph), v.len()))
        .collect();
    let toggles: Vec<Value> = Rules::TOGGLES
        .iter()
        .enumerate()
        .map(|(t, id)| {
            let changed: serde_json::Map<String, Value> = PHASES
                .iter()
                .filter_map(|&ph| {
                    let in_phase: Vec<&Answer> = positions
                        .iter()
                        .zip(&answers)
                        .filter(|(p, _)| p.phase == ph)
                        .map(|(_, a)| a)
                        .collect();
                    (!in_phase.is_empty()).then(|| {
                        let n = in_phase.iter().filter(|a| a.changed[t]).count();
                        (
                            phase_name(ph).to_string(),
                            json!(n as f64 / in_phase.len() as f64),
                        )
                    })
                })
                .collect();
            json!({"toggle": id, "changed": changed})
        })
        .collect();
    let solo: Vec<(bool, bool)> = answers.iter().filter_map(|a| a.solo_brez).collect();
    let share = |f: fn(&(bool, bool)) -> bool| {
        if solo.is_empty() {
            Value::Null
        } else {
            json!(solo.iter().filter(|x| f(x)).count() as f64 / solo.len() as f64)
        }
    };
    json!({
        "model": label,
        "seed": settings.seed,
        "positions_per_phase": settings.positions,
        "max_deals": settings.max_deals,
        "deals_played": next,
        "engine_version": tarok_engine::VERSION,
        "bots_version": crate::VERSION,
        "choice_rule": ChoiceRule::LikelyBeforePlay.name(),
        "rules_plan": {"default_share": 0.0, "play_share": 0.5,
                       "toggles": SCORING_TOGGLES.iter().chain(&PLAY_TOGGLES).collect::<Vec<_>>()},
        "positions": count,
        "positions_hash": format!("{hash:016x}"),
        "toggles": toggles,
        "s31": {
            "bidding_positions_with_solo_brez_legal": solo.len(),
            "solo_brez_a": share(|x| x.0),
            "solo_brez_b": share(|x| x.1),
        },
    })
}
