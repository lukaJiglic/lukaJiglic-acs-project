//! Spec 042: the labels of the search. Criterion 1 (the rows hold only
//! what the seat sees, and are the same for any number of threads) and
//! the file form that `search_learn.py` reads.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::view_of;
use tarok_bots::arena::deal_of;
use tarok_bots::labels::{
    DEAL_BYTES, LabelledDeal, MAX_LEGAL, NO_SLOT, OWN_SHARE, ROW_BYTES, deal_stream, label,
    label_deal, role, write_part,
};
use tarok_bots::play_choice::points_card;
use tarok_bots::redraw::Redrawer;
use tarok_bots::set_contract::SetContract;
use tarok_bots::side_table::{Mode, set_deal};
use tarok_bots::{Model, OneDecision};
use tarok_engine::{Action, Contract, Game, Phase, Rules, Seat};

/// `tarok-c4` with home suits, as the labels are made.
fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c4/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
    }))
}

const BASE: u64 = 9_042;

fn labelled_as(i: u64, mode: Mode) -> LabelledDeal {
    let (seed, dealer, contract) = set_deal(BASE, i, mode);
    let stream = deal_stream(BASE, i);
    label_deal(&model(), seed, contract, dealer, Rules::DEFAULT, stream)
}

fn labelled(i: u64) -> LabelledDeal {
    let d = labelled_as(i, Mode::Natural);
    assert_eq!((d.seed, d.dealer), (deal_of(BASE, i).0, deal_of(BASE, i).2));
    d
}

/// The deal of `d` again, up to its decision `n`.
fn replay(d: &LabelledDeal, n: usize) -> Game {
    let mut game = Game::with_rules(&d.contract.deal(d.seed), d.dealer, [0; 4], Rules::DEFAULT);
    for &a in &d.actions[..n] {
        game.apply(a).unwrap();
    }
    game
}

fn label_at(game: &Game) -> Option<tarok_bots::labels::Label> {
    let view = view_of(game);
    label(&OneDecision::whole(&model(), &view).unwrap(), &view)
}

/// Criterion 1: a row is what the seat's view gives, and other hidden
/// cards behind the same view give the same row.
#[test]
fn c01_a_row_reads_the_view_only() {
    let mut compared = 0;
    for i in 0..4 {
        let d = labelled(i);
        assert_eq!(
            replay(&d, d.actions.len()).score().unwrap().entries(),
            d.entries
        );
        for r in &d.rows {
            let game = replay(&d, r.decision);
            assert_eq!(game.to_act(), Some(r.seat));
            assert_eq!(game.phase(), Phase::Play);
            assert_eq!(
                label_at(&game).as_ref(),
                Some(&r.label),
                "deal {i}, decision {}",
                r.decision
            );
            assert_eq!(d.actions[r.decision], r.played);
            assert_eq!(role(&game, r.seat), r.role);
            let mut redrawer = Redrawer::from_view(game.public(), game.private(r.seat));
            let Ok(other) = redrawer.draw(r.decision as u64) else {
                continue;
            };
            if other.game.full().hands() == game.full().hands() {
                continue;
            }
            assert_eq!(label_at(&other.game).as_ref(), Some(&r.label));
            compared += 1;
        }
    }
    assert!(compared > 60, "{compared}");
}

/// The rows: card play with two or more legal cards, the legal cards all
/// there, the probabilities of the network, the points rule's card, and
/// about one card in four the network's own draw.
#[test]
fn c01_the_rows_cover_the_card_decisions() {
    let (mut rows, mut own, mut points) = (0, 0, 0);
    for i in 4..10 {
        let d = labelled(i);
        let mut game = replay(&d, 0);
        let mut at = d.rows.iter().peekable();
        for (n, &a) in d.actions.iter().enumerate() {
            let legal = game.legal_actions();
            let row = at.next_if(|r| r.decision == n);
            if game.phase() == Phase::Play && legal.len() >= 2 {
                let r = row.unwrap_or_else(|| panic!("deal {i}: no row at decision {n}"));
                let mut slots: Vec<Action> = r.label.actions.clone();
                slots.sort_by_key(|a| a.slot());
                assert_eq!(slots, legal.iter().collect::<Vec<_>>());
                let sum: f64 = r.label.probs.iter().sum();
                assert!((sum - 1.0).abs() < 1e-6, "{sum}");
                assert_eq!(r.label.means.len(), r.label.actions.len());
                assert_eq!(
                    r.label.points,
                    points_card(&view_of(&game)).map(Action::Play)
                );
                if r.own {
                    own += 1;
                } else {
                    assert_eq!(a, r.label.chosen, "the search's card is played");
                }
                points += usize::from(r.label.points.is_some());
                rows += 1;
            } else {
                assert!(row.is_none());
            }
            game.apply(a).unwrap();
        }
        assert_eq!(d.drawless, 0);
    }
    let share = own as f64 / rows as f64;
    assert!((share - OWN_SHARE).abs() < 0.1, "{own} of {rows}");
    assert!(points > 0);
}

/// D338: klop gives rows for every seat, berač for its declarer only, and
/// the file says which contract was set.
#[test]
fn d338_a_set_contract_is_labelled() {
    for code in 0..6 {
        assert_eq!(SetContract::from_code(code).unwrap().code(), code);
    }
    assert_eq!(SetContract::from_code(6), None);
    for i in 0..4 {
        let d = labelled_as(i, Mode::Klop);
        let end = replay(&d, d.actions.len());
        assert_eq!(end.public().contract(), Some(Contract::Klop));
        assert_eq!(end.score().unwrap().entries(), d.entries);
        for seat in Seat::ALL {
            assert!(d.rows.iter().any(|r| r.seat == seat), "klop {i}, {seat:?}");
        }
        assert!(d.rows.iter().all(|r| r.role == 4));
        let d = labelled_as(i, Mode::Berac);
        let SetContract::Berac(declarer) = d.contract else {
            panic!("{:?}", d.contract)
        };
        assert_eq!(declarer, d.dealer.plus((i % 4) as usize));
        let end = replay(&d, d.actions.len());
        assert_eq!(end.public().contract(), Some(Contract::Berac));
        assert_eq!(end.public().declarer(), Some(declarer));
        assert_eq!(end.score().unwrap().entries(), d.entries);
        assert!(!d.rows.is_empty());
        for r in &d.rows {
            assert_eq!((r.seat, r.role), (declarer, 0));
            let game = replay(&d, r.decision);
            assert_eq!(label_at(&game).as_ref(), Some(&r.label));
        }
        let mut out = Vec::new();
        write_part(&[(0, d.clone())], &mut out);
        assert_eq!(out[16 + 15], 2 + declarer.index() as u8);
    }
}

/// Criterion 1: the same rows for any number of threads.
#[test]
fn c01_the_same_rows_for_any_number_of_threads() {
    use rayon::prelude::*;
    let run = |threads: usize| -> Vec<u8> {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        let deals: Vec<(u32, LabelledDeal)> = pool.install(|| {
            (20..26u64)
                .into_par_iter()
                .map(|i| (i as u32, labelled(i)))
                .collect()
        });
        let mut out = Vec::new();
        write_part(&deals, &mut out);
        out
    };
    assert_eq!(run(1), run(3));
}

/// The file form, field by field.
#[test]
fn the_part_file_holds_the_deals_and_rows() {
    let d = labelled(30);
    let mut out = Vec::new();
    write_part(&[(30, d.clone())], &mut out);
    let n = d.rows.len();
    assert_eq!(out.len(), 16 + DEAL_BYTES + n * ROW_BYTES);
    let u32_at = |i: usize| u32::from_le_bytes(out[i..i + 4].try_into().unwrap());
    let f32_at = |i: usize| f32::from_le_bytes(out[i..i + 4].try_into().unwrap());
    assert_eq!(&out[..4], b"S042");
    assert_eq!((u32_at(4), u32_at(8), u32_at(12)), (1, 1, n as u32));
    let deal = &out[16..16 + DEAL_BYTES];
    assert_eq!(u32_at(16), 30);
    assert_eq!(u64::from_le_bytes(deal[4..12].try_into().unwrap()), d.seed);
    assert_eq!(deal[12] as usize, d.dealer.index());
    assert_eq!(deal[13] as usize, d.actions.len());
    assert_eq!(deal[14] as usize, n);
    for (k, a) in d.actions.iter().enumerate() {
        assert_eq!(deal[32 + k] as usize, a.slot());
    }
    assert_eq!(deal[32 + d.actions.len()], NO_SLOT);
    for (j, r) in d.rows.iter().enumerate() {
        let at = 16 + DEAL_BYTES + j * ROW_BYTES;
        let row = &out[at..at + ROW_BYTES];
        assert_eq!(u32_at(at), 30);
        assert_eq!(row[4] as usize, r.decision);
        assert_eq!(row[5] as usize, r.seat.index());
        assert_eq!(row[6] as usize, r.label.actions.len());
        assert_eq!(row[7], r.label.points.map_or(NO_SLOT, |a| a.slot() as u8));
        assert_eq!(row[8] as usize, r.played.slot());
        assert_eq!(row[9], u8::from(r.own));
        assert_eq!(row[11], r.role);
        for (k, a) in r.label.actions.iter().enumerate() {
            assert_eq!(row[12 + k] as usize, a.slot());
            assert_eq!(f32_at(at + 12 + MAX_LEGAL + 4 * k), r.label.means[k] as f32);
            assert_eq!(
                f32_at(at + 12 + 5 * MAX_LEGAL + 4 * k),
                r.label.probs[k] as f32
            );
        }
    }
    let _ = Seat::ALL;
}
