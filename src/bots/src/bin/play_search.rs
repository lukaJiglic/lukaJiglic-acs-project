//! What the search in card play gains, by role (spec 040, criterion 4), and
//! what the cards cost that it turns down (criterion 12). From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin play_search -- gain  MODEL DEALS SEED THREADS
//! cargo run --release --features arena --bin play_search -- coach MODEL DEALS SEED THREADS [RULE [fresh=guess]]
//! ```
//!
//! `gain`: every deal is played once by the network alone in all seats, and
//! four times with the search in one seat. The difference of that seat's
//! result is the gain, in relative points, with a 95% interval over the
//! deals.
//!
//! `coach`: in self-play with the search, each card it turns down is
//! measured again on fresh redraws, the deals finished by the network with
//! its most likely actions: another finisher and other draws than those the
//! search chose by. The cards are grouped by the loss the search gave. It
//! also counts the decisions, and those where no redraw was made and the
//! base card was played (criterion 6). `RULE` is the search that plays and
//! turns down, `search` if not named, or another one, such as
//! `likely-512-0.5` (spec 044, criterion 18). `MODEL` may be `FILE+BELIEF`. The fresh redraws are even, or with
//! `fresh=guess` dealt from the guess of the network, as `exact-0.67-…` deals
//! them (spec 046): even hands leave out what the search knows.

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use rayon::prelude::*;
use tarok_bots::arena::{Interval, interval, play_seating, read_model};
use tarok_bots::likely_hands::Guess;
use tarok_bots::net::{ChoiceRule, exp_neg};
use tarok_bots::one_decision::guesses;
use tarok_bots::play_choice::EXACT_POWER;
use tarok_bots::random::Letter;
use tarok_bots::redraw::Redrawer;
use tarok_bots::search::draw_stream;
use tarok_bots::{Bot, BotView, Key, Model, NetBot, NetMaker, OneDecision};
use tarok_engine::encode::rewards;
use tarok_engine::{Contract, Game, Phase, Seat};

const USAGE: &str = "usage: play_search gain MODEL DEALS SEED THREADS | coach MODEL DEALS SEED THREADS [RULE [fresh=guess]]";
const ROLES: [&str; 5] = [
    "declarer",
    "called partner",
    "opponent, declarer with a partner",
    "opponent, declarer alone",
    "klop",
];

fn role(game: &Game, seat: Seat) -> usize {
    let public = game.public();
    let full = game.full();
    if public.contract() == Some(Contract::Klop) {
        4
    } else if public.declarer() == Some(seat) {
        0
    } else if full.on_declarer_side(seat) {
        1
    } else if full.partner().is_some() {
        2
    } else {
        3
    }
}

fn line(name: &str, i: Interval, n: usize, what: &str) {
    println!(
        "  {name:<36} {:+.2} ({:+.2} to {:+.2}), {n} {what}",
        i.mean, i.low, i.high
    );
}

fn gain(model: &Arc<Model>, deals: u64, seed: u64) {
    let maker = |rule: ChoiceRule| NetMaker {
        model: Arc::clone(model),
        name: rule.name(),
        rule,
    };
    let with = maker(ChoiceRule::Search);
    let alone = maker(ChoiceRule::LikelyEverywhere);
    let rows: Vec<[Option<f64>; 6]> = (0..deals)
        .into_par_iter()
        .map(|d| {
            let base = play_seating(seed, d, 0, [&alone, &alone]).expect("a deal");
            let mut sums = [(0.0, 0.0); 6];
            for seat in Seat::ALL {
                let k = seat.index();
                let x = play_seating(seed, d, k, [&with, &alone]).expect("a deal");
                let diff = f64::from(x.rewards[k] - base.rewards[k]) * 50.0;
                for r in [role(&x.game, seat), 5] {
                    sums[r].0 += diff;
                    sums[r].1 += 1.0;
                }
            }
            sums.map(|(sum, n)| (n > 0.0).then(|| sum / n))
        })
        .collect();
    println!("the search in one seat against the network alone, {deals} deals, seed {seed}");
    for r in (0..6).rev() {
        let v: Vec<f64> = rows.iter().filter_map(|x| x[r]).collect();
        if v.len() > 4 {
            let name = ROLES.get(r).copied().unwrap_or("all seats");
            line(name, interval(&v), v.len(), "deals");
        }
    }
}

/// The groups of the coach: from the loss on the search's own draws.
const GROUPS: [&str; 7] = [
    "not sure (under 2 standard errors)",
    "sure, under 3 points",
    "sure, 3 to 6",
    "sure, 6 to 9",
    "sure, 9 to 13",
    "sure, 13 to 22",
    "sure, 22 and more",
];

fn group(loss: f64, error: f64) -> usize {
    if loss <= 0.0 || loss <= 2.0 * error {
        return 0;
    }
    1 + [3.0, 6.0, 9.0, 13.0, 22.0]
        .iter()
        .filter(|&&from| loss >= from)
        .count()
}

fn bots(model: &Arc<Model>, key: Key, rule: ChoiceRule) -> Vec<NetBot> {
    Seat::ALL
        .iter()
        .map(|s| {
            let seat = s.index() as u8;
            NetBot::with_rule(Arc::clone(model), Key { seat, ..key }, rule)
        })
        .collect()
}

fn view(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// The seat's result when the network finishes the deal.
fn finish(model: &Arc<Model>, game: &Game, key: Key, seat: Seat) -> f64 {
    let mut game = game.clone();
    let mut seats = bots(model, key, ChoiceRule::LikelyEverywhere);
    while let Some(s) = game.to_act() {
        let action = seats[s.index()].act(&view(&game)).action;
        game.apply(action).expect("legal");
    }
    let score = game.score().expect("over");
    f64::from(rewards(&score).paper_reward[seat.index()]) * 50.0
}

/// Fresh draws per measured card, and measured decisions per deal.
const DRAWS: u64 = 16;

fn coach(model: &Arc<Model>, deals: u64, seed: u64, rule: ChoiceRule, by_guess: bool) {
    let (searched, drawless) = (AtomicU64::new(0), AtomicU64::new(0));
    // Per deal and group: the sum of the measured losses and their number.
    let rows: Vec<[(f64, f64); 7]> = (0..deals)
        .into_par_iter()
        .map(|d| {
            let (_, deal, dealer) = tarok_bots::arena::deal_of(seed, d);
            let key = Key {
                seed,
                deal: d,
                seat: 0,
                letter: Letter::A,
            };
            let mut game = Game::new(&deal, dealer);
            let mut seats = bots(model, key, rule);
            let mut sums = [(0.0, 0.0); 7];
            let mut step = 0u64;
            while let Some(seat) = game.to_act() {
                step += 1;
                let action = seats[seat.index()].act(&view(&game)).action;
                let look = draw_stream(draw_stream(seed, d), step);
                if game.phase() == Phase::Play {
                    let v = view(&game);
                    let decision = OneDecision::whole(model, &v).expect("an answer");
                    let choice = rule.card(&decision, &v);
                    if let Some(choice) = &choice {
                        searched.fetch_add(1, Ordering::Relaxed);
                        drawless.fetch_add(u64::from(choice.draws == 0), Ordering::Relaxed);
                    }
                    // One decision in 24, and there one other card of each group.
                    if let Some(choice) = choice.filter(|_| look.is_multiple_of(24)) {
                        let mut taken = [false; 7];
                        let n = choice.cards.len();
                        for i in 0..n {
                            let c = choice.cards[(i + look as usize / 64) % n];
                            let g = group(c.loss, c.error);
                            if c.action == choice.action || taken[g] {
                                continue;
                            }
                            taken[g] = true;
                            let mut redrawer = Redrawer::from_view(v.public(), v.own());
                            let table = (by_guess && guesses(&v))
                                .then(|| {
                                    let guess = Guess::new(&decision, &v);
                                    redrawer.exact(|x, p| exp_neg(EXACT_POWER * guess.ln_at(x, p)))
                                })
                                .flatten();
                            let (mut sum, mut made) = (0.0, 0.0);
                            for k in 0..DRAWS {
                                let fresh = draw_stream(look, k ^ 0xC0AC);
                                let drawn = match &table {
                                    Some(table) => {
                                        redrawer.draw_exact(table, fresh).map(|(r, _)| r)
                                    }
                                    None => redrawer.draw(fresh),
                                };
                                let Ok(r) = drawn else {
                                    continue;
                                };
                                let value = |a| {
                                    let mut g = r.game.clone();
                                    g.apply(a).expect("legal");
                                    finish(model, &g, key, seat)
                                };
                                sum += value(choice.action) - value(c.action);
                                made += 1.0;
                            }
                            if made > 0.0 {
                                sums[g].0 += sum / made;
                                sums[g].1 += 1.0;
                            }
                        }
                    }
                }
                game.apply(action).expect("legal");
            }
            sums
        })
        .collect();
    println!(
        "{} decisions searched, {} without a redraw",
        searched.into_inner(),
        drawless.into_inner()
    );
    println!(
        "cards the search turned down, on {DRAWS} fresh {} finished by the network, {deals} deals, seed {seed}, {}",
        if by_guess {
            "hands by the guess"
        } else {
            "redraws"
        },
        rule.name()
    );
    for (g, name) in GROUPS.iter().enumerate() {
        // The mean over cards; the interval by the ratio over the deals.
        let cards: f64 = rows.iter().map(|r| r[g].1).sum();
        if cards < 20.0 {
            continue;
        }
        let mean = rows.iter().map(|r| r[g].0).sum::<f64>() / cards;
        let n = rows.len() as f64;
        let spread: f64 = rows
            .iter()
            .map(|r| (r[g].0 - mean * r[g].1).powi(2))
            .sum::<f64>()
            / (n * (n - 1.0));
        let half = 1.96 * spread.sqrt() / (cards / n);
        let i = Interval {
            mean,
            low: mean - half,
            high: mean + half,
            sd: half / 1.96 * n.sqrt(),
        };
        line(name, i, cards as usize, "cards");
    }
}

fn main() -> ExitCode {
    let a: Vec<String> = std::env::args().skip(1).collect();
    // Without the word the fresh redraws are even.
    let by_guess = a.last().is_some_and(|x| x == "fresh=guess");
    let a = &a[..a.len() - usize::from(by_guess)];
    let (a, rule) = match a {
        [first @ .., name] if first.len() == 5 && first[0] == "coach" => {
            (first, ChoiceRule::from_name(name))
        }
        all => (all, Some(ChoiceRule::Search)),
    };
    let ([what, path, deals, seed, threads], Some(rule)) =
        (a, rule.filter(|r| r.draws().is_some()))
    else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let (Ok(deals), Ok(seed), Ok(threads)) = (deals.parse(), seed.parse(), threads.parse()) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let model = match read_model(path) {
        // As the app loads it.
        Ok(model) => Arc::new(model.with_home_suits()),
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()
        .expect("the threads");
    match what.as_str() {
        "gain" => gain(&model, deals, seed),
        "coach" => coach(&model, deals, seed, rule, by_guess),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
