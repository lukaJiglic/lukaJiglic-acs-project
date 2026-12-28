//! Spec 044, criterion 7: the deals the belief network learns from.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use rayon::prelude::*;
use tarok_bots::Model;
use tarok_bots::arena::deal_of;
use tarok_bots::belief_deals::{
    BeliefDeal, DEAL_BYTES, OTHERS, OUT, Players, Set, Who, place_for, play_deal, seats_of,
    write_part,
};
use tarok_engine::{Action, Card, Game, Phase, Rules, Seat};

const BASE: u64 = 4_430_009;

fn players() -> &'static Players {
    static PLAYERS: OnceLock<Players> = OnceLock::new();
    PLAYERS.get_or_init(|| {
        let load = |name: &str| {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../models")
                .join(name)
                .join("model.safetensors");
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
        };
        Players {
            agent: load("tarok-c5"),
            older: ["tarok-c1", "tarok-c2", "tarok-c3", "tarok-c4"].map(load),
        }
    })
}

fn deals(set: Set, n: u64) -> Vec<BeliefDeal> {
    (0..n)
        .into_par_iter()
        .map(|i| play_deal(players(), set, BASE, i))
        .collect()
}

/// The same deals on one thread and on many, and the same as the arena's.
#[test]
fn c07_the_deals_do_not_depend_on_the_threads() {
    let many = deals(Set::Mixed, 12);
    for (i, d) in many.iter().enumerate() {
        let i = i as u64;
        assert_eq!(&play_deal(players(), Set::Mixed, BASE, i), d);
        assert_eq!((d.seed, d.dealer), (deal_of(BASE, i).0, deal_of(BASE, i).2));
        assert_eq!(d.who, seats_of(Set::Mixed, BASE, i));
    }
}

/// Every unseen card lies at every card decision where the file says.
#[test]
fn c07_the_places_are_true_at_every_card_decision() {
    let mut cards = 0;
    for d in deals(Set::Mixed, 8).iter().chain(&deals(Set::Stranger, 4)) {
        let deal = tarok_engine::Deal::from_seed(d.seed);
        let mut game = Game::with_rules(&deal, d.dealer, [0; 4], Rules::DEFAULT);
        for &action in &d.actions {
            let seat = game.to_act().expect("a seat to act");
            if game.phase() == Phase::Play {
                let view = common::view_of(&game);
                let known =
                    tarok_engine::encode::inference::knowledge_views(view.public(), view.own());
                for card in known.unseen {
                    let holder = Seat::ALL
                        .into_iter()
                        .find(|&s| game.private(s).hand().contains(card));
                    let is = holder.map_or(0, |h| (h.index() + 4 - seat.index()) % 4);
                    assert_eq!(place_for(&d.places, seat, card), is, "{card}");
                    cards += 1;
                }
            }
            game.apply(action).expect("a legal action");
        }
        assert_eq!(game.phase(), Phase::Over);
        assert_eq!(
            d.negative,
            game.public().contract().is_none_or(|c| c.is_negative())
        );
    }
    assert!(cards > 5_000, "{cards}");
}

/// Half of the deals has four agents; the others come up about equally often.
#[test]
fn c07_the_seats_are_mixed_as_the_spec_says() {
    let n = 60_000u64;
    let mut by_kind = [0u32; 8];
    let mut by_number = [0u32; 5];
    let mut by_seat = [0u32; 4];
    for i in 0..n {
        let who = seats_of(Set::Mixed, BASE, i);
        let others = who.iter().filter(|&&w| w != Who::Agent).count();
        assert_eq!(others == 0, i % 2 == 0);
        by_number[others] += 1;
        for (s, w) in who.into_iter().enumerate() {
            by_kind[w as usize] += 1;
            by_seat[s] += u32::from(w != Who::Agent);
        }
        let strange = seats_of(Set::Stranger, BASE, i);
        assert!(strange.contains(&Who::RandomTricks));
        assert!(strange.contains(&Who::Agent));
        assert!(!strange.iter().any(|w| OTHERS.contains(w)));
    }
    assert_eq!(by_kind[Who::RandomTricks as usize], 0);
    for number in &by_number[1..4] {
        assert!((9_600..10_400).contains(number), "{by_number:?}");
    }
    for other in OTHERS {
        assert!(
            (9_600..10_400).contains(&by_kind[other as usize]),
            "{by_kind:?}"
        );
    }
    for seat in by_seat {
        assert!((14_500..15_500).contains(&seat), "{by_seat:?}");
    }
}

/// The file form that `belief_data.py` reads.
#[test]
fn the_file_holds_the_deals() {
    let made: Vec<(u32, BeliefDeal)> = (0u32..).zip(deals(Set::Mixed, 3)).collect();
    let mut bytes = Vec::new();
    write_part(&made, &mut bytes);
    assert_eq!(bytes.len(), 12 + 3 * DEAL_BYTES);
    assert_eq!(DEAL_BYTES, 266);
    for (k, (_, d)) in made.iter().enumerate() {
        let r = &bytes[12 + k * DEAL_BYTES..][..DEAL_BYTES];
        assert_eq!(r[4..12], d.seed.to_le_bytes());
        assert_eq!(usize::from(r[13]), d.actions.len());
        assert_eq!(r[16..20], d.who.map(|w| w as u8));
        assert_eq!(r[20..74], d.places);
        assert_eq!(d.places.iter().filter(|&&p| p == OUT).count(), 6);
        let first = Action::from_slot(usize::from(r[74]));
        assert_eq!(first, Some(d.actions[0]));
    }
    assert_eq!(Card::all().count(), 54);
}
