//! Spec 044, criterion 7: the deals the belief network learns from.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use rayon::prelude::*;
use tarok_bots::arena::deal_of;
use tarok_bots::belief_deals::{
    BeliefDeal, DEAL_BYTES, OTHERS, OUT, Players, Set, WIDE, Who, place_for, play_deal, seats_of,
    write_part,
};
use tarok_bots::play_choice::agent_choice;
use tarok_bots::{Model, OneDecision};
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
            latest: load("tarok-c6"),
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
    let mixed = deals(Set::Mixed, 8);
    let others = [deals(Set::Stranger, 4), deals(Set::Wide, 6)].concat();
    for d in mixed.iter().chain(&others) {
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

/// The wide set: a third of the deals has four agents of the app, the kinds
/// come up as often as they stand in the list, and never the stranger.
#[test]
fn c20_the_wide_seats_are_as_the_spec_says() {
    let n = 60_000u64;
    let mut by_kind = [0u32; 16];
    for i in 0..n {
        let who = seats_of(Set::Wide, BASE, i);
        assert_eq!(who == [Who::Latest; 4], i % 3 == 0);
        assert!(who.contains(&Who::Latest));
        for w in who {
            by_kind[w as usize] += 1;
        }
    }
    assert_eq!(by_kind[Who::RandomTricks as usize], 0);
    // 40,000 deals with two others on average, 16 places in the list.
    for kind in WIDE {
        let places = WIDE.iter().filter(|&&w| w == kind).count() as u32;
        let share = by_kind[kind as usize] / places;
        assert!((4_700..5_300).contains(&share), "{kind:?}: {by_kind:?}");
    }
}

/// In a deal with an even number the agents of the wide set play the card of
/// the app; in the others some cards are the network's own draw.
#[test]
fn c20_the_wide_agents_play_as_the_app_does() {
    let (mut same, mut other) = ([0u32; 2], [0u32; 2]);
    for (i, d) in deals(Set::Wide, 8).iter().enumerate() {
        let deal = tarok_engine::Deal::from_seed(d.seed);
        let mut game = Game::with_rules(&deal, d.dealer, [0; 4], Rules::DEFAULT);
        let model = &players().latest;
        let mut seats: Vec<_> = Seat::ALL.iter().map(|_| model.new_seat()).collect();
        for &action in &d.actions {
            let seat = game.to_act().expect("a seat to act");
            if d.who[seat.index()] == Who::Latest {
                let view = common::view_of(&game);
                let x = OneDecision::cached(model, &mut seats[seat.index()], &view).unwrap();
                if agent_choice(&x, &view) == action {
                    same[i % 2] += 1;
                } else {
                    other[i % 2] += 1;
                }
            }
            game.apply(action).expect("a legal action");
        }
    }
    assert_eq!(other[0], 0, "{same:?}");
    assert!(same[0] > 100 && other[1] > 0, "{same:?} {other:?}");
}

/// The mixed deals are bit for bit those the first networks learned from: the
/// file of the Python tests was written before there was a wide set.
#[test]
fn c20_the_old_sets_stay_as_they_were() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../train/tests/data/s044-deals/part-0000000.bin");
    let old = std::fs::read(path).expect("the deals of the Python tests");
    let made: Vec<(u32, BeliefDeal)> = (0u32..).zip(deals(Set::Mixed, 12)).collect();
    let mut bytes = Vec::new();
    write_part(&made, &mut bytes);
    assert_eq!(bytes[12..], old[12..][..12 * DEAL_BYTES]);

    // The strangers' deals: the FNV-1a sum of the first eight of seed 4430003,
    // from the file the networks were judged on.
    let made: Vec<(u32, BeliefDeal)> = (0u32..8)
        .map(|i| (i, play_deal(players(), Set::Stranger, 4_430_003, i.into())))
        .collect();
    let mut bytes = Vec::new();
    write_part(&made, &mut bytes);
    let sum = bytes[12..].iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    assert_eq!(sum, 0x3641_2d6e_541f_cfb1);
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
