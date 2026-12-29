//! The quick comparison of ways to pick a card (`one_step`).

use std::path::Path;
use std::sync::Arc;

use tarok_bots::Model;
use tarok_bots::net::ChoiceRule;
use tarok_bots::one_step::{Row, Way, measure, rows_left};

fn way(rule: &str) -> Way {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c5/model.safetensors");
    let model = Model::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    Way {
        model: Arc::new(model.with_home_suits()),
        rule: ChoiceRule::from_name(rule).unwrap(),
    }
}

/// The same way changes nothing. Another one counts only where it plays
/// another card, and two equal ones get the same number.
#[test]
fn a_way_gains_only_by_its_changed_cards() {
    let ways = [
        "likely-everywhere",
        "likely-everywhere",
        "search-8",
        "search-8",
    ]
    .map(way);
    let alone = ChoiceRule::LikelyEverywhere;
    let mut changed = 0;
    for d in 0..4 {
        let row = measure(&ways, alone, 4_409_003, d);
        assert_eq!((row.gain[0], row.changed[0]), ([0.0; 2], [0; 2]));
        assert_eq!((row.gain[1], row.changed[1]), (row.gain[2], row.changed[2]));
        for side in 0..2 {
            assert!(row.changed[1][side] <= row.decisions[side]);
            assert!(row.changed[1][side] > 0 || row.gain[1][side] == 0.0);
        }
        let (sides, thirds): (f64, f64) = (row.gain[1].iter().sum(), row.thirds[1].iter().sum());
        assert!((sides - thirds).abs() < 1e-9);
        changed += row.changed[1].iter().sum::<u32>();
        assert_eq!(
            row,
            measure(&ways, alone, 4_409_003, d),
            "the same numbers again"
        );
    }
    assert!(changed > 0);
}

/// The ending changes what a card is worth, not which cards are changed.
#[test]
fn another_ending_changes_the_values_only() {
    let ways = ["likely-everywhere", "search-8"].map(way);
    let by = |rule: &str| {
        let rule = ChoiceRule::from_name(rule).unwrap();
        (0..3)
            .map(|d| measure(&ways, rule, 4_409_003, d))
            .collect::<Vec<_>>()
    };
    let (alone, searched) = (by("likely-everywhere"), by("search-8"));
    let changed = |rows: &[tarok_bots::one_step::Row]| -> Vec<_> {
        rows.iter().map(|r| r.changed.clone()).collect()
    };
    assert_eq!(changed(&alone), changed(&searched));
    assert_ne!(alone, searched);
}

/// A stopped run goes on: the rows come back bit for bit, a line that was cut
/// off is left out, and the rows of another run are refused.
#[test]
fn a_stopped_run_keeps_its_rows() {
    let row = |x: f64| Row {
        decisions: [3, 4],
        gain: vec![[x, -0.1 - 0.2], [f64::MIN_POSITIVE, 1.0 / 3.0]],
        changed: vec![[1, 0], [0, 2]],
        thirds: vec![[x, 0.0, -0.0], [0.1, 0.2, 0.3]],
    };
    let rows = [row(0.1), row(-7.25), row(1e300)];
    let text: String = (rows.iter().zip(0..))
        .map(|(r, d)| r.to_line(d) + "\n")
        .collect();
    let text = format!("head\n{text}");
    assert_eq!(rows_left(&text, "head").unwrap(), rows);
    assert_eq!(
        rows_left(&text[..text.len() - 4], "head").unwrap(),
        rows[..2]
    );
    assert!(rows_left(&text, "another head").is_err());
    let twice = format!("{text}{}\n", rows[2].to_line(2));
    assert!(rows_left(&twice, "head").is_err());
}
