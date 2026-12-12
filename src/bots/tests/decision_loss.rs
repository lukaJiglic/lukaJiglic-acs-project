//! Spec 033, criteria 5 and 6 (E2, reading 2, D256): the loss of a
//! decision. Written from the criteria. The finisher here is `rule-v0` in
//! all seats (fast); the binary uses the model.
//!
//! Planted fault of criterion 19: "the loss taken against the worst
//! action" fails `c05_the_loss_is_the_best_mean_minus_the_chosen_mean`.
//! A standard error not clustered by deal fails
//! `c06_a_kind_gives_its_interval_shares_and_ten_worst`.

use std::sync::Arc;

use tarok_bots::arena::play_seating;
use tarok_bots::decision_loss::{
    Kind, Position, PositionLoss, Values, candidates, cross_fit_loss, decisions, kind_block, loss,
    mean_se, measure, model_choice, paired_se, sample_positions,
};
use tarok_bots::redraw::Redrawer;
use tarok_bots::team_cost::playout_value;
use tarok_bots::{Bot, BotKind, Model, RuleBot};
use tarok_engine::{Action, Game, Seat};

fn rule_games(seed: u64, n: u64) -> Vec<(u64, Game)> {
    (0..n)
        .map(|d| {
            let p = play_seating(seed, d, 0, [&BotKind::RuleV0, &BotKind::RuleV0]).unwrap();
            (d, p.game)
        })
        .collect()
}

fn rule_finish(g: &Game, seat: Seat) -> f64 {
    playout_value(g, seat, &mut |_| Box::new(RuleBot::new()))
}

/// Criterion 5: a fixed set of positions per kind, from self-play with a
/// fixed seed; each a decision with more than one legal action, one per
/// deal and kind.
#[test]
fn c05_the_positions_cover_the_six_kinds_and_are_fixed_by_the_seed() {
    let games = rule_games(33_200, 400);
    let a = sample_positions(&games, 40, 7);
    let b = sample_positions(&games, 40, 7);
    let c = sample_positions(&games, 40, 8);
    let key = |p: &Position| (p.kind, p.deal, p.step);
    assert_eq!(
        a.iter().map(key).collect::<Vec<_>>(),
        b.iter().map(key).collect::<Vec<_>>()
    );
    assert_ne!(
        a.iter().map(key).collect::<Vec<_>>(),
        c.iter().map(key).collect::<Vec<_>>()
    );
    for kind in Kind::ALL {
        let of: Vec<&Position> = a.iter().filter(|p| p.kind == kind).collect();
        assert_eq!(of.len(), 40, "{}", kind.name());
        let mut deals: Vec<u64> = of.iter().map(|p| p.deal).collect();
        deals.dedup();
        assert_eq!(deals.len(), 40, "one per deal: {}", kind.name());
        for p in of {
            assert!(p.game.legal_actions().len() > 1);
            assert_eq!(p.game.to_act(), Some(p.seat));
            assert_eq!(Kind::of(p.game.phase()), Some(kind));
            // The position is the true game before its step-th action.
            let all = decisions(p.deal, &games[p.deal as usize].1);
            let same = all.iter().find(|q| q.step == p.step).unwrap();
            assert_eq!(same.game.public().events(), p.game.public().events());
        }
    }
}

fn values(rows: &[&[f64]]) -> Values {
    Values {
        actions: (0..rows.len())
            .map(|i| Action::Play(tarok_engine::Card::all().nth(i).unwrap()))
            .collect(),
        values: rows.iter().map(|r| r.to_vec()).collect(),
    }
}

/// Reading 2: the loss is the best mean minus the chosen mean, never
/// below zero, zero when the chosen action is the best.
#[test]
fn c05_the_loss_is_the_best_mean_minus_the_chosen_mean() {
    let v = values(&[&[1.0, 3.0], &[5.0, 5.0], &[0.0, -2.0]]);
    assert_eq!(loss(&v, 0), (3.0, 1));
    assert_eq!(loss(&v, 1), (0.0, 1));
    assert_eq!(loss(&v, 2), (6.0, 1));
    // A tie goes to the first best; the loss is zero for either.
    let t = values(&[&[2.0, 2.0], &[3.0, 1.0]]);
    assert_eq!(loss(&t, 1), (0.0, 0));
}

/// The cross-fitted loss: the best picked on one half, measured on the
/// other, both ways, averaged.
#[test]
fn c05_the_cross_fitted_loss_picks_on_one_half_and_measures_on_the_other() {
    // Half A (draws 0, 1): action 1 best (5 vs 1). Half B (2, 3): action 0
    // best (4 vs 0). Chosen 0: fold 1 picks 1, measures on B: 0 - 4 = -4;
    // fold 2 picks 0, measures on A: 1 - 1 = 0. Mean -2.
    let v = values(&[&[1.0, 1.0, 4.0, 4.0], &[5.0, 5.0, 0.0, 0.0]]);
    assert_eq!(cross_fit_loss(&v, 0), -2.0);
    assert_eq!(cross_fit_loss(&v, 1), -2.0);
    // A clear best: cross-fitted equals in-sample.
    let w = values(&[&[1.0, 1.0, 1.0, 1.0], &[4.0, 4.0, 4.0, 4.0]]);
    assert_eq!(cross_fit_loss(&w, 0), 3.0);
    assert_eq!(paired_se(&w, 1, 0), 0.0);
}

/// D256: at most `cap` actions; the chosen one first, then by the policy.
#[test]
fn c05_the_candidates_are_the_chosen_and_the_most_likely() {
    let a = |i: usize| Action::Play(tarok_engine::Card::all().nth(i).unwrap());
    let policy = vec![(a(3), 0.5), (a(1), 0.3), (a(0), 0.15), (a(2), 0.05)];
    assert_eq!(candidates(a(0), &policy, 3), vec![a(0), a(3), a(1)]);
    assert_eq!(candidates(a(3), &policy, 8), vec![a(3), a(1), a(0), a(2)]);
    assert_eq!(candidates(a(2), &policy, 1), vec![a(2)]);
}

/// Criterion 5 with reading 2: on real positions of every kind, each value
/// is a `rule-v0` playout of the action on a redraw of the seat's hidden
/// cards, the same redraws for every action; the loss and its best follow
/// from the means; the same stream gives the same numbers.
#[test]
fn c05_the_values_are_playouts_on_shared_redraws() {
    let games = rule_games(33_201, 120);
    let positions = sample_positions(&games, 6, 3);
    assert_eq!(positions.len(), 36);
    for (i, p) in positions.iter().enumerate() {
        let legal: Vec<Action> = p.game.legal_actions().iter().collect();
        let chosen = legal[i % legal.len()];
        let mut actions = vec![chosen];
        actions.extend(legal.iter().copied().filter(|&a| a != chosen).take(3));
        let stream = 1_000 + i as u64;
        let m = measure(p, chosen, &actions, 6, stream, &rule_finish).expect("draws");
        let again = measure(p, chosen, &actions, 6, stream, &rule_finish).unwrap();
        assert_eq!(m, again);
        assert_eq!(m.draws, 6);
        assert_eq!(m.chosen, chosen);
        let top = m.means.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        assert!((m.loss - (top - m.means[0])).abs() < 1e-9);
        assert!(m.loss >= 0.0 && m.noise >= 0.0);
        assert_eq!(
            m.means[m.actions.iter().position(|&a| a == m.best).unwrap()],
            top
        );
        // The first value of each action, by the referee's own redraw and
        // playout (the stream of the first try).
        let mut r = Redrawer::new(&p.game, p.seat);
        let mut tries = 0u64;
        let first = loop {
            let mix = |z: u64| {
                let mut z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                z ^ (z >> 31)
            };
            if let Ok(d) = r.draw(mix(stream ^ mix(tries))) {
                break d;
            }
            tries += 1;
        };
        for (a, &action) in actions.iter().enumerate() {
            let mut g = first.game.clone();
            g.apply(action).unwrap();
            let v = rule_finish(&g, p.seat);
            let means_of_one = measure(p, chosen, &actions, 1, stream, &rule_finish).unwrap();
            assert_eq!(means_of_one.means[a], v, "position {i}, {action:?}");
        }
    }
}

/// The model's choice is its most likely legal action, and the policy is
/// sorted with that action first (tarok-c2, the release file).
#[test]
fn c05_the_chosen_action_is_the_models_most_likely() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/tarok-c2/model.safetensors"
    );
    let model = Arc::new(Model::from_bytes(&std::fs::read(path).unwrap()).unwrap());
    let games = rule_games(33_202, 30);
    for p in sample_positions(&games, 3, 5) {
        let (chosen, policy) = model_choice(&model, &p);
        assert!(p.game.legal_actions().contains(chosen));
        assert_eq!(policy.len() as u32, p.game.legal_actions().len());
        assert_eq!(policy[0].0, chosen, "{:?}", p.kind);
        let total: f64 = policy.iter().map(|x| x.1).sum();
        assert!((total - 1.0).abs() < 1e-6);
        let mut bot = tarok_bots::NetBot::with_rule(
            Arc::clone(&model),
            tarok_bots::Key {
                seed: 9,
                deal: 9,
                seat: 0,
                letter: tarok_bots::Letter::B,
            },
            tarok_bots::net::ChoiceRule::LikelyEverywhere,
        );
        let g = &p.game;
        let view = tarok_bots::BotView::new(g.public(), g.private(p.seat), g.legal_actions());
        assert_eq!(bot.act(&view).action, chosen);
    }
}

/// Criterion 6: per kind the count, the mean loss with its interval
/// (standard error clustered by deal), the share over 5 points, and the
/// ten worst positions, worst first.
#[test]
fn c06_a_kind_gives_its_interval_shares_and_ten_worst() {
    // Two deals, two positions each: residuals -3, -1 and +1, +3 sum to
    // -4 and +4 per deal; SE = sqrt(2 / 1 * 32) / 4 = 2.
    let (m, se) = mean_se(&[(1, 1.0), (1, 3.0), (2, 5.0), (2, 7.0)]);
    assert_eq!((m, se), (4.0, 2.0));
    // One position per deal: the plain standard error, sqrt(20 / 3) / 2.
    let (_, plain) = mean_se(&[(1, 1.0), (2, 3.0), (3, 5.0), (4, 7.0)]);
    assert!((plain - (20.0f64 / 3.0).sqrt() / 2.0).abs() < 1e-12);
    // One deal: no interval.
    assert!(mean_se(&[(1, 1.0), (1, 2.0)]).1.is_nan());

    let a = |i: usize| Action::Play(tarok_engine::Card::all().nth(i).unwrap());
    let row = |deal: u64, l: f64, best: usize| PositionLoss {
        kind: Kind::Card,
        deal,
        step: 40,
        seat: Seat::new(1).unwrap(),
        legal: 3,
        chosen: a(0),
        best: a(best),
        actions: vec![a(0), a(1)],
        means: vec![0.0, l],
        draws: 16,
        loss: l,
        loss_cross: l - 2.0,
        noise: 1.0,
    };
    let rows: Vec<PositionLoss> = (0..12u64)
        .map(|i| row(i / 2, i as f64, if i == 0 { 0 } else { 1 }))
        .collect();
    let refs: Vec<&PositionLoss> = rows.iter().collect();
    let b = kind_block(Kind::Card, &refs);
    assert_eq!(b["positions"], 12);
    assert_eq!(b["loss"]["n"], 12);
    assert_eq!(b["loss"]["mean"], 5.5);
    let pairs: Vec<(u64, f64)> = rows.iter().map(|r| (r.deal, r.loss)).collect();
    assert_eq!(b["loss"]["se"], mean_se(&pairs).1);
    let se = mean_se(&pairs).1;
    assert_eq!(b["loss"]["low"], 5.5 - 1.96 * se);
    assert_eq!(b["loss"]["high"], 5.5 + 1.96 * se);
    // Losses 6 to 11 are over 5; cross-fitted (l - 2) 8 to 11.
    assert_eq!(b["share_over_5"], 0.5);
    assert_eq!(b["share_over_5_cross_fitted"], 4.0 / 12.0);
    assert_eq!(b["share_chosen_is_best"], 1.0 / 12.0);
    let worst = b["worst_ten"].as_array().unwrap();
    assert_eq!(worst.len(), 10);
    assert_eq!(worst[0]["loss"], 11.0);
    assert_eq!(worst[0]["chosen"], format!("{:?}", a(0)));
    assert_eq!(worst[0]["best"], format!("{:?}", a(1)));
    assert_eq!(worst[0]["deal"], 5);
    assert_eq!(worst[9]["loss"], 2.0);
}
