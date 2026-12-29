//! Spec 044, part 2, criterion 15: the belief network in Rust answers as
//! PyTorch does, from the seat's own view (criterion 8), and the draws of
//! the search go by its answer.
//!
//! `data/belief/net.safetensors` is a small untrained network and
//! `answers.bin` its answers in PyTorch, written by
//! `test_c15_the_golden_answers_are_those_of_pytorch` in
//! `src/train/tests/test_spec044.py`. `packed.safetensors` is the same
//! network with 8 bits a weight, as the app would load it, and
//! `packed-answers.bin` its answers there.

mod common;

use std::path::{Path, PathBuf};

use common::view_of;
use tarok_bots::belief_deals::{DEAL_BYTES, Who};
use tarok_bots::{Model, OneDecision};
use tarok_engine::net::NetError;
use tarok_engine::net::belief::BeliefNet;
use tarok_engine::net::weights;
use tarok_engine::{Action, Deal, Game, Phase, Rules, Seat};

const ROWS: usize = 216;

fn at(path: &str) -> Vec<u8> {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn model() -> Model {
    Model::from_bytes(&at("../../models/tarok-c5/model.safetensors"))
        .expect("loads")
        .with_home_suits()
}

/// The decisions of PyTorch's file: deal, decision and the answer.
fn golden(answers: &str) -> Vec<(u32, u8, Vec<f32>)> {
    let data = at(&format!("tests/data/belief/{answers}"));
    assert_eq!(&data[..4], b"S44P");
    data[4..]
        .chunks_exact(8 + 4 * ROWS)
        .map(|r| {
            let rows = r[8..].chunks_exact(4);
            (
                u32::from_le_bytes(r[..4].try_into().unwrap()),
                r[4],
                rows.map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                    .collect(),
            )
        })
        .collect()
}

/// The first `count` deals of the fixture: shows each decision with its deal
/// and its number.
fn replay(count: usize, mut show: impl FnMut(u32, u8, &Game, bool)) {
    let data = at("../train/tests/data/s044-deals/part-0000000.bin");
    for r in data[12..].chunks_exact(DEAL_BYTES).take(count) {
        let deal = Deal::from_seed(u64::from_le_bytes(r[4..12].try_into().unwrap()));
        let dealer = Seat::new(r[12]).unwrap();
        let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
        for (n, &slot) in r[74..74 + usize::from(r[13])].iter().enumerate() {
            let seat = game.to_act().unwrap();
            let agent = r[16 + seat.index()] == Who::Agent as u8;
            show(
                u32::from_le_bytes(r[..4].try_into().unwrap()),
                n as u8,
                &game,
                agent,
            );
            let action = Action::from_slot(usize::from(slot)).unwrap();
            game.apply(action).unwrap();
        }
    }
}

#[test]
fn c15_the_answers_are_those_of_pytorch() {
    the_answers_are("net.safetensors", "answers.bin");
}

#[test]
fn c15_the_answers_of_the_packed_file_are_those_of_pytorch() {
    the_answers_are("packed.safetensors", "packed-answers.bin");
    let (whole, packed) = ("net.safetensors", "packed.safetensors");
    let size = |f: &str| at(&format!("tests/data/belief/{f}")).len();
    assert!(size(packed) < size(whole));
}

fn the_answers_are(net: &str, answers: &str) {
    let model = model()
        .with_belief(&at(&format!("tests/data/belief/{net}")))
        .expect("a belief network");
    let mut golden = golden(answers).into_iter().peekable();
    let (mut seen, mut worst) = (0, 0f32);
    replay(4, |deal, decision, game, agent| {
        let negative = (game.public().contract()).is_some_and(|c| c.is_negative());
        let choice = game.phase() == Phase::Play && game.legal_actions().len() > 1 && !negative;
        let answer = OneDecision::whole(&model, &view_of(game)).unwrap();
        if !choice {
            let own = answer.outputs().split_off(550 - ROWS);
            assert_eq!(answer.card_rows(), own, "no guess is asked here");
        }
        if !(choice && agent) {
            return;
        }
        let (d, n, want) = golden.next().expect("as many decisions");
        assert_eq!((d, n), (deal, decision));
        for (a, b) in answer.card_rows().iter().zip(&want) {
            worst = worst.max((a - b).abs());
        }
        seen += 1;
    });
    assert!(golden.next().is_none() && seen > 50, "{seen} decisions");
    assert!(worst < 1e-4, "off by {worst}");
}

#[test]
fn c15_the_playing_network_is_not_changed_by_it() {
    let plain = model();
    let with = model()
        .with_belief(&at("tests/data/belief/net.safetensors"))
        .unwrap();
    replay(2, |_, _, game, _| {
        let view = view_of(game);
        let a = OneDecision::whole(&plain, &view).unwrap();
        let b = OneDecision::whole(&with, &view).unwrap();
        assert_eq!(a.outputs(), b.outputs());
        assert_eq!(a.most_likely(), b.most_likely());
    });
}

/// The bot's cached decision has the guess of the belief network, bit for bit
/// that of a new seat (the attribution alone may leave it out).
#[test]
fn c15_a_cached_decision_has_the_same_guess() {
    let with = model()
        .with_belief(&at("tests/data/belief/net.safetensors"))
        .unwrap();
    let mut seats = Seat::ALL.map(|_| with.new_seat());
    let (mut last, mut seen) = (None, 0);
    replay(3, |deal, _, game, _| {
        if last.replace(deal) != Some(deal) {
            seats = Seat::ALL.map(|_| with.new_seat());
        }
        let (view, seat) = (view_of(game), game.to_act().unwrap());
        let cached = OneDecision::cached(&with, &mut seats[seat.index()], &view).unwrap();
        let whole = OneDecision::whole(&with, &view).unwrap();
        let bits = |d: &OneDecision| {
            d.card_rows()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>()
        };
        assert_eq!(bits(&cached), bits(&whole));
        seen += 1;
    });
    assert!(seen > 100, "{seen} decisions");
}

#[test]
fn c15_a_wrong_file_is_refused() {
    let playing = at("../../models/tarok-c5/model.safetensors");
    assert!(matches!(
        BeliefNet::from_bytes(&playing),
        Err(NetError::Format(_))
    ));
    let mut cut = at("tests/data/belief/net.safetensors");
    cut.truncate(cut.len() - 4);
    assert!(BeliefNet::from_bytes(&cut).is_err());

    // A packed file without the scales of a matrix, and scales with no use.
    let bytes = |f: &weights::File| {
        let tensors: Vec<_> = f.tensors.clone().into_iter().collect();
        weights::write(&tensors, &f.metadata)
    };
    let packed = weights::parse(&at("tests/data/belief/packed.safetensors")).unwrap();
    let mut without = packed.clone();
    without.tensors.remove("names.scale").expect("there");
    let refused = BeliefNet::from_bytes(&bytes(&without));
    assert!(matches!(refused, Err(NetError::Missing(n)) if n == "names.scale"));
    let mut extra = weights::parse(&at("tests/data/belief/net.safetensors")).unwrap();
    let scale = packed.tensors["names.scale"].clone();
    extra.tensors.insert("names.scale".into(), scale);
    let refused = BeliefNet::from_bytes(&bytes(&extra));
    assert!(matches!(refused, Err(NetError::Extra(n)) if n == "names.scale"));
}
