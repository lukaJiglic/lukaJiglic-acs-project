//! Spec 027, criteria 5 and 7: G11 for the shipped network, and the share of
//! learner moves that get a counterfactual. From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin attribution -- MODEL BASE_SEED DECISIONS OUT.json
//! ```
//!
//! **The decisions.** The network plays all four seats with its most likely
//! action on seeded deals. Every third decision with a choice is taken, until
//! `DECISIONS` of them have at least three cards that can be tested.
//!
//! **(a) Randomisation.** The same attribution, of the same choice on the
//! same changed hands, from the network and from one with random weights
//! (each tensor redrawn normal with its own mean and spread). Spearman's rank
//! correlation per decision; the mean over decisions.
//!
//! **(b) Deletion.** The top 1, 2 and 3 cards by attribution are replaced by
//! cards that the attribution did not use; the same for three cards in a
//! random order. The area is the mean of π(choice) over the three steps, each
//! the mean of [`TRIES`] replacements. The difference, attribution order
//! minus random order, with its 95% interval.
//!
//! **Criterion 7.** Where `rule-v0`, the stand-in learner, would act unlike
//! the agent: on how many such decisions a counterfactual is found.

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Instant;

use rayon::prelude::*;
use tarok_bots::arena::deal_of;
use tarok_bots::attribution::{
    Attribution, Swap, agent_action, attribution, changed_hand, changed_hands, counterfactual,
};
use tarok_bots::{Bot, BotView, Model, OneDecision, RuleBot};
use tarok_engine::net::weights::{self, Dtype, Tensor};
use tarok_engine::{Action, Card, Game, Phase};

/// Replacements drawn for one step of a deletion curve.
const TRIES: u64 = 8;

/// SplitMix64.
fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The weight file with every float tensor redrawn: normal, with the mean and
/// the spread of the tensor it replaces.
fn randomised(bytes: &[u8]) -> Vec<u8> {
    let file = weights::parse(bytes).expect("a weight file");
    let mut state = 0x0270_u64;
    let mut unit = || {
        state = mix(state);
        ((state >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    };
    let tensors: Vec<(String, Tensor)> = file
        .tensors
        .iter()
        .map(|(name, t)| {
            if !matches!(t.dtype(), Dtype::F32 | Dtype::F16) {
                return (name.clone(), t.clone());
            }
            let values = t.to_f32();
            let n = values.len() as f64;
            let mean = values.iter().map(|&v| f64::from(v)).sum::<f64>() / n;
            let spread = (values
                .iter()
                .map(|&v| (f64::from(v) - mean).powi(2))
                .sum::<f64>()
                / n)
                .sqrt();
            let drawn: Vec<f32> = values
                .iter()
                .map(|_| {
                    let normal =
                        (-2.0 * unit().ln()).sqrt() * (std::f64::consts::TAU * unit()).cos();
                    (mean + spread * normal) as f32
                })
                .collect();
            let shape = t.shape().to_vec();
            let new = match t.dtype() {
                Dtype::F16 => Tensor::f16_from_f32(shape, &drawn),
                _ => Tensor::f32(shape, drawn),
            };
            (name.clone(), new)
        })
        .collect();
    weights::write(&tensors, &file.metadata)
}

fn view_of(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// Every third decision with a choice of one self-play deal.
fn decisions_of(model: &Model, base: u64, d: u64) -> Vec<Game> {
    let (_, deal, dealer) = deal_of(base, d);
    let mut game = Game::new(&deal, dealer);
    let mut out = Vec::new();
    let mut seen = 0;
    while game.phase() != Phase::Over {
        let action = OneDecision::whole(model, &view_of(&game))
            .expect("reads")
            .most_likely();
        if game.legal_actions().len() > 1 {
            if seen % 3 == 0 {
                out.push(game.clone());
            }
            seen += 1;
        }
        game.apply(action).expect("legal");
    }
    out
}

fn ranks(x: &[f64]) -> Vec<f64> {
    x.iter()
        .map(|&v| {
            let below = x.iter().filter(|&&o| o < v).count() as f64;
            let same = x.iter().filter(|&&o| o == v).count() as f64;
            below + (same - 1.0) / 2.0
        })
        .collect()
}

/// Spearman's rank correlation; None if a side is constant.
fn spearman(a: &[f64], b: &[f64]) -> Option<f64> {
    let (a, b) = (ranks(a), ranks(b));
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let cov: f64 = a.iter().zip(&b).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let va: f64 = a.iter().map(|x| (x - ma).powi(2)).sum();
    let vb: f64 = b.iter().map(|y| (y - mb).powi(2)).sum();
    (va > 0.0 && vb > 0.0).then(|| cov / (va * vb).sqrt())
}

fn pi(model: &Model, game: &Game, choice: Action) -> f64 {
    OneDecision::whole(model, &view_of(game))
        .expect("reads")
        .probabilities()
        .into_iter()
        .find(|(a, _)| *a == choice)
        .map_or(0.0, |(_, p)| p)
}

/// The mean π(choice) with `cards` replaced by cards their attribution did
/// not use. None if no such replacement replays.
fn deleted(
    model: &Model,
    game: &Game,
    choice: Action,
    rows: &[&Attribution],
    seed: u64,
) -> Option<f64> {
    let view = view_of(game);
    let valid = changed_hands(&view);
    let others: Vec<Vec<Card>> = rows
        .iter()
        .map(|row| {
            valid
                .iter()
                .filter(|s| s.out == row.card && !row.replacements.contains(&s.into))
                .map(|s| s.into)
                .collect()
        })
        .collect();
    if others.iter().any(Vec::is_empty) {
        return None;
    }
    let mut got = Vec::new();
    for t in 0..8 * TRIES {
        let mut swaps: Vec<Swap> = Vec::new();
        for (i, (row, cards)) in rows.iter().zip(&others).enumerate() {
            let free: Vec<Card> = cards
                .iter()
                .copied()
                .filter(|&c| swaps.iter().all(|s| s.into != c))
                .collect();
            if free.is_empty() {
                break;
            }
            let k = mix(seed ^ mix(t << 8 | i as u64)) % free.len() as u64;
            swaps.push(Swap {
                out: row.card,
                into: free[k as usize],
            });
        }
        if swaps.len() < rows.len() {
            continue;
        }
        if let Some(changed) = changed_hand(&view, &swaps) {
            got.push(pi(model, &changed, choice));
            if got.len() as u64 == TRIES {
                break;
            }
        }
    }
    (!got.is_empty()).then(|| got.iter().sum::<f64>() / got.len() as f64)
}

/// The area under a deletion curve over the first three of `order`.
fn area(
    model: &Model,
    game: &Game,
    choice: Action,
    order: &[&Attribution],
    seed: u64,
) -> Option<[f64; 3]> {
    let mut out = [0.0; 3];
    for k in 0..3 {
        out[k] = deleted(model, game, choice, &order[..=k], seed ^ k as u64)?;
    }
    Some(out)
}

struct Row {
    phase: Phase,
    with: f64,
    correlation: Option<f64>,
    curves: Option<([f64; 3], [f64; 3])>,
    seconds: f64,
}

fn measure(model: &Model, random: &Model, game: &Game, i: u64) -> Option<Row> {
    let view = view_of(game);
    let choice = OneDecision::whole(model, &view)
        .expect("reads")
        .most_likely();
    let start = Instant::now();
    let rows = attribution(model, &view, choice);
    let seconds = start.elapsed().as_secs_f64();
    if rows.len() < 3 {
        return None;
    }
    let control = attribution(random, &view, choice);
    let values = |a: &[Attribution]| a.iter().map(Attribution::value).collect::<Vec<_>>();
    let correlation = spearman(&values(&rows), &values(&control));
    let mut ranked: Vec<&Attribution> = rows.iter().collect();
    ranked.sort_by(|a, b| b.value().total_cmp(&a.value()));
    let mut shuffled: Vec<&Attribution> = rows.iter().collect();
    shuffled.sort_by_key(|r| mix(mix(i) ^ u64::from(r.card.index())));
    let seed = mix(0x0270_0000 ^ i);
    let curves =
        area(model, game, choice, &ranked, seed).zip(area(model, game, choice, &shuffled, seed));
    Some(Row {
        phase: game.phase(),
        with: rows[0].with,
        correlation,
        curves,
        seconds,
    })
}

/// The mean and the half width of its 95% interval.
fn interval(x: &[f64]) -> (f64, f64) {
    let n = x.len() as f64;
    let mean = x.iter().sum::<f64>() / n;
    let spread = x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    (mean, 1.96 * (spread / n).sqrt())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(path), Some(base), Some(want), Some(out)) = (
        args.first(),
        args.get(1).and_then(|a| a.parse::<u64>().ok()),
        args.get(2).and_then(|a| a.parse::<usize>().ok()),
        args.get(3),
    ) else {
        eprintln!("usage: attribution MODEL BASE_SEED DECISIONS OUT.json");
        return ExitCode::from(2);
    };
    let bytes = std::fs::read(path).expect("the model file");
    let mut model = Model::from_bytes(&bytes)
        .expect("a model")
        .with_home_suits();
    // The release's belief network beside it (spec 054).
    if let Ok(belief) =
        std::fs::read(std::path::Path::new(path).with_file_name("belief.safetensors"))
    {
        model = model.with_belief(&belief).expect("a belief network");
    }
    let random = Model::from_bytes(&randomised(&bytes))
        .expect("a model")
        .with_home_suits();

    let mut rows: Vec<Row> = Vec::new();
    let mut games: Vec<Game> = Vec::new();
    let mut deal = 0u64;
    while rows.len() < want {
        let batch: Vec<Game> = (deal..deal + 8)
            .into_par_iter()
            .flat_map_iter(|d| decisions_of(&model, base, d))
            .collect();
        deal += 8;
        let first = games.len() as u64;
        rows.par_extend(
            batch
                .par_iter()
                .enumerate()
                .filter_map(|(i, g)| measure(&model, &random, g, first + i as u64)),
        );
        games.extend(batch);
        eprintln!("{} of {want} decisions, {deal} deals", rows.len());
    }

    let correlations: Vec<f64> = rows.iter().filter_map(|r| r.correlation).collect();
    let (rank, rank_half) = interval(&correlations);
    let curves: Vec<([f64; 3], [f64; 3])> = rows.iter().filter_map(|r| r.curves).collect();
    let mean_of = |x: &[f64; 3]| x.iter().sum::<f64>() / 3.0;
    let differences: Vec<f64> = curves
        .iter()
        .map(|(a, b)| mean_of(a) - mean_of(b))
        .collect();
    let (difference, half) = interval(&differences);
    let step = |k: usize, attributed: bool| {
        curves
            .iter()
            .map(|(a, b)| if attributed { a[k] } else { b[k] })
            .sum::<f64>()
            / curves.len() as f64
    };
    let start_pi = rows
        .iter()
        .filter(|r| r.curves.is_some())
        .map(|r| r.with)
        .sum::<f64>()
        / curves.len() as f64;
    let mut seconds: Vec<f64> = rows.iter().map(|r| r.seconds).collect();
    seconds.sort_by(f64::total_cmp);
    let mut by_phase: BTreeMap<String, usize> = BTreeMap::new();
    let mut phase_times: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for r in &rows {
        *by_phase.entry(format!("{:?}", r.phase)).or_default() += 1;
        phase_times
            .entry(format!("{:?}", r.phase))
            .or_default()
            .push(r.seconds);
    }
    let slowest: serde_json::Map<String, serde_json::Value> = phase_times
        .into_iter()
        .map(|(phase, t)| (phase, serde_json::json!(t.into_iter().fold(0.0, f64::max))))
        .collect();

    // Criterion 7: the stand-in learner against the agent.
    let learner: Vec<(String, bool, f64)> = games
        .par_iter()
        .filter_map(|game| {
            let view = view_of(game);
            let wanted = RuleBot::new().act(&view).action;
            if wanted == agent_action(&model, &view) {
                return None;
            }
            let start = Instant::now();
            let found = counterfactual(&model, &view, wanted).is_some();
            Some((
                format!("{:?}", game.phase()),
                found,
                start.elapsed().as_secs_f64(),
            ))
        })
        .collect();
    let mut shares: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (phase, found, _) in &learner {
        let entry = shares.entry(phase.clone()).or_default();
        entry.0 += usize::from(*found);
        entry.1 += 1;
    }
    let mut times: Vec<f64> = learner.iter().map(|l| l.2).collect();
    times.sort_by(f64::total_cmp);
    let p95 = |x: &[f64]| x[(x.len() * 95).div_ceil(100) - 1];

    let rank_met = rank.abs() < 0.3;
    let deletion_met = difference + half < 0.0;
    let report = serde_json::json!({
        "spec": "027",
        "model": path,
        "base_seed": base,
        "deals": deal,
        "decisions": rows.len(),
        "by_phase": by_phase,
        "randomisation": {
            "spearman_mean": rank, "half_width": rank_half, "decisions": correlations.len(),
            "threshold": 0.3, "met": rank_met,
        },
        "deletion": {
            "decisions": curves.len(), "tries": TRIES,
            "pi_before": start_pi,
            "attribution_order": [step(0, true), step(1, true), step(2, true)],
            "random_order": [step(0, false), step(1, false), step(2, false)],
            "area_difference": difference, "half_width": half, "met": deletion_met,
        },
        "g11_met": rank_met && deletion_met,
        "counterfactual": shares.iter().map(|(phase, (found, all))| {
            (phase.clone(), serde_json::json!({ "found": found, "decisions": all }))
        }).collect::<serde_json::Map<_, _>>(),
        "seconds": {
            "attribution_median": seconds[seconds.len() / 2], "attribution_p95": p95(&seconds),
            "counterfactual_median": times[times.len() / 2], "counterfactual_p95": p95(&times),
            "threads": rayon::current_num_threads(),
            "attribution_max_by_phase": slowest,
        },
    });
    let text = serde_json::to_string_pretty(&report).expect("JSON");
    println!("{text}");
    std::fs::write(out, text + "\n").expect("the report file");
    ExitCode::SUCCESS
}
