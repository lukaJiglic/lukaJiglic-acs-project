//! How much the draws know about the hidden cards (spec 044, criteria 3, 12
//! and 17). From `src\bots`:
//!
//! ```text
//! cargo run --release --bin guess_bits -- MODEL DEALS SEED THREADS TABLE POOL OUT
//! ```
//!
//! `TABLE` is `agents` (the agent of the app in all four seats), `guest`
//! (one seat is `rule-v0`) or `strangers` (three are). At every card decision
//! of an agent's seat with two or more legal cards, outside klop and berač,
//! `POOL` even draws are made. For each power a they are weighted, and the
//! share of the weight that puts an unseen card in its true place gives its
//! bits. The number is the bits saved per unseen card against the even draws,
//! with a 95% interval by deal. The shares are smoothed as in research note
//! 08: 5% of the even draws are mixed in, and no share is under 0.0001. The
//! network's own shares stand beside them, not smoothed but for that floor.
//! The true hands are read only to judge.

use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::arena::deal_of;
use tarok_bots::likely_hands::Guess;
use tarok_bots::play_choice::{choose_card, view_stream};
use tarok_bots::redraw::Redrawer;
use tarok_bots::search::draw_stream;
use tarok_bots::side_table::defends;
use tarok_bots::{Bot, BotView, Model, OneDecision, RuleBot};
use tarok_engine::{CardSet, Game, Phase, Rules, Seat};

const USAGE: &str = "usage: guess_bits MODEL DEALS SEED THREADS TABLE POOL OUT";
const POWERS: [f64; 4] = [0.0, 0.25, 0.5, 1.0];
/// The powers, then the network's own shares.
const KINDS: usize = POWERS.len() + 1;
const SMOOTH: f64 = 0.05;
const FLOOR: f64 = 1e-4;

/// The sums of one deal and one side.
#[derive(Clone, Copy, Default)]
struct Sums {
    positions: f64,
    cards: f64,
    bits: [f64; KINDS],
    /// Brier score, summed over the cards; the last is an even guess over
    /// the possible places (G9).
    brier: [f64; KINDS + 1],
    /// The hidden called king: positions, and where the likeliest is right.
    kings: f64,
    king_right: [f64; KINDS],
    /// The number of different draws the weights are worth.
    worth: [f64; KINDS],
}

/// One decision: the shares of every kind against the true hands.
fn judge(decision: &OneDecision, view: &BotView<'_>, truth: &[CardSet; 4], pool: usize) -> Sums {
    let guess = Guess::new(decision, view);
    let mut redrawer = Redrawer::from_view(view.public(), view.own());
    let mut draws: Vec<[CardSet; 4]> = Vec::with_capacity(pool);
    let mut tries = 0;
    while draws.len() < pool && tries < 4 * pool as u64 {
        if let Ok(r) = redrawer.draw(draw_stream(view_stream(view), tries)) {
            draws.push(Seat::ALL.map(|s| r.game.private(s).hand()));
        }
        tries += 1;
    }
    let mut sums = Sums::default();
    if draws.is_empty() {
        return sums;
    }
    let ln: Vec<f64> = draws.iter().map(|h| guess.ln_weight(h)).collect();
    let top = ln.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let weights = POWERS.map(|a| {
        let w: Vec<f64> = ln.iter().map(|x| (a * (x - top)).exp()).collect();
        let total: f64 = w.iter().sum();
        w.into_iter().map(|x| x / total).collect::<Vec<f64>>()
    });
    sums.positions = 1.0;
    for (worth, w) in sums.worth.iter_mut().zip(&weights) {
        *worth = 1.0 / w.iter().map(|x| x * x).sum::<f64>();
    }
    let king = view.public().called_king();
    for card in guess.unseen() {
        let is = guess.place(truth, card);
        let mut shares = [[0.0; 4]; KINDS + 1];
        for (d, hands) in draws.iter().enumerate() {
            let p = guess.place(hands, card);
            for (share, w) in shares.iter_mut().zip(&weights) {
                share[p] += w[d];
            }
        }
        let even = shares[0];
        for share in &mut shares[1..POWERS.len()] {
            for (x, e) in share.iter_mut().zip(even) {
                *x = (1.0 - SMOOTH) * *x + SMOOTH * e;
            }
        }
        shares[KINDS - 1] = std::array::from_fn(|p| guess.share(card, p));
        let places = shares[KINDS - 1].iter().filter(|&&x| x > 0.0).count() as f64;
        shares[KINDS] = shares[KINDS - 1].map(|x| if x > 0.0 { 1.0 / places } else { 0.0 });
        sums.cards += 1.0;
        for (kind, share) in shares.iter().enumerate() {
            let brier = |(p, x): (usize, &f64)| (x - f64::from(u8::from(p == is))).powi(2);
            sums.brier[kind] += share.iter().enumerate().map(brier).sum::<f64>();
            if kind == KINDS {
                continue;
            }
            let total: f64 = share.iter().map(|x| x.max(FLOOR)).sum();
            sums.bits[kind] -= (share[is].max(FLOOR) / total).log2();
            if Some(card) == king {
                let best = (0..4).max_by(|&a, &b| share[a].total_cmp(&share[b]));
                sums.king_right[kind] += f64::from(u8::from(best == Some(is)));
            }
        }
        sums.kings += f64::from(u8::from(Some(card) == king));
    }
    sums
}

/// The ratio of two sums over the deals, with its 95% interval by deal.
fn ratio(rows: &[(f64, f64)]) -> Value {
    let (a, b) = rows.iter().fold((0.0, 0.0), |s, r| (s.0 + r.0, s.1 + r.1));
    let mean = a / b;
    let n = rows.len() as f64;
    let spread: f64 = rows.iter().map(|r| (r.0 - mean * r.1).powi(2)).sum();
    let half = 1.96 * (spread * n / (n - 1.0)).sqrt() / b;
    json!({"mean": mean, "low": mean - half, "high": mean + half})
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 7 {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let bytes = std::fs::read(&args[0]).expect("the model");
    let model = Arc::new(
        Model::from_bytes(&bytes)
            .expect("a model")
            .with_home_suits(),
    );
    let number = |i: usize| -> u64 { args[i].parse().expect(USAGE) };
    let (deals, seed, threads, pool) = (number(1), number(2), number(3), number(5) as usize);
    let table = args[4].as_str();
    assert!(matches!(table, "agents" | "guest" | "strangers"), "{USAGE}");
    // One seat of four, another one in every deal, is the odd one out.
    let agent = |d: u64, s: Seat| match table {
        "agents" => true,
        "guest" => s.index() as u64 != d % 4,
        _ => s.index() as u64 == d % 4,
    };
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads as usize)
        .build_global()
        .expect("the thread pool");
    let started = std::time::Instant::now();
    // By deal: the declarer's side and the defence.
    let rows: Vec<[Sums; 2]> = (0..deals)
        .into_par_iter()
        .map(|d| {
            let (_, deal, dealer) = deal_of(seed, d);
            let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
            let mut caches: Vec<_> = (0..4).map(|_| model.new_seat()).collect();
            let mut out = [Sums::default(); 2];
            while let Some(seat) = game.to_act() {
                let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
                let action = if agent(d, seat) {
                    let cache = &mut caches[seat.index()];
                    let decision = OneDecision::cached(&model, cache, &view).expect("an answer");
                    let fits = view.public().contract().is_some_and(|c| !c.is_negative());
                    if game.phase() == Phase::Play && view.legal().len() > 1 && fits {
                        let truth = Seat::ALL.map(|s| game.private(s).hand());
                        let x = judge(&decision, &view, &truth, pool);
                        let sums = &mut out[usize::from(defends(&view))];
                        sums.positions += x.positions;
                        sums.cards += x.cards;
                        sums.kings += x.kings;
                        for k in 0..KINDS {
                            sums.bits[k] += x.bits[k];
                            sums.brier[k] += x.brier[k];
                            sums.king_right[k] += x.king_right[k];
                            sums.worth[k] += x.worth[k];
                        }
                        sums.brier[KINDS] += x.brier[KINDS];
                    }
                    choose_card(&decision, &view).map_or(decision.most_likely(), |c| c.action)
                } else {
                    RuleBot::new().act(&view).action
                };
                game.apply(action).expect("a legal action");
            }
            out
        })
        .collect();
    let mut groups = Vec::new();
    for (name, sides) in [
        ("all", &[0usize, 1][..]),
        ("declarer's side", &[0]),
        ("defence", &[1]),
    ] {
        let column = |f: &dyn Fn(&Sums) -> (f64, f64)| -> Vec<(f64, f64)> {
            rows.iter()
                .map(|r| {
                    let both = sides.iter().map(|&s| f(&r[s]));
                    both.fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1))
                })
                .filter(|r| r.1 > 0.0)
                .collect()
        };
        let total =
            |f: &dyn Fn(&Sums) -> f64| column(&|s| (f(s), 1.0)).iter().map(|r| r.0).sum::<f64>();
        println!(
            "{name}: {} positions, {} unseen cards",
            total(&|s| s.positions),
            total(&|s| s.cards)
        );
        let mut kinds = Vec::new();
        for k in 0..KINDS {
            let kind = POWERS
                .get(k)
                .map_or("the network's shares".to_string(), |a| format!("a = {a}"));
            let saved = ratio(&column(&|s| (s.bits[0] - s.bits[k], s.cards)));
            let brier = 1.0 - total(&|s| s.brier[k]) / total(&|s| s.brier[KINDS]);
            let king = total(&|s| s.king_right[k]) / total(&|s| s.kings);
            // Only the weighted draws have it.
            let worth =
                (k < POWERS.len()).then(|| total(&|s| s.worth[k]) / total(&|s| s.positions));
            let draws = worth.map_or(String::new(), |w| format!(", worth {w:.0} draws"));
            println!(
                "  {kind:<21} bits saved {:+.4} ({:+.4} to {:+.4}), Brier against an even guess {:+.1}%, called king right {:.1}%{draws}",
                saved["mean"].as_f64().unwrap_or(f64::NAN),
                saved["low"].as_f64().unwrap_or(f64::NAN),
                saved["high"].as_f64().unwrap_or(f64::NAN),
                100.0 * brier,
                100.0 * king
            );
            kinds.push(json!({
                "draws": kind, "bits_saved": saved, "brier_gain": brier,
                "called_king_right": king, "worth_draws": worth,
            }));
        }
        groups.push(json!({
            "group": name, "positions": total(&|s| s.positions), "cards": total(&|s| s.cards),
            "hidden_kings": total(&|s| s.kings), "kinds": kinds,
        }));
    }
    let file = json!({
        "model": args[0], "table": table, "deals": deals, "seed": seed, "pool": pool,
        "seconds": started.elapsed().as_secs_f64(), "groups": groups,
        "note": "bits saved per unseen card against the even draws of the same pool; intervals by deal",
    });
    std::fs::write(&args[6], serde_json::to_string_pretty(&file).expect("json"))
        .expect("the out file");
    ExitCode::SUCCESS
}
