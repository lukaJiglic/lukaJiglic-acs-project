//! Spec 037 part 1, criterion 2: every observation of a game with the
//! switch on (S6 a) sets G2 slot 1368. Two equal games, one under the
//! Default and one with only the switch on, differ only in that slot and in
//! what the switch makes legal (slots 10 and 89).

use tarok_engine::encode::observe;
use tarok_engine::{Deal, Game, Rules, Seat};

const SWITCH_SLOT: usize = 1368;

/// SplitMix64, for the choice of actions.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[test]
fn c2_two_equal_games_differ_only_in_the_switch_slot_and_its_actions() {
    let switch = Rules::parse("S6=a").unwrap();
    let mut steps = 0;
    let mut extra_legal = 0;
    for seed in 0..600u64 {
        let deal = Deal::from_seed(seed);
        let dealer = Seat::ALL[(seed % 4) as usize];
        let mut plain = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
        let mut on = Game::with_rules(&deal, dealer, [0; 4], switch);
        let mut stream = seed;
        while let Some(seat) = plain.to_act() {
            assert_eq!(on.to_act(), Some(seat));
            for observer in Seat::ALL {
                let a = observe(&plain, observer);
                let b = observe(&on, observer);
                assert_eq!(a.tokens, b.tokens);
                assert_eq!(a.state[SWITCH_SLOT], 0.0);
                assert_eq!(b.state[SWITCH_SLOT], 1.0);
                for (i, (x, y)) in a.critic.iter().zip(&b.critic).enumerate() {
                    if i != SWITCH_SLOT {
                        assert_eq!(x, y, "feature {i}, seed {seed}");
                    }
                }
                for (slot, (x, y)) in a.mask.iter().zip(&b.mask).enumerate() {
                    if x != y {
                        // Only an action the switch adds: never one it removes.
                        assert!(slot == 10 || slot == 89, "slot {slot}, seed {seed}");
                        assert!(*y && !*x);
                        extra_legal += 1;
                    }
                }
            }
            // An action legal in both: the Default's set is the smaller one.
            let legal = plain.legal_actions();
            let action = legal
                .nth((next(&mut stream) % legal.len() as u64) as u32)
                .unwrap();
            plain.apply(action).unwrap();
            on.apply(action).unwrap();
            steps += 1;
        }
        assert!(on.to_act().is_none());
    }
    assert!(steps > 10_000, "{steps}");
    assert!(extra_legal > 0, "the switch never made an action legal");
}

// --------------------------------------------------------------------------
// Criterion 11: a whole deal of each contract round-trips through
// `Record::of_game` and `replay`; a golden record of each is kept beside the
// Default's (`tests/golden/record_seed_42.json`).
// --------------------------------------------------------------------------

use std::path::Path;
use tarok_engine::record::Record;
use tarok_engine::{Action, Contract, Phase};

/// Seat 3 deals. The first seat to speak bids `first` where legal (and the
/// declarer names it); the raise is taken where legal; every other
/// decision is the lowest legal action.
fn scripted(seed: u64, first: Contract) -> Game {
    let rules = Rules::parse("S6=a").unwrap();
    let mut game = Game::with_rules(&Deal::from_seed(seed), Seat::ALL[3], [0; 4], rules);
    let mut bid = false;
    while game.to_act().is_some() {
        let legal = game.legal_actions();
        let action = if !bid && game.phase() == Phase::Bidding && legal.contains(Action::Bid(first))
        {
            bid = true;
            Action::Bid(first)
        } else if legal.contains(Action::BarvniValat) {
            Action::BarvniValat
        } else {
            legal.iter().next().unwrap()
        };
        game.apply(action).unwrap();
    }
    game
}

fn golden(name: &str, record: &Record) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    let text = record.to_json_pretty();
    if std::env::var_os("TAROK_WRITE_GOLDEN").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    let kept = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .replace("\r\n", "\n");
    assert_eq!(text, kept, "the record changed: see {}", path.display());
}

#[test]
fn c11_a_deal_of_each_contract_round_trips_and_equals_its_golden_record() {
    for (first, contract, file) in [
        (
            Contract::OdprtiBerac,
            Contract::OdprtiBerac,
            "record_odprti_berac_seed_42.json",
        ),
        (
            Contract::SoloTri,
            Contract::BarvniValat,
            "record_barvni_valat_seed_42.json",
        ),
    ] {
        let game = scripted(42, first);
        assert_eq!(game.public().contract(), Some(contract));
        let record = Record::of_game(42, &game).unwrap();
        assert_eq!(record.toggles["S6"], "a");
        let parsed = Record::from_json(&record.to_json()).unwrap();
        assert_eq!(parsed, record);
        let replayed = parsed.replay().unwrap();
        assert_eq!(replayed.score(), game.score());
        assert_eq!(replayed.public().contract(), Some(contract));
        golden(file, &record);
    }
}

#[test]
fn c11_records_of_both_contracts_round_trip_over_many_deals() {
    let (mut odprti, mut barvni) = (0, 0);
    for seed in 0..400u64 {
        for first in [Contract::OdprtiBerac, Contract::SoloTri] {
            let game = scripted(seed, first);
            let record = Record::of_game(seed, &game).unwrap();
            let again = Record::from_json(&record.to_json_pretty()).unwrap();
            assert_eq!(again.replay().unwrap().score(), game.score(), "seed {seed}");
            match game.public().contract() {
                Some(Contract::OdprtiBerac) => odprti += 1,
                Some(Contract::BarvniValat) => barvni += 1,
                _ => {}
            }
        }
    }
    assert!(odprti > 100 && barvni > 100, "{odprti} {barvni}");
}
