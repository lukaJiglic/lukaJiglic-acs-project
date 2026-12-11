//! Spec 038, part 1 (D270, D276): what team-play errors cost. Spots come
//! from the model's self-play (all four seats the model, choice rule
//! likely-before-play, as E7). At each spot the hidden cards are redrawn
//! `--draws` times; every legal card is played and the deal finished by
//! the model in all seats with the choice rule `likely`. Losses are
//! cross-fitted over two halves of the draws (`tarok_bots::team_cost`).
//!
//! Run (cmd, from `src\bots`, release build). A timing sample first:
//!
//! ```text
//! target\release\team_cost --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --per-row 10 --draws 32 --seed 38100 --out results\eval\tarok-c2\team-cost-timing.json
//! target\release\team_cost --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --per-row 400 --draws 32 --seed 38100 --out results\eval\tarok-c2\team-cost.json
//! ```
//!
//! The f32 export of `tarok-c2`'s checkpoint (spec 038, criterion 1); the
//! release file in `models\tarok-c2` is f16. The file holds no wall time,
//! so a seeded run writes the same file twice; the time goes to the
//! console. Intervals are clustered by deal: spots of one deal are not
//! independent.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::arena::{Maker, play_seating};
use tarok_bots::net::ChoiceRule;
use tarok_bots::team_cost::{ROW_NAMES, SpotCost, measure, playout_value, policy, sample_spots};
use tarok_bots::{Bot, Key, Letter, Model, NetBot, NetMaker};
use tarok_engine::{Game, Seat};

const USAGE: &str =
    "usage: team_cost --model <file> --per-row <n> --draws <even n> --seed <n> --out <file.json>";

fn key(seed: u64, deal: u64, seat: Seat) -> Key {
    Key {
        seed,
        deal,
        seat: seat.index() as u8,
        letter: Letter::A,
    }
}

/// Mean and standard error, clustered by deal: the spots of one deal are
/// summed into one cluster (Liang and Zeger's sandwich, with the small-
/// sample factor G / (G - 1)).
fn mean_se(v: &[(u64, f64)]) -> (f64, f64) {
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

fn stats(v: &[(u64, f64)]) -> Value {
    if v.len() < 2 {
        return json!({"n": v.len(), "mean": v.first().map(|x| x.1)});
    }
    let (m, se) = mean_se(v);
    json!({"n": v.len(), "mean": m, "se": se, "low": m - 1.96 * se, "high": m + 1.96 * se})
}

/// The numbers of a set of spots.
fn numbers(costs: &[&SpotCost]) -> Value {
    let col = |f: fn(&SpotCost) -> f64| costs.iter().map(|c| (c.deal, f(c))).collect::<Vec<_>>();
    json!({
        "spots": costs.len(),
        "loss_played": stats(&col(|c| c.loss_played)),
        "loss_expected": stats(&col(|c| c.loss_expected)),
        "loss_rule_v0": stats(&col(|c| c.loss_rule)),
        "loss_highest": stats(&col(|c| c.loss_highest)),
        "played_is_best_share": stats(&col(|c| c.played_best)),
        "true_deal_rule_v0_minus_played": stats(&col(|c| c.true_rule_minus_played)),
        "true_deal_highest_minus_played": stats(&col(|c| c.true_highest_minus_played)),
    })
}

/// The numbers of a row or of all spots, with the two splits;
/// `rate`: spots per seat-deal.
fn block(costs: &[&SpotCost], rate: Option<f64>) -> Value {
    let differ: Vec<&SpotCost> = costs.iter().copied().filter(|c| c.values_differ).collect();
    let keep: Vec<&SpotCost> = costs.iter().copied().filter(|c| c.take_or_keep).collect();
    let mut out = numbers(costs);
    out["where_values_differ"] = numbers(&differ);
    out["where_take_or_keep"] = numbers(&keep);
    if let Some(rate) = rate {
        // Reading 4: mean loss x spots per seat-deal, halved (E1's unit).
        let cost = |f: fn(&SpotCost) -> f64| {
            let (m, se) = mean_se(&costs.iter().map(|c| (c.deal, f(c))).collect::<Vec<_>>());
            json!({"mean": m * rate / 2.0, "se": se * rate / 2.0,
                   "low": (m - 1.96 * se) * rate / 2.0, "high": (m + 1.96 * se) * rate / 2.0})
        };
        out["spots_per_seat_deal"] = json!(rate);
        out["cost_per_seat_deal_e1_unit_expected"] = cost(|c| c.loss_expected);
        out["cost_per_seat_deal_e1_unit_played"] = cost(|c| c.loss_played);
    }
    out
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut per_row, mut draws, mut seed, mut out) = (None, None, None, None, None);
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => model = Some(PathBuf::from(v)),
            ("--per-row", Some(v)) => per_row = v.parse::<usize>().ok(),
            ("--draws", Some(v)) => draws = v.parse::<usize>().ok(),
            ("--seed", Some(v)) => seed = v.parse::<u64>().ok(),
            ("--out", Some(v)) => out = Some(PathBuf::from(v)),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let (Some(path), Some(per_row), Some(draws), Some(seed), Some(out)) =
        (model, per_row, draws, seed, out)
    else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if draws < 2 || draws % 2 != 0 {
        eprintln!("--draws must be even and at least 2");
        return ExitCode::from(2);
    }
    let model = match std::fs::read(&path)
        .map_err(|e| e.to_string())
        .and_then(|b| Model::from_bytes(&b).map_err(|e| e.to_string()))
    {
        Ok(m) => Arc::new(m),
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return ExitCode::from(2);
        }
    };
    let maker = NetMaker {
        model: Arc::clone(&model),
        name: format!("net:{}:likely-before-play", path.display()),
        rule: ChoiceRule::LikelyBeforePlay,
    };
    let start = std::time::Instant::now();

    // Self-play until every row has its spots. All deals are kept, klop
    // too, so the counts give spots per seat-deal.
    let mut games: Vec<(u64, Game)> = Vec::new();
    let spots = loop {
        let next = games.len() as u64;
        let chunk: Vec<(u64, Game)> = (next..next + 500)
            .into_par_iter()
            .map(|d| {
                (
                    d,
                    play_seating(seed, d, 0, [&maker as &dyn Maker, &maker])
                        .expect("legal play")
                        .game,
                )
            })
            .collect();
        games.extend(chunk);
        let sample = sample_spots(&games, per_row);
        let full = (0..5).all(|r| sample.spots.iter().filter(|s| s.row == r).count() >= per_row);
        if full || games.len() >= 200_000 {
            break sample;
        }
    };
    let (spots, counts, outside) = (spots.spots, spots.counts, spots.outside);
    let deals = games.len() as u64;
    drop(games);
    eprintln!(
        "{} spots from {deals} deals of self-play ({:.0} s); measuring with {draws} draws",
        spots.len(),
        start.elapsed().as_secs_f64()
    );

    let finish = |g: &Game, seat: Seat| {
        playout_value(g, seat, &mut |s| {
            Box::new(NetBot::with_rule(
                Arc::clone(&model),
                key(seed, 0, s),
                ChoiceRule::LikelyEverywhere,
            )) as Box<dyn Bot>
        })
    };
    let done = AtomicUsize::new(0);
    let total = spots.len();
    let measured: Vec<Option<SpotCost>> = spots
        .par_iter()
        .enumerate()
        .map(|(i, s)| {
            let probs = policy(&model, s);
            let stream = seed ^ ((i as u64 + 1) << 20);
            let r = measure(s, &probs, draws, stream, &finish);
            let k = done.fetch_add(1, Ordering::Relaxed) + 1;
            if k.is_multiple_of(25) || k == total {
                eprintln!(
                    "  {k} of {total} spots, {:.0} s",
                    start.elapsed().as_secs_f64()
                );
            }
            r
        })
        .collect();
    let failed = measured.iter().filter(|m| m.is_none()).count();
    let mut failed_by_row = [0usize; 5];
    for (s, m) in spots.iter().zip(&measured) {
        if m.is_none() {
            failed_by_row[s.row] += 1;
        }
    }
    let costs: Vec<SpotCost> = measured.into_iter().flatten().collect();

    let seat_deals = 4.0 * deals as f64;
    let mut rows = Vec::new();
    let mut total_cost = (0.0, 0.0);
    for r in 0..5 {
        let c: Vec<&SpotCost> = costs.iter().filter(|c| c.row == r).collect();
        let rate = counts[r] as f64 / seat_deals;
        let mut b = block(&c, Some(rate));
        b["row"] = json!(ROW_NAMES[r]);
        b["spots_in_self_play"] = json!(counts[r]);
        b["spots_without_enough_draws"] = json!(failed_by_row[r]);
        if c.len() >= 2 {
            let (m, se) = mean_se(
                &c.iter()
                    .map(|x| (x.deal, x.loss_expected))
                    .collect::<Vec<_>>(),
            );
            total_cost.0 += m * rate / 2.0;
            total_cost.1 += (se * rate / 2.0).powi(2);
        }
        rows.push(b);
    }
    let all: Vec<&SpotCost> = costs.iter().collect();
    let se = total_cost.1.sqrt();
    let seconds = start.elapsed().as_secs_f64();
    let doc = json!({
        "model": maker.name,
        "finisher": "the model in all four seats, choice rule likely",
        "seed": seed,
        "engine_version": tarok_engine::VERSION,
        "draws_per_spot": draws,
        "spots_per_row_asked": per_row,
        "deals_of_self_play": deals,
        "spots_measured": costs.len(),
        "spots_without_enough_draws": failed,
        "spots_outside_the_rows": outside,
        "spots_per_seat_deal_all_rows": counts.iter().sum::<u64>() as f64 / seat_deals,
        "unit": "losses: the seat's paper reward x 50 per spot (E8's relative unit); costs: per seat-deal, halved, E1's points per deal",
        "rows": rows,
        "all_spots_unweighted": block(&all, None),
        "cost_per_seat_deal_e1_unit_expected_all_rows": {
            "mean": total_cost.0, "se": se, "low": total_cost.0 - 1.96 * se, "high": total_cost.0 + 1.96 * se
        },
        "intervals": "95%, clustered by deal",
        "each_spot": costs.iter().map(|c| json!({
            "row": c.row, "deal": c.deal, "values_differ": c.values_differ, "take_or_keep": c.take_or_keep,
            "loss_played": c.loss_played, "loss_expected": c.loss_expected, "loss_rule_v0": c.loss_rule,
            "loss_highest": c.loss_highest, "played_best": c.played_best,
            "true_rule_v0_minus_played": c.true_rule_minus_played,
            "true_highest_minus_played": c.true_highest_minus_played,
        })).collect::<Vec<_>>(),
    });
    println!(
        "team_cost: {} spots ({failed} without enough draws), {deals} deals, seed {seed}, {draws} draws, engine {}, {seconds:.0} s",
        costs.len(),
        tarok_engine::VERSION
    );
    for row in doc["rows"].as_array().unwrap() {
        let f = |k: &str| {
            row[k]["mean"]
                .as_f64()
                .map_or("n/a".into(), |x| format!("{x:+.2}"))
        };
        println!(
            "  {:<48} spots {:>4}  loss played {:>6} expected {:>6} rule-v0 {:>6} highest {:>6}  cost {:>6}",
            row["row"].as_str().unwrap(),
            row["spots"],
            f("loss_played"),
            f("loss_expected"),
            f("loss_rule_v0"),
            f("loss_highest"),
            f("cost_per_seat_deal_e1_unit_expected"),
        );
    }
    println!(
        "  cost per seat-deal, all rows (E1's unit): {:+.3} ({:+.3} to {:+.3})",
        total_cost.0,
        total_cost.0 - 1.96 * se,
        total_cost.0 + 1.96 * se
    );
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&out, serde_json::to_string_pretty(&doc).unwrap()) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(1);
    }
    println!("written: {}", out.display());
    ExitCode::SUCCESS
}
