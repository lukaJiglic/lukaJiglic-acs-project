//! Spec 033, criteria 13 and 14 (E7, team play). Written from the criteria
//! before the code (D73). Teams are the true teams (reading 3), in every
//! contract with a declarer (D262): the declarer and the partner, the two
//! seats not called, and the three opponents of a declarer alone (solo,
//! berač, the called king in the talon or the declarer's hand). Klop has
//! no teams.

use tarok_bots::arena::play_seating;
use tarok_bots::team_play::{
    Cell, Group, Spot, TeamTable, against_rule, choice, group, random_choice, spot,
};
use tarok_bots::{BotKind, Key, Letter, view::BotView};
use tarok_engine::rules::TrulaTrick;
use tarok_engine::trick::winner_so_far;
use tarok_engine::{Card, Contract, Deal, Game, Phase, Rank, Rules, Seat, Suit};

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

/// A whole game of random play in all four seats. Random bidding gives
/// mostly valat, some solo brez, berač and odprti berač (with `extra`); the
/// contracts with a called king and klop come from `rule-v0`'s games.
fn random_game(seed: u64, extra: bool) -> Game {
    let deal = Deal::from_seed(seed);
    let rules = Rules {
        extra_contracts: extra,
        ..Rules::DEFAULT
    };
    let mut game = Game::with_rules(&deal, Seat::ALL[(seed % 4) as usize], [0; 4], rules);
    let mut bots: Vec<_> = (0..4)
        .map(|seat| {
            BotKind::Random.make(Key {
                seed,
                deal: 0,
                seat,
                letter: Letter::A,
            })
        })
        .collect();
    while game.phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let action = bots[seat.index()].act(&view).action;
        game.apply(action).unwrap();
    }
    game
}

/// rule-v0's games and random games of every contract.
fn mixed_games() -> Vec<Game> {
    let mut out = games(300);
    out.extend((0..900).map(|s| random_game(338_000 + s, s % 3 == 0)));
    out
}

/// The group by an independent statement of D263, from the start deal: a
/// partner is a seat other than the declarer dealt the called king.
fn want_group(game: &Game) -> Option<Group> {
    let public = game.public();
    let contract = public.contract()?;
    let declarer = public.declarer()?;
    if contract == Contract::Klop {
        return None;
    }
    if matches!(contract, Contract::Berac | Contract::OdprtiBerac) {
        return Some(Group::Berac);
    }
    let deal = start_deal(game);
    let dealt_to_another = public.called_suit().is_some_and(|suit| {
        let king = Card::court(suit, Rank::Kralj);
        Seat::ALL
            .into_iter()
            .any(|s| s != declarer && deal.hand(s).contains(king))
    });
    Some(if dealt_to_another {
        Group::Partner
    } else {
        Group::Alone
    })
}

#[test]
fn c13_teams_are_the_true_teams_in_every_contract() {
    let mut seen = [0u32; 3];
    let mut klop = 0;
    for game in mixed_games() {
        let g = group(&game);
        assert_eq!(g, want_group(&game), "{:?}", game.public().contract());
        match g {
            Some(g) => seen[g as usize] += 1,
            None => klop += 1,
        }
        // A declarer alone has no teammate: the declarer's side is one seat.
        if g == Some(Group::Alone) || g == Some(Group::Berac) {
            let d = game.public().declarer().unwrap();
            for s in Seat::ALL {
                assert_eq!(game.full().on_declarer_side(s), s == d);
            }
        }
    }
    assert!(
        seen.iter().all(|&n| n > 20) && klop > 10,
        "{seen:?}, klop {klop}"
    );
}

#[test]
fn c13_a_spot_is_exactly_a_teammate_winning_and_a_choice() {
    let mut spots = 0;
    let mut checked = 0;
    let mut by_group = [0u32; 3];
    for game in mixed_games() {
        let team = want_group(&game);
        for pos in positions(&game) {
            if pos.phase() != Phase::Play {
                continue;
            }
            checked += 1;
            let seat = pos.to_act().unwrap();
            let trick = pos.public().current_trick();
            let legal = pos.legal_actions().len();
            // Independent statement of the rule, on the true teams.
            // In berač each seat must beat if it can: no choice to leave
            // the trick with a teammate, so no spot.
            let want = matches!(team, Some(Group::Partner | Group::Alone))
                && !trick.is_empty()
                && legal >= 2
                && {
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
                assert_eq!(Some(s.group), team);
                // Alone, the declarer never has a teammate to win a trick.
                if s.group != Group::Partner {
                    assert!(!s.declarer_side);
                }
                by_group[s.group as usize] += 1;
            }
        }
    }
    assert!(
        checked > 10_000 && spots > 1_000 && by_group[0] > 100 && by_group[1] > 100,
        "{checked} plays, {spots} spots, by group {by_group:?}"
    );
}

fn hand_spot() -> Spot {
    // A teammate leads kralj srce; the seat holds dama srce, 7 srce and
    // 8 srce, all legal. The dama would not take the trick from a king.
    let pip = |n| Card::pip(Suit::Srce, n).unwrap();
    Spot {
        seat: Seat::ALL[1],
        group: Group::Partner,
        declarer_side: false,
        partner_public: true,
        legal: vec![Card::court(Suit::Srce, Rank::Dama), pip(3), pip(4)],
        trick: vec![Card::court(Suit::Srce, Rank::Kralj)],
        teammate_position: 0,
        trula: TrulaTrick::PagatLast,
        colour: false,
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
    for game in mixed_games() {
        t.add_game(&game);
    }
    for c in t.cells.iter().flatten().flatten().flatten() {
        assert!(c.value_positions <= c.positions && c.keep_positions <= c.positions);
        assert!(c.highest <= c.value_positions as f64 + 1e-9);
    }
    let all: u64 = t.cells[0]
        .iter()
        .flatten()
        .flatten()
        .map(|c| c.positions)
        .sum();
    let value: u64 = t.cells[0]
        .iter()
        .flatten()
        .flatten()
        .map(|c| c.value_positions)
        .sum();
    let keep: u64 = t.cells[0]
        .iter()
        .flatten()
        .flatten()
        .map(|c| c.keep_positions)
        .sum();
    // Alone the declarer's side has no spot; berač has none at all.
    assert_eq!(t.cells[0][Group::Alone as usize][0], [Cell::default(); 2]);
    assert!(t.cells[0][Group::Alone as usize][1][1].positions > 0);
    assert_eq!(t.cells[0][Group::Berac as usize], [[Cell::default(); 2]; 2]);
    assert!(t.deals.iter().all(|&n| n > 20), "{:?}", t.deals);
    assert!(value > 0 && value < all, "{value} of {all}");
    assert!(keep > 0 && keep < all, "{keep} of {all}");
}

#[test]
fn c14_a_rule_v0_game_played_out_by_rule_v0_is_itself() {
    // rule-v0 is deterministic: its own deal played out by rule-v0 from the
    // first card gives the same card points and the same result.
    let mut n = [0u32; 3];
    for game in games(300) {
        let o = against_rule(&game);
        assert_eq!(o.map(|o| o.group), group(&game));
        if let Some(o) = o {
            if let Some(p) = o.points {
                assert_eq!(p.0, p.1);
            }
            assert_eq!(o.won.0, o.won.1);
            n[o.group as usize] += 1;
        }
    }
    assert!(n[Group::Partner as usize] > 100, "{n:?}");
    // On random games the play-out differs, and the game's own side is
    // what the game scored.
    let mut differ = 0;
    for s in 0..300 {
        let game = random_game(339_000 + s, s % 2 == 0);
        let o = against_rule(&game);
        assert_eq!(o.map(|o| o.group), group(&game));
        if let Some(o) = o {
            let score = game.score().unwrap();
            // Card points count only where they decide the game: not in
            // valat, barvni valat or berač, which stop early.
            let contract = game.public().contract().unwrap();
            let counted = !contract.is_negative()
                && !matches!(contract, Contract::Valat | Contract::BarvniValat);
            assert_eq!(o.points.is_some(), counted, "{contract:?}");
            if let Some(p) = o.points {
                assert_eq!(p.0, score.declarer_points());
            }
            assert_eq!(o.won.0, score.declarer_won());
        }
    }
    // Random play against rule-v0: the play-out by rule-v0 alone differs.
    let (random, rule) = (BotKind::Random, BotKind::RuleV0);
    for d in 0..300 {
        let game = play_seating(SEED, d, 0, [&random, &rule]).unwrap().game;
        if let Some(Some(p)) = against_rule(&game).map(|o| o.points) {
            assert_eq!(p.0, game.score().unwrap().declarer_points());
            differ += u32::from(p.0 != p.1);
        }
    }
    assert!(differ > 50, "{differ}");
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
    let total = |who: usize| -> u64 {
        t.cells[who]
            .iter()
            .flatten()
            .flatten()
            .map(|c| c.positions)
            .sum()
    };
    assert!(total(0) > 300);
    assert_eq!(total(0), total(1));
    assert_eq!(total(0), total(2));
    // The same game for model and rule-v0: equal rows.
    assert_eq!(t.cells[0], t.cells[1]);
    let leads: u64 = t.called_leads.values().sum();
    assert!(leads > 20, "{leads} leads of the called suit");
    let v = t.to_json("rule-v0", SEED);
    // Per chooser: with a partner both sides, public or not (4 rows); alone
    // the opponents only (2 rows); berač has no spots.
    assert_eq!(v["smearing"].as_array().unwrap().len(), 3 * 6);
}
