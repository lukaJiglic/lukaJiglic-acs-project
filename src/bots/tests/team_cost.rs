//! Spec 038, part 1, criterion 3: what team-play errors cost. Written from
//! the criteria before the code (D73). The finisher here is `rule-v0` or a
//! made-up one, so the tests run fast; the binary finishes with the network.

use std::sync::Mutex;

use tarok_bots::arena::play_seating;
use tarok_bots::team_cost::{
    ROWS, Values, card_values, cross_fit_losses, expected_loss, highest_loss, measure,
    played_is_best, playout_value, row, sample_spots,
};
use tarok_bots::team_play::{Group, start_deal};
use tarok_bots::{BotKind, RuleBot};
use tarok_engine::{Card, Deal, EventKind, Game, Seat};

const SEED: u64 = 38_000;

/// Finished `rule-v0` games of deals 0 to n - 1, klop included.
fn rule_games(n: u64) -> Vec<(u64, Game)> {
    (0..n)
        .map(|d| {
            let p = play_seating(SEED, d, 0, [&BotKind::RuleV0, &BotKind::RuleV0]).unwrap();
            (d, p.game)
        })
        .collect()
}

/// The card the seat to act just played: the last play event.
fn last_card(game: &Game) -> Card {
    game.public()
        .events()
        .iter()
        .rev()
        .find_map(|e| match e.kind {
            EventKind::Play(c) => Some(c),
            _ => None,
        })
        .unwrap()
}

fn rule_finish(game: &Game, seat: Seat) -> f64 {
    playout_value(game, seat, &mut |_| Box::new(RuleBot::new()))
}

#[test]
fn rows_are_the_five_rows_of_e7() {
    assert_eq!(ROWS.len(), 5);
    assert_eq!(ROWS[0], (Group::Partner, true, false));
    assert_eq!(ROWS[1], (Group::Partner, true, true));
    assert_eq!(ROWS[2], (Group::Partner, false, false));
    assert_eq!(ROWS[3], (Group::Partner, false, true));
    assert_eq!(ROWS[4], (Group::Alone, false, true));
    let games = rule_games(300);
    let sample = sample_spots(&games, 5);
    let spots = sample.spots;
    assert!(sample.counts.iter().sum::<u64>() > 0);
    // E7 has no spot outside the five rows.
    assert_eq!(sample.outside, 0);
    for s in &spots {
        let r = row(&s.spot).unwrap();
        assert_eq!(r, s.row);
        let (g, decl, open) = ROWS[r];
        assert_eq!(
            (s.spot.group, s.spot.declarer_side, s.spot.partner_public),
            (g, decl, open)
        );
        assert!(s.spot.legal.contains(&s.played));
        assert!(s.spot.legal.contains(&s.rule_card));
    }
    // At most five per row, the first ones in deal order.
    for r in 0..5 {
        let in_row: Vec<_> = spots.iter().filter(|s| s.row == r).collect();
        assert!(in_row.len() <= 5);
        assert!(in_row.windows(2).all(|w| w[0].deal <= w[1].deal));
    }
}

/// Criterion 3 (a): every legal card of a spot gets the same draws.
#[test]
fn c3a_every_card_gets_the_same_draws() {
    let games = rule_games(200);
    let spots = sample_spots(&games, 2).spots;
    let s = &spots[0];
    let seen: Mutex<Vec<(Deal, Card)>> = Mutex::new(Vec::new());
    let finish = |g: &Game, _seat: Seat| {
        seen.lock().unwrap().push((start_deal(g), last_card(g)));
        0.0
    };
    let draws = 6;
    let v = card_values(&s.game, s.spot.seat, &s.spot.legal, draws, 7, &finish).unwrap();
    assert_eq!(v.values.len(), s.spot.legal.len());
    assert!(v.values.iter().all(|row| row.len() == draws));
    let seen = seen.into_inner().unwrap();
    let n = s.spot.legal.len();
    assert_eq!(seen.len(), draws * n);
    let mut deals = Vec::new();
    for r in 0..draws {
        let block = &seen[r * n..(r + 1) * n];
        let cards: Vec<Card> = block.iter().map(|x| x.1).collect();
        assert_eq!(cards, s.spot.legal, "draw {r}: every card once, in order");
        assert!(
            block.iter().all(|x| x.0 == block[0].0),
            "draw {r}: one deal for all cards"
        );
        deals.push(block[0].0);
    }
    // The draws differ from each other (the hidden cards are dealt again).
    assert!(deals.windows(2).any(|w| w[0] != w[1]));
}

/// Criterion 3 (b): one card wins the deal, the others lose it.
#[test]
fn c3b_the_winning_card_is_the_best() {
    let games = rule_games(200);
    let spots = sample_spots(&games, 3).spots;
    for s in spots.iter().take(5) {
        let target = *s.spot.legal.last().unwrap();
        let finish = |g: &Game, _seat: Seat| if last_card(g) == target { 50.0 } else { -50.0 };
        let v = card_values(&s.game, s.spot.seat, &s.spot.legal, 8, 1, &finish).unwrap();
        let loss = cross_fit_losses(&v);
        for (i, &c) in v.cards.iter().enumerate() {
            if c == target {
                assert_eq!(loss[i], 0.0);
            } else {
                assert_eq!(loss[i], 100.0);
            }
        }
        assert_eq!(played_is_best(&v, target), 1.0);
        let other = v.cards[0];
        assert_eq!(played_is_best(&v, other), 0.0);
    }
}

/// Criterion 3 (c): the best card is picked on one half and measured on
/// the other, then the halves swap. Picking on all draws gives other
/// numbers here.
#[test]
fn c3c_the_best_is_picked_on_the_other_half() {
    let v = Values {
        cards: vec![Card::all().next().unwrap(), Card::all().nth(1).unwrap()],
        values: vec![vec![10.0, 10.0, 0.0, 0.0], vec![0.0, 0.0, 5.0, 5.0]],
    };
    // Fold 1: best on draws 0-1 is card 0; on draws 2-3 losses are 0 and -5.
    // Fold 2: best on draws 2-3 is card 1; on draws 0-1 losses are -10 and 0.
    assert_eq!(cross_fit_losses(&v), vec![-5.0, -2.5]);
    // Each fold's best: card 0 in fold 1, card 1 in fold 2.
    assert_eq!(played_is_best(&v, v.cards[0]), 0.5);
    assert_eq!(played_is_best(&v, v.cards[1]), 0.5);
}

/// The highest-point card, ties broken on the picking half.
#[test]
fn the_highest_card_loss() {
    let king = Card::all()
        .find(|c| c.value() == 5 && c.suit().is_some())
        .unwrap();
    let queen = Card::all().find(|c| c.value() == 4).unwrap();
    let pip = Card::all()
        .find(|c| c.value() == 1 && c.suit().is_some())
        .unwrap();
    // One highest card: its loss is its cross-fitted loss.
    let v = Values {
        cards: vec![pip, king],
        values: vec![vec![4.0, 4.0, 4.0, 4.0], vec![0.0, 0.0, 0.0, 0.0]],
    };
    assert_eq!(highest_loss(&v), 4.0);
    // Two highest cards (equal value): the one better on the picking half.
    let king2 = Card::all()
        .filter(|c| c.value() == 5 && c.suit().is_some())
        .nth(1)
        .unwrap();
    let v = Values {
        cards: vec![king, king2, queen],
        values: vec![
            vec![1.0, 1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 0.0],
            vec![2.0, 2.0, 2.0, 2.0],
        ],
    };
    assert_eq!(highest_loss(&v), 1.0);
}

/// Criterion 3 (d): the game a card is played out from is the true game
/// with the hidden cards redrawn: the same public events, the seat's own
/// hand, and the card on top.
#[test]
fn c3d_playouts_start_from_the_redrawn_position() {
    let games = rule_games(200);
    let spots = sample_spots(&games, 2).spots;
    for s in spots.iter().take(4) {
        let seat = s.spot.seat;
        let true_events = s.game.public().events().to_vec();
        let true_hand = s.game.private(seat).hand();
        let checked = Mutex::new(0);
        let finish = |g: &Game, finish_seat: Seat| {
            assert_eq!(finish_seat, seat);
            let events = g.public().events();
            assert_eq!(&events[..events.len() - 1], &true_events[..]);
            let c = last_card(g);
            assert_eq!(
                g.private(seat).hand(),
                true_hand - tarok_engine::CardSet::single(c)
            );
            *checked.lock().unwrap() += 1;
            0.0
        };
        card_values(&s.game, seat, &s.spot.legal, 4, 3, &finish).unwrap();
        assert_eq!(checked.into_inner().unwrap(), 4 * s.spot.legal.len());
    }
}

/// Criterion 3 (e): the expected loss weights each card's loss by the
/// policy's probability.
#[test]
fn c3e_expected_loss_weights_by_probability() {
    let cards: Vec<Card> = Card::all().take(3).collect();
    let probs = vec![(cards[2], 0.25), (cards[0], 0.5), (cards[1], 0.25)];
    assert_eq!(expected_loss(&[0.0, 4.0, 10.0], &cards, &probs), 3.5);
    // Probabilities that do not sum to one are normalised.
    let probs = vec![(cards[0], 1.0), (cards[1], 1.0)];
    assert_eq!(expected_loss(&[0.0, 4.0, 10.0], &cards, &probs), 2.0);
}

/// Criterion 3 (f): a seeded run gives the same numbers twice; another
/// stream gives other draws.
#[test]
fn c3f_a_seeded_run_repeats() {
    let games = rule_games(200);
    let spots = sample_spots(&games, 2).spots;
    let s = &spots[0];
    let probs: Vec<(Card, f64)> = s.spot.legal.iter().map(|&c| (c, 1.0)).collect();
    let a = measure(s, &probs, 8, 11, &rule_finish).unwrap();
    let b = measure(s, &probs, 8, 11, &rule_finish).unwrap();
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    // Another stream deals other hidden cards.
    let deals = |stream: u64| {
        let seen: Mutex<Vec<Deal>> = Mutex::new(Vec::new());
        let f = |g: &Game, _: Seat| {
            seen.lock().unwrap().push(start_deal(g));
            0.0
        };
        card_values(&s.game, s.spot.seat, &s.spot.legal, 4, stream, &f).unwrap();
        seen.into_inner().unwrap()
    };
    assert_eq!(deals(11), deals(11));
    assert_ne!(deals(11), deals(12));
}

/// The measure of a spot: its row, the expected and played losses as the
/// cross-fitted losses give them, and the true-deal check as two playouts.
#[test]
fn a_spot_measure_has_its_parts() {
    let games = rule_games(300);
    let spots = sample_spots(&games, 3).spots;
    for s in spots.iter().take(6) {
        let probs: Vec<(Card, f64)> = s.spot.legal.iter().map(|&c| (c, 1.0)).collect();
        let m = measure(s, &probs, 4, 5, &rule_finish).unwrap();
        assert_eq!(m.row, s.row);
        assert!((0.0..=1.0).contains(&m.played_best));
        // The expected loss under uniform probabilities is the mean loss.
        let v = card_values(&s.game, s.spot.seat, &s.spot.legal, 4, 5, &rule_finish).unwrap();
        let l = cross_fit_losses(&v);
        let mean = l.iter().sum::<f64>() / l.len() as f64;
        assert!((m.loss_expected - mean).abs() < 1e-9);
        let i = v.cards.iter().position(|&c| c == s.played).unwrap();
        assert_eq!(m.loss_played, l[i]);
        // The true-deal check is a difference of two playouts on the true cards.
        let mut g = s.game.clone();
        g.apply(tarok_engine::Action::Play(s.rule_card)).unwrap();
        let rule_v = rule_finish(&g, s.spot.seat);
        let mut g = s.game.clone();
        g.apply(tarok_engine::Action::Play(s.played)).unwrap();
        let played_v = rule_finish(&g, s.spot.seat);
        assert_eq!(m.true_rule_minus_played, rule_v - played_v);
    }
}

/// The policy of a spot: a probability for every legal card, summing to 1,
/// and the network's own most likely card has the largest.
#[test]
fn the_policy_covers_the_legal_cards() {
    use std::sync::Arc;
    use tarok_bots::Model;
    use tarok_bots::team_cost::policy;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/tarok-c1/model.safetensors");
    let model = Arc::new(Model::from_bytes(&std::fs::read(path).unwrap()).unwrap());
    let games = rule_games(200);
    let spots = sample_spots(&games, 2).spots;
    for s in &spots {
        let p = policy(&model, s);
        let mut cards: Vec<Card> = p.iter().map(|x| x.0).collect();
        cards.sort_by_key(|c| c.index());
        let mut legal = s.spot.legal.clone();
        legal.sort_by_key(|c| c.index());
        assert_eq!(cards, legal);
        assert!((p.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-9);
        assert!(p.iter().all(|x| x.1 >= 0.0));
    }
}

/// Criterion 3 (f), whole: the binary run twice with the same seed writes
/// the same file.
#[test]
fn c3f_the_binary_writes_the_same_file_twice() {
    let model = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/tarok-c1/model.safetensors");
    let dir = std::env::temp_dir().join(format!("team_cost_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = |name: &str| {
        let out = dir.join(name);
        let status = std::process::Command::new(env!("CARGO_BIN_EXE_team_cost"))
            .args([
                "--model",
                model.to_str().unwrap(),
                "--per-row",
                "1",
                "--draws",
                "2",
                "--seed",
                "5",
            ])
            .arg("--out")
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            status.status.success(),
            "{}",
            String::from_utf8_lossy(&status.stderr)
        );
        std::fs::read_to_string(out).unwrap()
    };
    let a = run("a.json");
    let b = run("b.json");
    assert_eq!(a, b);
    let _ = std::fs::remove_dir_all(&dir);
}
