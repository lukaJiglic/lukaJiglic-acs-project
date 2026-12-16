//! Spec 036, criterion 6: the state writes G1 and four G2 slots from the
//! game's rules (reading 13). For each toggle and value, two otherwise
//! equal games differ in exactly that toggle's slots.

mod common;

use common::encoding::block;
use tarok_engine::encode::observe;
use tarok_engine::{Deal, Game, Rules, Seat};

/// The G1 toggles in block order with their widths (`docs/encoding.md`
/// section 4), written out.
const G1: [(&str, usize); 9] = [
    ("S15", 2),
    ("S22", 2),
    ("S25", 2),
    ("S26", 2),
    ("S28", 2),
    ("S29", 2),
    ("S31", 2),
    ("S32", 3),
    ("S33", 2),
];

/// The G2 slots of reading 13, set when the value b (on, for the switch)
/// is in force.
const G2: [(&str, usize); 4] = [("S14", 1365), ("S18", 1366), ("S40", 1367), ("S6", 1368)];

/// The state of the first seat to act, under `rules`, for a few deals.
fn states(rules: Rules) -> Vec<Vec<f32>> {
    (0..8u64)
        .map(|seed| {
            let game = Game::with_rules(
                &Deal::from_seed(seed),
                Seat::ALL[(seed % 4) as usize],
                [0; 4],
                rules,
            );
            let seat = game.to_act().unwrap();
            observe(&game, seat).state
        })
        .collect()
}

/// The slot of a toggle's letter: G1 one-hot or G2 flag.
fn slot_of(id: &str, letter: char) -> Option<usize> {
    let mut offset = block("G1").start;
    for (name, width) in G1 {
        if name == id {
            let index = (letter as u8 - b'a') as usize;
            assert!(index < width);
            return Some(offset + index);
        }
        offset += width;
    }
    None
}

#[test]
fn g1_holds_the_one_hot_of_the_rules() {
    assert_eq!(block("G1"), 1346..1365);
    for state in states(Rules::DEFAULT) {
        for id in G1.map(|(id, _)| id) {
            let letter = Rules::DEFAULT.letter(id).unwrap();
            for other in Rules::letters(id).unwrap().chars() {
                let slot = slot_of(id, other).unwrap();
                assert_eq!(
                    state[slot],
                    if other == letter { 1.0 } else { 0.0 },
                    "{id}={other}"
                );
            }
        }
        for (_, slot) in G2 {
            assert_eq!(state[slot], 0.0);
        }
    }
}

#[test]
fn each_toggle_changes_exactly_its_slots() {
    let base = states(Rules::DEFAULT);
    for id in Rules::TOGGLES {
        let default = Rules::DEFAULT.letter(id).unwrap();
        for letter in Rules::letters(id)
            .unwrap()
            .chars()
            .filter(|&l| l != default)
        {
            let rules = Rules::DEFAULT.with(id, letter).unwrap();
            let expected: Vec<(usize, f32)> = match slot_of(id, letter) {
                Some(slot) => vec![(slot_of(id, default).unwrap(), 0.0), (slot, 1.0)],
                // S41 has no input of its own (spec 041, criterion 8).
                None if id == "S41" => Vec::new(),
                None => {
                    let (_, slot) = G2.iter().find(|(name, _)| *name == id).unwrap();
                    vec![(*slot, 1.0)]
                }
            };
            for (before, after) in base.iter().zip(states(rules)) {
                let changed: Vec<(usize, f32)> = (0..after.len())
                    .filter(|&i| after[i] != before[i])
                    .map(|i| (i, after[i]))
                    .collect();
                let mut want = expected.clone();
                want.sort_by_key(|&(i, _)| i);
                assert_eq!(changed, want, "{id}={letter}");
            }
        }
    }
}

#[test]
fn the_rest_of_g2_stays_zero() {
    let all_b = Rules::parse("S6=a,S14=b,S18=b,S40=b").unwrap();
    for state in states(all_b) {
        let g2 = block("G2");
        assert_eq!(g2, 1365..1378);
        for slot in g2 {
            let set = (1365..=1368).contains(&slot);
            assert_eq!(state[slot], if set { 1.0 } else { 0.0 }, "slot {slot}");
        }
    }
}

/// Spec 036 part 2, criterion 16: `rule_slots` names the features of each
/// value, and `rule_features` gives exactly the rule features a state holds.
#[test]
fn rule_slots_name_the_features_the_state_writes() {
    let slots = tarok_engine::encode::rule_slots();
    assert_eq!(slots.len(), 19 + 4);
    for (id, letter, feature) in &slots {
        match slot_of(id, *letter) {
            Some(expected) => assert_eq!(*feature, expected, "{id}={letter}"),
            None => {
                let (_, expected) = G2.iter().find(|(name, _)| name == id).unwrap();
                assert_eq!(*feature, *expected, "{id}={letter}");
            }
        }
    }
    let g1 = block("G1");
    let rule_range = g1.start..1369;
    let mut sets: Vec<Rules> = Rules::PRESETS
        .iter()
        .map(|name| Rules::preset(name).unwrap())
        .collect();
    sets.push(Rules::parse("S6=a,S14=b,S18=b,S32=c,S40=b").unwrap());
    for rules in sets {
        let features = tarok_engine::encode::rule_features(rules);
        for state in states(rules) {
            let on: Vec<usize> = rule_range.clone().filter(|&i| state[i] != 0.0).collect();
            assert_eq!(on, features, "{rules}");
        }
    }
}
