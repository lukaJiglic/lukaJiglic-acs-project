//! What a search before the first card gains, one changed decision at a time
//! (spec 047). From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin ahead_step -- MODEL[+BELIEF] DEALS SEED THREADS HANDS OUT [PHASES]
//! ```
//!
//! The app's agent plays every deal in all four seats. At each king call,
//! talon pick, discard and choice between a kontra and saying nothing, the
//! search of `choose_ahead` is asked with each weight of [`LAMBDAS`]. Where
//! it takes another option than the network, the deal is finished on the true
//! hands by the agent in all seats after both, and the difference for the
//! deciding seat counts, in points. The sum over a deal is what one changed
//! decision at a time brings all four seats together. As in `one_step`, it
//! leaves out how changed decisions work together. `PHASES` are letters of
//! `AHEAD`, all if not named.

use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::arena::{deal_of, interval, read_model};
use tarok_bots::play_choice::{AHEAD, Ahead, agent_choice};
use tarok_bots::{BotView, Model, OneDecision, SeatAgent};
use tarok_engine::encode::rewards;
use tarok_engine::{Action, Game, Phase, Seat};

const USAGE: &str = "usage: ahead_step MODEL[+BELIEF] DEALS SEED THREADS HANDS OUT [PHASES]";
const LAMBDAS: [f64; 5] = [0.5, 1.0, 2.0, 4.0, 8.0];

/// Per phase and weight: the gain, and how often the choice changed.
type Row = [[(f64, f64); LAMBDAS.len()]; AHEAD.len()];

fn view(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// The agent finishes the deal in all seats: each seat's result in points.
fn finish(model: &Model, game: &Game, seats: &[SeatAgent; 4], first: Action) -> [f64; 4] {
    let (mut game, mut seats) = (game.clone(), seats.clone());
    game.apply(first).expect("a legal action");
    while let Some(seat) = game.to_act() {
        let v = view(&game);
        let decision = OneDecision::cached(model, &mut seats[seat.index()], &v).expect("an answer");
        let action = agent_choice(&decision, &v);
        game.apply(action).expect("a legal action");
    }
    let paper = rewards(&game.score().expect("over")).paper_reward;
    Seat::ALL.map(|s| f64::from(paper[s.index()]) * 50.0)
}

fn play(model: &Model, seed: u64, deal: u64, hands: usize, phases: &str) -> Row {
    let (_, cards, dealer) = deal_of(seed, deal);
    let mut game = Game::new(&cards, dealer);
    let mut seats = Seat::ALL.map(|_| model.new_seat());
    let mut row = Row::default();
    while let Some(seat) = game.to_act() {
        if game.phase() == Phase::Play {
            break;
        }
        let v = view(&game);
        let decision = OneDecision::cached(model, &mut seats[seat.index()], &v).expect("an answer");
        // The search is measured against the network's own choice. The rest of
        // the deal is played by the agent, which searches the later discards
        // itself since D398; the table of spec 047 is from before that.
        let network = decision.most_likely();
        let at = (AHEAD.iter()).position(|&(l, p)| p == game.phase() && phases.contains(l));
        if let Some(at) = at
            && let Some(ahead) = Ahead::new(&decision, &v, hands)
        {
            let mut ends: Vec<(Action, f64)> = Vec::new();
            for (k, lambda) in LAMBDAS.into_iter().enumerate() {
                let action = ahead.best(lambda);
                if action == network {
                    continue;
                }
                let mut end = |a: Action| {
                    if let Some(e) = ends.iter().find(|e| e.0 == a) {
                        return e.1;
                    }
                    let value = finish(model, &game, &seats, a)[seat.index()];
                    ends.push((a, value));
                    value
                };
                let gain = end(action) - end(network);
                row[at][k].0 += gain;
                row[at][k].1 += 1.0;
            }
        }
        game.apply(network).expect("a legal action");
    }
    row
}

fn main() -> ExitCode {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (a, phases) = match a.as_slice() {
        [first @ .., phases] if first.len() == 6 => (first, phases.as_str()),
        all => (all, "ktdo"),
    };
    let [model, deals, seed, threads, hands, out] = a else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let number = |x: &String| x.parse::<u64>().expect(USAGE);
    let (deals, seed) = (number(deals), number(seed));
    let hands = number(hands) as usize;
    let net = Arc::new(read_model(model).expect("the model").with_home_suits());
    rayon::ThreadPoolBuilder::new()
        .num_threads(number(threads) as usize)
        .build_global()
        .expect("the threads");
    let start = std::time::Instant::now();
    let rows: Vec<Row> = (0..deals)
        .into_par_iter()
        .map(|d| play(&net, seed, d, hands, phases))
        .collect();
    let mut lines: Vec<Value> = Vec::new();
    println!(
        "{deals} deals, seed {seed}, {hands} hands, {:.0} s; points per deal, one changed decision at a time",
        start.elapsed().as_secs_f64()
    );
    for (i, (letter, phase)) in AHEAD.iter().enumerate() {
        if !phases.contains(*letter) {
            continue;
        }
        for (k, lambda) in LAMBDAS.iter().enumerate() {
            let gains: Vec<f64> = rows.iter().map(|r| r[i][k].0).collect();
            let changed: f64 = rows.iter().map(|r| r[i][k].1).sum();
            let x = interval(&gains);
            println!(
                "{letter} {phase:?}, weight {lambda}: {:+.3} ({:+.3} to {:+.3}), {changed} changed",
                x.mean, x.low, x.high
            );
            lines.push(json!({"phase": letter.to_string(), "lambda": lambda, "mean": x.mean, "low": x.low, "high": x.high, "changed": changed}));
        }
    }
    let file = json!({"model": model, "deals": deals, "seed": seed, "hands": hands, "seconds": start.elapsed().as_secs_f64(), "lines": lines});
    std::fs::write(out, serde_json::to_string_pretty(&file).expect("JSON")).expect("the file");
    ExitCode::SUCCESS
}
