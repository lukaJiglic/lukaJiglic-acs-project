//! Spec 036, criterion 9: records of version 2 hold the preset name and
//! every T0 toggle with its letter, the switch included. A record of
//! version 1 reads as the Default. Any rules are recorded and replayed.

mod common;

use std::path::Path;

use common::flow::seeded_game_c_rules;
use common::rule_sets;
use tarok_engine::record::{RECORD_VERSION, Record, RecordError};
use tarok_engine::rules::MondfangValue;
use tarok_engine::{Rules, Seat};

fn header(record: &Record) -> String {
    match record.replay() {
        Err(RecordError::Header(why)) => why,
        other => panic!("not a header error: {other:?}"),
    }
}

#[test]
fn the_version_is_2() {
    assert_eq!(RECORD_VERSION, 2);
}

#[test]
fn a_record_round_trips_under_each_preset_and_rule_set() {
    for (label, rules) in rule_sets() {
        for seed in 0..20u64 {
            let game = seeded_game_c_rules(seed, [0, 1, 0, 2], rules);
            let record = Record::of_game(seed, &game).unwrap_or_else(|e| panic!("{label}: {e}"));
            assert_eq!(record.record_version, 2);
            assert_eq!(record.preset, rules.preset_name(), "{label}");
            assert_eq!(record.toggles.len(), Rules::TOGGLES.len());
            for id in Rules::TOGGLES {
                let letter = rules.letter(id).unwrap().to_string();
                assert_eq!(record.toggles[id], letter, "{label}: {id}");
            }
            let text = record.to_json();
            let parsed = Record::from_json(&text).unwrap();
            assert_eq!(parsed, record);
            let replayed = parsed
                .replay()
                .unwrap_or_else(|e| panic!("{label}, seed {seed}: {e}"));
            assert_eq!(replayed.public().rules(), rules);
            assert_eq!(replayed.score(), game.score(), "{label}, seed {seed}");
            let pretty = Record::from_json(&record.to_json_pretty()).unwrap();
            assert_eq!(pretty, record);
        }
    }
    // The presets by name, a drawn set as "custom".
    let names: Vec<String> = rule_sets()
        .iter()
        .map(|(_, rules)| rules.preset_name().to_string())
        .collect();
    assert_eq!(&names[..4], ["default", "pagat", "majority", "taroknet"]);
    assert!(names[4..].iter().all(|name| name == "custom"), "{names:?}");
}

#[test]
fn a_record_with_the_switch_on_replays() {
    let rules = Rules::parse("S6=a").unwrap();
    for seed in 0..50u64 {
        let game = seeded_game_c_rules(seed, [0; 4], rules);
        let record = Record::of_game(seed, &game).unwrap();
        assert_eq!(record.toggles["S6"], "a");
        assert_eq!(record.preset, "custom");
        assert_eq!(record.replay().unwrap().score(), game.score());
    }
}

#[test]
fn a_version_1_file_reads_as_the_default() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/record_seed_42_v1.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let record = Record::from_json(&text).unwrap();
    assert_eq!(record.record_version, 1);
    assert_eq!(record.toggles.len(), 9);
    // Written by engine 0.5.1: replayed as another engine version (D135).
    let game = record.replay().expect("a version 1 record replays");
    // The Default of that time: the side writes pagat ultimo (spec 041).
    assert_eq!(game.public().rules(), Rules::DEFAULT.before_s41());
    assert_eq!(game.score().unwrap().entries(), record.entries);
}

/// Spec 041, criteria 4 and 5: a record of engine 0.6.0 names the preset
/// "default" and has no S41. It reads with the side's rule and keeps its
/// entries.
#[test]
fn a_record_without_s41_keeps_the_sides_pagat_ultimo() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/record_seed_42_engine_060.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let record = Record::from_json(&text).unwrap();
    assert_eq!(record.preset, "default");
    assert!(!record.toggles.contains_key("S41"));
    let game = record.replay().expect("a record of 0.6.0 replays");
    assert_eq!(game.public().rules(), Rules::DEFAULT.before_s41());
    assert_eq!(game.score().unwrap().entries(), record.entries);

    // Deals whose entries the rule changes: written under the side's rule
    // and stripped of S41, they replay to the same entries.
    let side = Rules::DEFAULT.before_s41();
    let mut changed = 0;
    for seed in 0..2_000u64 {
        let game = seeded_game_c_rules(seed, [0; 4], side);
        let mut record = Record::of_game(seed, &game).unwrap();
        record.toggles.remove("S41");
        record.preset = "default".to_string();
        record.engine_version = "0.6.0".to_string();
        let replayed = record.replay().unwrap_or_else(|e| panic!("{seed}: {e}"));
        assert_eq!(replayed.score(), game.score());
        let today = seeded_game_c_rules(seed, [0; 4], Rules::DEFAULT);
        changed += usize::from(today.score() != game.score());
    }
    assert!(changed > 20, "the rule changes entries: {changed}");
}

#[test]
fn the_toggles_must_match_the_entries() {
    // A deal with a mondfang, recorded under the Default, then planted
    // with S29 b and a custom preset: the replay writes −21 and fails.
    let seed = (0..500u64)
        .find(|&seed| {
            let game = seeded_game_c_rules(seed, [0; 4], Rules::DEFAULT);
            let score = game.score().unwrap();
            Seat::ALL.iter().any(|&s| score.parts(s).mondfang != 0)
        })
        .expect("a deal with a mondfang");
    let game = seeded_game_c_rules(seed, [0; 4], Rules::DEFAULT);
    let mut planted = Record::of_game(seed, &game).unwrap();
    planted.preset = "custom".to_string();
    planted.toggles.insert("S29".to_string(), "b".to_string());
    assert_eq!(
        Rules::DEFAULT.with("S29", 'b').unwrap().mondfang,
        MondfangValue::TwentyOne
    );
    assert!(matches!(planted.replay(), Err(RecordError::Entries { .. })));
}

#[test]
fn bad_headers_are_refused_with_the_name() {
    let game = seeded_game_c_rules(7, [0; 4], Rules::DEFAULT);
    let record = Record::of_game(7, &game).unwrap();
    assert!(record.replay().is_ok());

    let mut unknown = record.clone();
    unknown.toggles.insert("S99".to_string(), "a".to_string());
    assert!(header(&unknown).contains("S99"));

    let mut letter = record.clone();
    letter.toggles.insert("S25".to_string(), "c".to_string());
    let why = header(&letter);
    assert!(why.contains("S25") && why.contains("\"c\""), "{why}");

    let mut missing = record.clone();
    missing.toggles.remove("S40");
    assert!(header(&missing).contains("S40"));

    let mut preset = record.clone();
    preset.preset = "tournament".to_string();
    assert!(header(&preset).contains("tournament"));

    // A named preset whose toggles differ is refused, naming the toggle.
    let mut mismatch = record.clone();
    mismatch.toggles.insert("S14".to_string(), "b".to_string());
    let why = header(&mismatch);
    assert!(why.contains("default") && why.contains("S14"), "{why}");
}

/// Records of pagat.com and Majority written before spec 037 hold the
/// preset's name with the switch off. They still read, replay under their
/// own toggles and keep their score (spec 037, criterion 18).
#[test]
fn a_record_of_a_preset_from_before_the_switch_still_replays() {
    for name in ["pagat", "majority"] {
        let off = Rules::preset(name).unwrap().with("S6", 'b').unwrap();
        let game = seeded_game_c_rules(37_018, [0, 1, 0, 2], off);
        let mut record = Record::of_game(37_018, &game).unwrap();
        assert_eq!(record.preset, "custom");
        record.preset = name.to_string();
        let replayed = Record::from_json(&record.to_json())
            .unwrap()
            .replay()
            .unwrap();
        assert_eq!(replayed.public().rules(), off, "{name}");
        assert_eq!(replayed.score(), game.score(), "{name}");
    }
    // Only these two: the Default with the switch on is refused as before.
    let on = Rules::DEFAULT.with("S6", 'a').unwrap();
    let mut record = Record::of_game(37_019, &seeded_game_c_rules(37_019, [0; 4], on)).unwrap();
    record.preset = "default".to_string();
    assert!(record.replay().is_err());
}
