//! Spec 010, criterion 41: a second scorer, written from criteria 11 to 33
//! and 25a, agrees with `Game::score` on every part of every seat and on
//! the radelci after the deal, on 10,000 random deals of flow C.
//! Criterion 40 in part: every contract of the ladder occurs.

mod common;

use common::flow::{seeded_game_c, seeded_game_c_rules};
use common::rule_sets;
use common::second_scorer_c::{engine_parts_c, second_score_c};
use tarok_engine::{Bonus, Contract, Phase, Rules, Seat, Target};

const DEALS: u64 = 10_000;

/// Each seat's radelci at the start, 0 to 3, from the seed.
fn start_radelci(seed: u64) -> [u8; 4] {
    let mut state = seed.wrapping_mul(0xD1B5_4A32_D192_ED03) ^ 0x5DEE_CE66;
    state ^= state >> 29;
    [0, 1, 2, 3].map(|i| ((state >> (8 * i + 3)) % 4) as u8)
}

#[test]
fn second_scorer_agrees_on_flow_c() {
    let mut counts = [0usize; 12];
    let mut with_radelc = 0usize;
    // Cases the comparison must have met, so that it tests the rules of
    // criteria 25a, 22, 26, 29 and 30 and not only the plain scores.
    let mut klop_doubled = 0usize;
    let mut high_under_kontra = 0usize;
    let mut solo_brez_mondfang = 0usize;
    let mut normal_valat = 0usize;
    let mut normal_doubled = 0usize;
    let mut radelc_cancelled = 0usize;
    for seed in 0..DEALS {
        let radelci = start_radelci(seed);
        let game = seeded_game_c(seed, radelci);
        assert_eq!(game.phase(), Phase::Over, "seed {seed}");
        let contract = game.public().contract().expect("a contract");
        counts[contract.index()] += 1;
        if radelci.iter().any(|&r| r > 0) {
            with_radelc += 1;
        }

        let second = second_score_c(&game);
        let declarer = game.public().declarer();
        let declarer_has = declarer.is_some_and(|d| radelci[d.index()] > 0);
        if contract == Contract::Klop && second.parts.iter().any(|p| p[8] == 140) {
            klop_doubled += 1;
        }
        if contract.is_high() && game.public().kontra_level(Target::Game) > 0 {
            high_under_kontra += 1;
        }
        if contract == Contract::SoloBrez && second.parts.iter().any(|p| p[7] != 0) {
            solo_brez_mondfang += 1;
        }
        if contract.is_normal() && second.parts.iter().any(|p| p[6] != 0) {
            normal_valat += 1;
        }
        if contract.is_normal() && declarer_has {
            normal_doubled += 1;
        }
        if contract != Contract::Klop && second.parts.iter().any(|p| p[9] != 0) {
            radelc_cancelled += 1;
        }
        let score = game.score().expect("the deal is over");
        for seat in Seat::ALL {
            assert_eq!(
                engine_parts_c(&game, seat),
                second.parts[seat.index()],
                "seed {seed}, {contract}, radelci {radelci:?}, seat {}: parts (game, \
                 difference, trula, kralji, kralj ultimo, pagat ultimo, valat, mondfang, \
                 klop, radelc), engine left, second scorer right",
                seat.index()
            );
        }
        assert_eq!(
            score.radelci_after(),
            second.radelci_after,
            "seed {seed}, {contract}, radelci {radelci:?}: radelci after the deal"
        );
    }

    eprintln!("deals per contract over {DEALS} deals:");
    for contract in Contract::ALL {
        eprintln!("  {contract}: {}", counts[contract.index()]);
    }
    eprintln!("deals with a radelc at the start: {with_radelc}");
    let met = [
        ("klop +70 doubled by a radelc", klop_doubled),
        ("high contract under kontra", high_under_kontra),
        ("solo brez with a mondfang", solo_brez_mondfang),
        ("normal contract with a valat part", normal_valat),
        ("normal contract, declarer with a radelc", normal_doubled),
        ("declarer's radelc cancelled", radelc_cancelled),
    ];
    for (name, count) in met {
        eprintln!("  {name}: {count}");
        assert!(count > 0, "never met: {name}");
    }
    for contract in Contract::PLAYED {
        assert!(
            counts[contract.index()] > 0,
            "{contract} never occurs in {DEALS} deals"
        );
    }
}

/// Spec 041, criterion 3: the same on 10,000 deals under each value of
/// S41, and the two values do differ.
#[test]
fn second_scorer_agrees_under_both_values_of_s41() {
    let mut silent = 0usize;
    let mut announced = 0usize;
    for seed in 0..DEALS {
        let radelci = start_radelci(seed);
        let mut bonus = [[0; 4]; 2];
        for (i, letter) in ['a', 'b'].into_iter().enumerate() {
            let rules = Rules::DEFAULT.with("S41", letter).unwrap();
            let game = seeded_game_c_rules(seed, radelci, rules);
            let second = second_score_c(&game);
            for seat in Seat::ALL {
                assert_eq!(
                    engine_parts_c(&game, seat),
                    second.parts[seat.index()],
                    "S41 {letter}, seed {seed}, radelci {radelci:?}, seat {}",
                    seat.index()
                );
            }
            bonus[i] = second.parts.map(|parts| parts[5]);
            if letter == 'b' && bonus[i] != [0; 4] {
                assert_eq!(bonus[i].iter().filter(|&&v| v != 0).count(), 1);
                if game.public().announced(Bonus::PagatUltimo).is_some() {
                    announced += 1;
                } else {
                    silent += 1;
                }
            }
        }
        assert_eq!(bonus[0] == [0; 4], bonus[1] == [0; 4], "seed {seed}");
    }
    eprintln!("pagat ultimo written: silent {silent}, announced {announced}");
    assert!(silent > 10 && announced > 100);
}

/// Spec 036, criterion 7: the second scorer takes the rules and agrees
/// with `score.rs` on 6,000 random deals per preset and per rule set of
/// criterion 5.
#[test]
fn second_scorer_agrees_under_every_rule_set() {
    for (label, rules) in rule_sets() {
        let mut contracts = [0usize; 12];
        for seed in 0..6_000u64 {
            let radelci = start_radelci(seed);
            let game = seeded_game_c_rules(seed, radelci, rules);
            assert_eq!(game.phase(), Phase::Over, "{label}, seed {seed}");
            let contract = game.public().contract().expect("a contract");
            contracts[contract.index()] += 1;
            let second = second_score_c(&game);
            let score = game.score().expect("the deal is over");
            for seat in Seat::ALL {
                assert_eq!(
                    engine_parts_c(&game, seat),
                    second.parts[seat.index()],
                    "{label}, seed {seed}, {contract}, radelci {radelci:?}, seat {}: \
                     engine left, second scorer right",
                    seat.index()
                );
            }
            assert_eq!(
                score.radelci_after(),
                second.radelci_after,
                "{label}, seed {seed}, {contract}: radelci after the deal"
            );
        }
        for contract in Contract::PLAYED {
            assert!(
                contracts[contract.index()] > 0,
                "{label}: {contract} never played"
            );
        }
        // Spec 037: pagat.com and Majority have the switch on.
        for contract in [Contract::OdprtiBerac, Contract::BarvniValat] {
            assert_eq!(
                contracts[contract.index()] > 0,
                rules.extra_contracts,
                "{label}: {contract}"
            );
        }
    }
}
