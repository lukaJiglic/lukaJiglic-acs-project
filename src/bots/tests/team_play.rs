//! Spec 033, criteria 13 and 14 (E7, team play). Written from the criteria
//! before the code (D73). Teams are the true teams (reading 3).

use tarok_bots::BotKind;
use tarok_bots::arena::play_seating;
use tarok_bots::team_play::{
    Spot, TeamTable, card_points_against_rule, choice, has_partner, random_choice, spot,
};
use tarok_engine::trick::winner_so_far;
use tarok_engine::{Card, Game, Phase, Rank, Seat, Suit};

const SEED: u64 = 33_800;

/// Every position of a finished game, rebuilt by replaying its actions.
fn positions(game: &Game) -> Vec<Game> {
    let public = game.public();
    let mut g = Game::with_rules(
        &start_deal(game),
        public.dealer(),
        public.radelci(),
        public.rules(),
    );
    let mut out = Vec::new();
    for action in game.full().actions() {
        out.push(g.clone());
        g.apply(action).unwrap();
    }
    out
}

fn start_deal(game: &Game) -> tarok_engine::Deal {
    let full = game.full();
    let public = game.public();
    let mut hands = full.hands();
    for e in public.events() {
        if let (tarok_engine::EventKind::Play(c), Some(s)) = (e.kind, e.seat) {
            hands[s.index()].insert(c);
        }
    }
    if let Some(d) = public.declarer() {
        hands[d.index()] = (hands[d.index()] | full.discards()) - public.taken_cards();
    }
    tarok_engine::Deal::new(hands, full.talon()).unwrap()
}

fn games(n: u64) -> Vec<Game> {
    let m = BotKind::RuleV0;
    (0..n)
        .map(|d| play_seating(SEED, d, 0, [&m, &m]).unwrap().game)
        .collect()
}

#[test]
fn c13_a_spot_is_exactly_a_teammate_winning_and_a_choice() {
    let mut spots = 0;
    let mut checked = 0;
    for game in games(400) {
        let Some(contract) = game.public().contract() else {
            continue;
        };
        let with_partner = contract.calls_king() && game.full().partner().is_some();
        for pos in positions(&game) {
            if pos.phase() != Phase::Play {
                continue;
            }
            checked += 1;
            let seat = pos.to_act().unwrap();
            let trick = pos.public().current_trick();
            let legal = pos.legal_actions().len();
            // Independent statement of the rule, on the true teams.
            let want = with_partner && !trick.is_empty() && legal >= 2 && {
                let leader = pos.public().leader().unwrap();
                let w = leader.plus(winner_so_far(trick));
                w != seat && pos.full().on_declarer_side(w) == pos.full().on_declarer_side(seat)
            };
            let got = spot(&pos);
            assert_eq!(got.is_some(), want, "seat {seat:?} trick {trick:?}");
            if let Some(s) = got {
                spots += 1;
                assert_eq!(s.seat, seat);
                assert_eq!(s.declarer_side, pos.full().on_declarer_side(seat));
                assert_eq!(s.legal.len(), legal as usize);
            }
        }
    }
    assert!(
        checked > 10_000 && spots > 1_000,
        "{checked} plays, {spots} spots"
    );
}

fn hand_spot() -> Spot {
    // A teammate leads kralj srce; the seat holds dama srce, 7 srce and
    // 8 srce, all legal. The dama would not take the trick from a king.
    let pip = |n| Card::pip(Suit::Srce, n).unwrap();
    Spot {
        seat: Seat::ALL[1],
        declarer_side: false,
        partner_public: true,
        legal: vec![Card::court(Suit::Srce, Rank::Dama), pip(3), pip(4)],
        trick: vec![Card::court(Suit::Srce, Rank::Kralj)],
        teammate_position: 0,
    }
}

#[test]
fn c13_the_measures_of_one_choice() {
    let s = hand_spot();
    let dama = s.legal[0];
    let m = choice(&s, dama);
    assert_eq!(m.points, 4.0);
    assert!(m.values_differ);
    assert_eq!(m.highest, 1.0);
    // No legal card takes the trick from the king: no choice about it.
    assert!(!m.take_or_keep);
    assert_eq!(m.overtake, 0.0);
    let m = choice(&s, s.legal[1]);
    assert_eq!((m.points, m.highest), (1.0, 0.0));
}

#[test]
fn c13_random_legal_play_is_the_mean_over_the_legal_cards() {
    let s = hand_spot();
    let m = random_choice(&s);
    assert!((m.points - 2.0).abs() < 1e-9, "{}", m.points);
    assert!((m.highest - 1.0 / 3.0).abs() < 1e-9);
    assert_eq!(m.overtake, 0.0);
    // A teammate leads tarok V; the seat holds III and IX: IX takes the
    // trick, III leaves it. Both worth 1: no smearing choice.
    let mut s = hand_spot();
    s.trick = vec![Card::tarok(5).unwrap()];
    s.legal = vec![Card::tarok(3).unwrap(), Card::tarok(9).unwrap()];
    let m = random_choice(&s);
    assert!(m.take_or_keep);
    assert!(!m.values_differ);
    assert!((m.overtake - 0.5).abs() < 1e-9);
    assert_eq!(choice(&s, s.legal[1]).overtake, 1.0);
}

#[test]
fn c13_shares_leave_out_the_spots_without_a_choice() {
    let mut t = TeamTable::default();
    for d in 0..300 {
        let m = BotKind::RuleV0;
        t.add_game(&play_seating(SEED, d, 0, [&m, &m]).unwrap().game);
    }
    for c in t.cells.iter().flatten().flatten() {
        assert!(c.value_positions <= c.positions && c.keep_positions <= c.positions);
        assert!(c.highest <= c.value_positions as f64 + 1e-9);
    }
    let all: u64 = t.cells[0].iter().flatten().map(|c| c.positions).sum();
    let value: u64 = t.cells[0].iter().flatten().map(|c| c.value_positions).sum();
    let keep: u64 = t.cells[0].iter().flatten().map(|c| c.keep_positions).sum();
    assert!(value > 0 && value < all, "{value} of {all}");
    assert!(keep > 0 && keep < all, "{keep} of {all}");
}

#[test]
fn c14_a_rule_v0_game_played_out_by_rule_v0_is_itself() {
    // rule-v0 is deterministic: its own deal played out by rule-v0 from the
    // first card gives the same card points.
    let mut n = 0;
    for d in 0..300 {
        let m = BotKind::RuleV0;
        let game = play_seating(SEED, d, 0, [&m, &m]).unwrap().game;
        if let Some((a, b)) = card_points_against_rule(&game) {
            assert_eq!(a, b, "deal {d}");
            n += 1;
        }
        assert_eq!(
            card_points_against_rule(&game).is_some(),
            has_partner(&game)
        );
    }
    assert!(n > 100, "{n}");
}

#[test]
fn c13_c14_the_table_counts_the_same_spots_for_each_chooser() {
    let mut t = TeamTable::default();
    for d in 0..200 {
        let m = BotKind::RuleV0;
        // The model's choice is the card the game played; here the game
        // is rule-v0's, so the model's row and rule-v0's row must agree.
        t.add_game(&play_seating(SEED, d, 0, [&m, &m]).unwrap().game);
    }
    let total = |who: usize| -> u64 { t.cells[who].iter().flatten().map(|c| c.positions).sum() };
    assert!(total(0) > 300);
    assert_eq!(total(0), total(1));
    assert_eq!(total(0), total(2));
    // The same game for model and rule-v0: equal rows.
    assert_eq!(t.cells[0], t.cells[1]);
    let leads: u64 = t.called_leads.values().sum();
    assert!(leads > 20, "{leads} leads of the called suit");
    let v = t.to_json("rule-v0", SEED);
    assert!(v["smearing"].as_array().unwrap().len() == 12);
}
