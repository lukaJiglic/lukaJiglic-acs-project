//! Spec 043, criterion 1: the labels of the bids. A row holds only what
//! the seat sees and the results of whole deals, and is the same for any
//! number of threads.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::view_of;
use rayon::prelude::*;
use tarok_bots::arena::deal_of;
use tarok_bots::bid_labels::{
    BID_DRAWS, BidDeal, HEADER_BYTES, MAX_OPTIONS, MIN_SHARE, ROW_BYTES, bid_deal, declared,
    open_options, pick_stream, write_part,
};
use tarok_bots::labels::{DEAL_BYTES, NO_SLOT};
use tarok_bots::play_choice::choose_card_with;
use tarok_bots::redraw::Redrawer;
use tarok_bots::{Model, OneDecision};
use tarok_engine::{Action, Deal, Game, Phase, Rules};

/// `tarok-c5` with home suits, the base of the labels (reading 5).
fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c5/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
    }))
}

const BASE: u64 = 9_043;
const DEALS: u64 = 40;

fn one(i: u64) -> Option<BidDeal> {
    let (seed, _, dealer) = deal_of(BASE, i);
    bid_deal(&model(), seed, dealer, pick_stream(BASE, i))
}

/// The first deals of the test seed, made once.
fn deals() -> &'static Vec<(u64, Option<BidDeal>)> {
    static DEALT: OnceLock<Vec<(u64, Option<BidDeal>)>> = OnceLock::new();
    DEALT.get_or_init(|| (0..DEALS).into_par_iter().map(|i| (i, one(i))).collect())
}

fn rows() -> impl Iterator<Item = &'static BidDeal> {
    deals().iter().filter_map(|(_, d)| d.as_ref())
}

/// The deal of `d` up to its decision `n`.
fn replay(d: &BidDeal, n: usize) -> Game {
    let mut game = Game::with_rules(&Deal::from_seed(d.seed), d.dealer, [0; 4], Rules::DEFAULT);
    for &a in &d.actions[..n] {
        game.apply(a).unwrap();
    }
    game
}

/// The agent's action, written a second time: the search on the cards, the
/// most likely action before them.
fn agent(game: &Game) -> Action {
    let v = view_of(game);
    let decision = OneDecision::whole(&model(), &v).unwrap();
    choose_card_with(&decision, &v, usize::from(BID_DRAWS))
        .map_or_else(|| decision.most_likely(), |c| c.action)
}

#[test]
fn c01_the_options_come_from_the_view_only() {
    let mut compared = 0;
    for d in rows() {
        let game = replay(d, d.decision);
        assert_eq!(game.to_act(), Some(d.seat));
        assert_eq!(game.phase(), d.phase);
        let options = |g: &Game| {
            let v = view_of(g);
            open_options(&OneDecision::whole(&model(), &v).unwrap(), &v)
        };
        let own: Vec<(Action, f64)> = d.tried.iter().map(|t| (t.action, t.share)).collect();
        assert_eq!(options(&game), own);
        assert!(own.len() >= 2 && own.iter().all(|o| o.1 >= MIN_SHARE));
        assert_eq!(own[0].0, agent(&game), "the agent's own choice leads");
        let other = Redrawer::from_view(game.public(), game.private(d.seat))
            .draw(1)
            .unwrap();
        assert_ne!(other.game.full().hands(), game.full().hands());
        assert_eq!(options(&other.game), own);
        compared += 1;
    }
    assert!(compared >= 15, "{compared}");
}

/// Reading 2: the result of each option is that of the whole deal, all four
/// seats played by the agent, and the deal kept is the agent's own.
#[test]
fn c01_the_results_are_those_of_whole_deals() {
    for d in rows().take(5) {
        for (k, t) in d.tried.iter().enumerate() {
            let mut game = replay(d, d.decision);
            let mut actions = d.actions[..d.decision].to_vec();
            let mut next = t.action;
            loop {
                game.apply(next).unwrap();
                actions.push(next);
                if game.phase() == Phase::Over {
                    break;
                }
                next = agent(&game);
            }
            let entries = game.score().unwrap().entries();
            let own = f64::from(entries[d.seat.index()]);
            let others = f64::from(entries.iter().sum::<i32>()) - own;
            assert!((t.result - (own - others / 3.0)).abs() < 1e-3);
            assert_eq!(Some(t.contract), game.public().contract());
            assert_eq!(t.declares, game.public().declarer() == Some(d.seat));
            if k == 0 {
                assert_eq!(actions, d.actions);
                assert_eq!(entries, d.entries);
            }
        }
    }
}

/// Reading 1: every open bid and contract choice can be the one picked, and
/// a deal without one gives no row.
#[test]
fn c01_one_open_decision_per_deal() {
    let (mut several, mut later, mut none) = (0, 0, 0);
    for (i, row) in deals() {
        let (seed, _, dealer) = deal_of(BASE, *i);
        let mut game = Game::new(&Deal::from_seed(seed), dealer);
        let mut open = Vec::new();
        let mut n = 0;
        while matches!(game.phase(), Phase::Bidding | Phase::ContractChoice) {
            let v = view_of(&game);
            let decision = OneDecision::whole(&model(), &v).unwrap();
            if !open_options(&decision, &v).is_empty() {
                open.push(n);
            }
            let action = decision.most_likely();
            game.apply(action).unwrap();
            n += 1;
        }
        match row {
            None => {
                assert!(open.is_empty());
                none += 1;
            }
            Some(d) => {
                assert_eq!(d.open, open.len());
                let at = open.iter().position(|&n| n == d.decision).unwrap();
                several += usize::from(open.len() > 1);
                later += usize::from(at > 0);
            }
        }
    }
    assert!(
        several > 3 && later > 0 && later < several,
        "{later} of {several}"
    );
    println!("{none} deals without an open decision");
}

#[test]
fn c01_the_same_file_for_any_number_of_threads() {
    let part = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        let deals: Vec<(u32, BidDeal)> = pool.install(|| {
            (0..8u64)
                .into_par_iter()
                .filter_map(|i| one(i).map(|d| (i as u32, d)))
                .collect()
        });
        let mut out = Vec::new();
        write_part(8, &deals, &mut out);
        (deals.len(), out)
    };
    let (n, bytes) = part(1);
    assert!(n > 0);
    assert_eq!(bytes.len(), HEADER_BYTES + n * (DEAL_BYTES + ROW_BYTES));
    assert_eq!(part(4).1, bytes);
}

#[test]
fn the_part_file_holds_the_rows() {
    let (i, d) = deals()
        .iter()
        .find_map(|(i, d)| d.as_ref().map(|d| (*i as u32, d.clone())))
        .unwrap();
    let mut out = Vec::new();
    write_part(1_000, &[(i, d.clone())], &mut out);
    let u32_at = |at: usize| u32::from_le_bytes(out[at..at + 4].try_into().unwrap());
    let f32_at = |at: usize| f32::from_le_bytes(out[at..at + 4].try_into().unwrap());
    assert_eq!(&out[..4], b"S043");
    assert_eq!((u32_at(8), u32_at(12)), (1_000, 1));
    let row = HEADER_BYTES + DEAL_BYTES;
    assert_eq!((u32_at(HEADER_BYTES), u32_at(row)), (i, i));
    assert_eq!(out[row + 4] as usize, d.decision);
    assert_eq!(out[row + 5] as usize, d.seat.index());
    assert_eq!(out[row + 6] as usize, d.tried.len());
    assert_eq!(out[row + 7] == 1, d.phase == Phase::ContractChoice);
    let hand = replay(&d, d.decision).private(d.seat).hand();
    let taroks = hand.iter().filter(|c| c.suit().is_none()).count();
    assert_eq!(out[row + 9] as usize, taroks);
    let slots = row + 12;
    for k in 0..MAX_OPTIONS {
        let Some(t) = d.tried.get(k) else {
            assert_eq!(out[slots + k], NO_SLOT);
            continue;
        };
        assert_eq!(out[slots + k] as usize, t.action.slot());
        let contract = out[slots + MAX_OPTIONS + k];
        assert_eq!((contract & 127) as usize, t.contract.index());
        assert_eq!(contract >= 128, t.declares);
        assert_eq!(f32_at(slots + 2 * MAX_OPTIONS + 4 * k), t.result as f32);
        assert_eq!(f32_at(slots + 6 * MAX_OPTIONS + 4 * k), t.share as f32);
    }
}

/// Criterion 6: the count reads the same contract as the whole deal.
#[test]
fn c06_the_contract_declared_is_the_one_played() {
    let (mut seen, mut late, mut raised) = (0, 0, 0);
    for d in rows() {
        let x = declared(&model(), d.seed, d.dealer);
        assert_eq!(x.contract, d.tried[0].contract);
        assert_eq!(
            x.declarer.map(|(s, _)| s) == Some(d.seat),
            d.tried[0].declares
        );
        // How the auction went, read from the deal's own bids.
        let game = replay(d, d.actions.len());
        let calls: Vec<bool> = (game.public().bids().iter())
            .map(|c| c.bid.is_some())
            .collect();
        let first = calls.iter().position(|&b| b).unwrap_or(calls.len());
        assert_eq!(x.passes_first as usize, first);
        assert_eq!(x.bids as usize, calls.iter().filter(|&&b| b).count());
        late += usize::from(first > 0);
        raised += usize::from(x.bids > 1);
        if let Some((s, taroks)) = x.declarer {
            let hand = Game::with_rules(&Deal::from_seed(d.seed), d.dealer, [0; 4], Rules::DEFAULT)
                .private(s)
                .hand();
            assert_eq!(
                taroks as usize,
                hand.iter().filter(|c| c.suit().is_none()).count()
            );
            seen += 1;
        }
    }
    assert!(seen > 0 && late > 0 && raised > 0, "{late} {raised}");
}
