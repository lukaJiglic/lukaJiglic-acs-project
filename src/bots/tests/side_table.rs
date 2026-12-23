//! Spec 042: the table of one side's cards. Klop and berač with the
//! contract set (reading 6), and which seat defends, as the encoding's own
//! role says it (criterion 7: the Python side routes by that bit).

mod common;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::view_of;
use tarok_bots::arena::{deal_of, play_seating};
use tarok_bots::net::ChoiceRule;
use tarok_bots::rule_v0::is_berac_hand;
use tarok_bots::set_contract::SetContract;
use tarok_bots::side_table::{
    Mode, Rows, Style, defends, klop_seat, measure, pairings, play, set_deal,
};
use tarok_bots::{Model, NetMaker};
use tarok_engine::encode::{self, STATE_FEATURES};
use tarok_engine::{Contract, Game, Phase, Rules};

/// The own role "opponent" in the encoding: block B4, entry 2.
const OPPONENT: usize = 727 + 2;

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c4/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
    }))
}

fn net() -> Style {
    Style::Net {
        model: model(),
        rule: ChoiceRule::LikelyEverywhere,
    }
}

/// Replays a game of the deal `d` and checks `defends` against the
/// encoding at every decision. The decisions it defends.
fn check_roles(game: &Game, seed: u64, d: u64) -> usize {
    let (_, deal, dealer) = deal_of(seed, d);
    let mut defended = 0;
    let mut g = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
    for a in game.full().actions() {
        let view = view_of(&g);
        let mut state = vec![0f32; STATE_FEATURES];
        encode::write_state_views(view.public(), view.own(), &mut state);
        let encoded = g.phase() == Phase::Play && state[OPPONENT] > 0.5;
        assert_eq!(defends(&view), encoded);
        defended += usize::from(encoded);
        g.apply(a).unwrap();
    }
    defended
}

#[test]
fn klop_and_berac_come_about_and_the_rest_is_the_base() {
    let base = net();
    // The style seat stands in every place from the dealer equally often,
    // and its entry is the one counted.
    let mut places = [0; 4];
    for d in 0..16 {
        let g = play(&model(), 91_042, d, Mode::Klop, &base, &base);
        assert_eq!(g.public().contract(), Some(Contract::Klop));
        let dealer = g.public().dealer();
        let seat = klop_seat(dealer, d);
        places[(seat.index() + 4 - dealer.index()) % 4] += 1;
        let entry = f64::from(g.score().unwrap().entry(seat));
        assert_eq!(measure(&g, d), Some((3, entry, false)));
    }
    assert_eq!(places, [4; 4]);
    let mut berac = 0;
    for d in 0..12 {
        let (seed, dealer, contract) = set_deal(91_043, d, Mode::Berac);
        let declarer = dealer.plus((d % 4) as usize);
        assert_eq!(contract, SetContract::Berac(declarer));
        let deal = contract.deal(seed);
        let hands = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT)
            .full()
            .hands();
        assert!(is_berac_hand(hands[declarer.index()]), "deal {d}");
        assert_eq!(hands[declarer.index()].len(), 12);
        let g = play(&model(), 91_043, d, Mode::Berac, &base, &base);
        assert_eq!(g.public().contract(), Some(Contract::Berac));
        assert_eq!(g.public().declarer(), Some(declarer));
        assert_eq!(measure(&g, d).unwrap().0, 2);
        berac += 1;
    }
    assert_eq!(berac, 12);
}

#[test]
fn natural_base_on_both_sides_is_the_network_alone() {
    let base = net();
    let alone = NetMaker {
        model: model(),
        name: "c4".into(),
        rule: ChoiceRule::LikelyEverywhere,
    };
    let mut defended = 0;
    for d in 0..6 {
        let g = play(&model(), 91_044, d, Mode::Natural, &base, &base);
        let same = play_seating(91_044, d, 0, [&alone, &alone]).unwrap().game;
        assert!(g.full().actions().eq(same.full().actions()));
        defended += check_roles(&g, 91_044, d);
    }
    assert!(defended > 50, "{defended}");
}

/// Spec 044: the draws that fit the guess, as a style of the table.
#[test]
fn a_style_with_likely_hands() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/tarok-c4/model.safetensors"
    );
    let Ok(Style::Net { rule, .. }) = Style::parse(&format!("likely-512-0.5:{file}")) else {
        panic!("a net style");
    };
    assert_eq!(rule, ChoiceRule::Likely(512, 50));
    for wrong in ["likely-512", "likely-512-0.555", "likely-64-0.5"] {
        assert!(Style::parse(&format!("{wrong}:{file}")).is_err(), "{wrong}");
    }
}

/// The rows of a stopped table: the next start goes on where they end.
#[test]
fn the_rows_go_on_after_a_stop() {
    let path = std::env::temp_dir().join(format!("tarok-rows-{}.txt", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let block = |x: f64| {
        vec![
            vec![Some((0, x, true)), None],
            vec![Some((1, -x, false)); 2],
        ]
    };
    let mut rows = Rows::open(&path, "head", 2).unwrap();
    rows.add(block(1.5)).unwrap();
    rows.add(block(2.0)).unwrap();
    let whole = std::fs::read_to_string(&path).unwrap();
    // A stop in the middle of the third block.
    std::fs::write(&path, format!("{whole}[4,[[[0,1.0")).unwrap();
    let mut again = Rows::open(&path, "head", 2).unwrap();
    assert_eq!(again.deals(), 4);
    again.add(block(3.0)).unwrap();
    let last = Rows::open(&path, "head", 2).unwrap().into_lines();
    assert_eq!(last[0][4], Some((0, 3.0, true)));
    assert_eq!(last[1][3], Some((1, -2.0, false)));
    assert_eq!((last[0].len(), last[1].len()), (6, 6));
    // Another command, a block that is there twice, a file that is no text.
    assert!(Rows::open(&path, "other", 2).is_err());
    let second = whole.lines().nth(2).unwrap();
    std::fs::write(&path, format!("{whole}{second}\n")).unwrap();
    assert!(Rows::open(&path, "head", 2).is_err());
    std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
    assert!(Rows::open(&path, "head", 2).is_err());
    assert_eq!(
        std::fs::read(&path).unwrap().len(),
        3,
        "and it is left alone"
    );
    std::fs::remove_file(&path).unwrap();
}

/// Criterion 17 of spec 044: another player on the other side. Declarer's
/// side first, then the defence.
#[test]
fn the_other_side_is_the_one_no_line_names() {
    let kind = |s: &Style| match s {
        Style::Random => "random",
        Style::Rule => "rule",
        Style::Net { .. } => "net",
    };
    let kinds = |one_side: bool, other: &Style, lines: &[(&str, Style)]| {
        pairings(&net(), other, one_side, lines).map(|p| {
            p.iter()
                .map(|(a, b)| (kind(a), kind(b)))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(
        kinds(true, &Style::Rule, &[("defence", Style::Random)]).unwrap(),
        [("rule", "net"), ("rule", "random")]
    );
    assert_eq!(
        kinds(true, &Style::Rule, &[("declarer", Style::Random)]).unwrap(),
        [("net", "rule"), ("random", "rule")]
    );
    let both = [("defence", Style::Random), ("declarer", Style::Rule)];
    assert_eq!(
        kinds(false, &net(), &both).unwrap(),
        [("net", "net"), ("net", "random"), ("rule", "net")]
    );
    assert!(kinds(true, &Style::Rule, &both).is_err());
    assert!(kinds(false, &net(), &[("klop", Style::Rule)]).is_err());
    assert!(kinds(false, &net(), &[]).is_err());
}
