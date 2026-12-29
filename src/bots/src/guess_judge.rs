//! What a guess about the hidden cards is worth in bits (spec 044, criteria
//! 3, 10, 12, 13 and 17). Shared by `guess_bits` and `belief_judge`.

use serde_json::{Value, json};
use tarok_engine::{Card, CardSet, Seat};

use crate::likely_hands::Guess;
use crate::net::exp_neg;
use crate::play_choice::view_stream;
use crate::redraw::Redrawer;
use crate::search::draw_stream;
use crate::view::BotView;

/// The share of the even draws mixed into weighted ones, as in note 08.
pub const SMOOTH: f64 = 0.05;
/// No share counts as less.
pub const FLOOR: f64 = 1e-4;

/// Up to `pool` even draws of the hands behind `view`: the search's own.
pub fn even_draws(redrawer: &mut Redrawer, view: &BotView<'_>, pool: usize) -> Vec<[CardSet; 4]> {
    let mut draws = Vec::with_capacity(pool);
    let mut tries = 0;
    while draws.len() < pool && tries < 4 * pool as u64 {
        if let Ok(r) = redrawer.draw(draw_stream(view_stream(view), tries)) {
            draws.push(Seat::ALL.map(|s| r.game.private(s).hand()));
        }
        tries += 1;
    }
    draws
}

/// `n` hands drawn straight from the guess at the power `a` (spec 046).
pub fn exact_draws(
    redrawer: &Redrawer,
    view: &BotView<'_>,
    guess: &Guess,
    a: f64,
    n: usize,
) -> Vec<[CardSet; 4]> {
    let Some(draws) = redrawer.exact(|card, p| exp_neg(a * guess.ln_at(card, p))) else {
        return Vec::new();
    };
    (0..n as u64)
        .filter_map(|t| {
            let stream = draw_stream(view_stream(view), t);
            redrawer.draw_exact(&draws, stream).ok()
        })
        .map(|(r, _)| Seat::ALL.map(|s| r.game.private(s).hand()))
        .collect()
}

/// The weights of the draws for the power `a`; they add up to 1.
pub fn weights(guess: &Guess, draws: &[[CardSet; 4]], a: f64) -> Vec<f64> {
    let ln: Vec<f64> = draws.iter().map(|h| guess.ln_weight(h)).collect();
    let top = ln.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let w: Vec<f64> = ln.iter().map(|x| (a * (x - top)).exp()).collect();
    let total: f64 = w.iter().sum();
    w.into_iter().map(|x| x / total).collect()
}

/// The share of the weight that puts `card` at each place.
pub fn drawn_shares(guess: &Guess, draws: &[[CardSet; 4]], w: &[f64], card: Card) -> [f64; 4] {
    let mut shares = [0.0; 4];
    for (hands, w) in draws.iter().zip(w) {
        shares[guess.place(hands, card)] += w;
    }
    shares
}

/// Weighted shares with a little of the even ones.
pub fn smoothed(shares: [f64; 4], even: &[f64; 4]) -> [f64; 4] {
    std::array::from_fn(|p| (1.0 - SMOOTH) * shares[p] + SMOOTH * even[p])
}

/// The bits a guess needs to name the true place `is`.
pub fn bits(shares: &[f64; 4], is: usize) -> f64 {
    let total: f64 = shares.iter().map(|x| x.max(FLOOR)).sum();
    -(shares[is].max(FLOOR) / total).log2()
}

/// The Brier score of one card.
pub fn brier(shares: &[f64; 4], is: usize) -> f64 {
    let part = |(p, x): (usize, &f64)| (x - f64::from(u8::from(p == is))).powi(2);
    shares.iter().enumerate().map(part).sum()
}

/// An even guess over the places a card may lie at (G9).
pub fn even_guess(guess: &Guess, card: Card) -> [f64; 4] {
    let ok: [bool; 4] = std::array::from_fn(|p| guess.share(card, p) > 0.0);
    let n = ok.iter().filter(|&&x| x).count() as f64;
    ok.map(|x| if x { 1.0 / n } else { 0.0 })
}

/// The ratio of two sums over the deals, with its 95% interval by deal.
pub fn ratio(rows: &[(f64, f64)]) -> Value {
    let (a, b) = rows.iter().fold((0.0, 0.0), |s, r| (s.0 + r.0, s.1 + r.1));
    let mean = a / b;
    let n = rows.len() as f64;
    let spread: f64 = rows.iter().map(|r| (r.0 - mean * r.1).powi(2)).sum();
    let half = 1.96 * (spread * n / (n - 1.0)).sqrt() / b;
    json!({"mean": mean, "low": mean - half, "high": mean + half})
}
