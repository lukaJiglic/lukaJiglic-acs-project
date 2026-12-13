//! Spec 036, criterion 8: the potential of spec 038 under the rules
//! (reading 18). It uses the unrounded lead, so S25 b changes nothing.
//! S26 b halves the partner's share. S31 b changes nothing: solo brez
//! counts its lead under both values.

mod common;

use common::flow::seeded_game_c;
use tarok_engine::encode::potential::{declarer_lead_sixths, potential};
use tarok_engine::rules::{PartnerShare, Rounding, SoloBrez};
use tarok_engine::{Contract, Deal, Game, Rules, Seat};

/// The same deal and actions under `rules`.
fn under(game: &Game, seed: u64, rules: Rules) -> Game {
    let dealer = Seat::ALL[(seed % 4) as usize];
    let mut again = Game::with_rules(&Deal::from_seed(seed), dealer, [0; 4], rules);
    for action in game.full().actions() {
        again
            .apply(action)
            .expect("a scoring toggle changes no legal action");
    }
    again
}

fn potentials(game: &Game) -> [f32; 4] {
    Seat::ALL.map(|seat| potential(game, seat))
}

/// Own entry minus the mean of the other three, from written-out entries.
fn from_entries(entries: [f64; 4]) -> [f32; 4] {
    let total: f64 = entries.iter().sum();
    entries.map(|own| (own - (total - own) / 3.0) as f32)
}

#[test]
fn s26_b_halves_the_partners_share() {
    let rules = Rules {
        partner_share: PartnerShare::Half,
        ..Rules::DEFAULT
    };
    let mut checked = 0;
    for seed in 0..2_000u64 {
        let game = seeded_game_c(seed, [0; 4]);
        let (Some(declarer), Some(partner)) = (game.public().declarer(), game.full().partner())
        else {
            continue;
        };
        let lead = declarer_lead_sixths(&game);
        if partner == declarer || lead == 0 {
            continue;
        }
        let l = f64::from(lead) / 6.0;
        let entries = |share: f64| {
            Seat::ALL.map(|s| {
                if s == declarer {
                    l
                } else if s == partner {
                    l * share
                } else {
                    0.0
                }
            })
        };
        assert_eq!(potentials(&game), from_entries(entries(1.0)), "seed {seed}");
        let halved = under(&game, seed, rules);
        assert_eq!(
            potentials(&halved),
            from_entries(entries(0.5)),
            "seed {seed}"
        );
        let sum: f32 = potentials(&halved).iter().sum();
        assert!(sum.abs() < 1e-4, "seed {seed}: {sum}");
        checked += 1;
    }
    assert!(checked > 100, "{checked}");
}

#[test]
fn s25_b_and_s31_b_change_nothing() {
    let rules = Rules {
        rounding: Rounding::Exact,
        solo_brez: SoloBrez::PlusDifference,
        ..Rules::DEFAULT
    };
    let mut solo_brez = 0;
    for seed in 0..2_000u64 {
        let game = seeded_game_c(seed, [0; 4]);
        let other = under(&game, seed, rules);
        assert_eq!(potentials(&other), potentials(&game), "seed {seed}");
        if game.public().contract() == Some(Contract::SoloBrez) && declarer_lead_sixths(&game) != 0
        {
            solo_brez += 1;
        }
    }
    assert!(solo_brez > 3, "{solo_brez} solo brez deals with a lead");
}
