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
use tarok_bots::side_table::{Mode, Style, defends, klop_seat, measure, play, set_deal};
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
        search: false,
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
