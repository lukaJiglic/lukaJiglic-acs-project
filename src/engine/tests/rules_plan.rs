//! Spec 036 part 2, criteria 11 and 12: the rules plan of the environment.
//! A table's run of 24 deals is its session; its rules are drawn at the
//! start of the run from `(base_seed, table, run)` (reading 1).

use tarok_engine::Game;
use tarok_engine::Rules;
use tarok_engine::encode::observe;
use tarok_engine::rules_plan::{PLAY_TOGGLES, PlanError, RulesPlan, SCORING_TOGGLES};
use tarok_engine::vecenv::{DEALS_PER_RUN, VecEnv, deal_seed, first_dealer};

fn all_toggles() -> Vec<&'static str> {
    SCORING_TOGGLES
        .iter()
        .chain(PLAY_TOGGLES.iter())
        .copied()
        .collect()
}

fn half_plan() -> RulesPlan {
    RulesPlan::new(0.5, 0.5, &all_toggles()).unwrap()
}

#[test]
fn the_default_plan_gives_the_default_every_run() {
    let plan = RulesPlan::DEFAULT;
    assert!(plan.is_default());
    for table in 0..50 {
        for run in 0..20 {
            assert_eq!(plan.draw(7, table, run), Rules::DEFAULT);
        }
    }
    // A plan that draws nothing is the Default too, whatever its shares.
    let empty = RulesPlan::new(0.0, 1.0, &[]).unwrap();
    assert_eq!(empty.draw(7, 3, 4), Rules::DEFAULT);
}

#[test]
fn the_same_seeds_give_the_same_rules() {
    let plan = half_plan();
    let mut differ = 0;
    for table in 0..200 {
        for run in 0..5 {
            assert_eq!(plan.draw(11, table, run), plan.draw(11, table, run));
            if plan.draw(11, table, run) != plan.draw(12, table, run) {
                differ += 1;
            }
        }
    }
    // Another base seed gives other rules in most runs.
    assert!(differ > 500, "{differ}");
}

#[test]
fn the_shares_of_10000_runs_follow_the_plan() {
    let plan = half_plan();
    let runs = 10_000u64;
    let draws: Vec<Rules> = (0..runs)
        .map(|run| plan.draw(5, run % 100, run / 100))
        .collect();
    let share = |hit: &dyn Fn(&Rules) -> bool| {
        draws.iter().filter(|rules| hit(rules)).count() as f64 / runs as f64
    };
    // Exactly the Default: half the runs, plus the drawn runs that happen to
    // equal it (one in 768 × 8 of the half).
    let exact = share(&|rules| *rules == Rules::DEFAULT);
    let planned = 0.5 + 0.5 / (768.0 * 8.0);
    assert!((exact - planned).abs() < 0.01, "Default share {exact}");
    for id in SCORING_TOGGLES {
        let letters = Rules::letters(id).unwrap();
        let default = Rules::DEFAULT.letter(id).unwrap();
        for letter in letters.chars() {
            let got = share(&|rules| rules.letter(id) == Some(letter));
            let uniform = 0.5 / letters.len() as f64;
            let planned = if letter == default {
                0.5 + uniform
            } else {
                uniform
            };
            assert!(
                (got - planned).abs() < 0.01,
                "{id}={letter}: {got} against {planned}"
            );
        }
    }
    for id in PLAY_TOGGLES {
        let default = Rules::DEFAULT.letter(id).unwrap();
        let got = share(&|rules| rules.letter(id) != Some(default));
        assert!((got - 0.25).abs() < 0.01, "{id}: {got}");
    }
    // The switch stays off until spec 037.
    assert!(draws.iter().all(|rules| !rules.extra_contracts));
}

#[test]
fn only_the_listed_toggles_are_drawn() {
    let plan = RulesPlan::new(0.0, 1.0, &["S25", "S40"]).unwrap();
    for run in 0..500 {
        let rules = plan.draw(3, 0, run);
        for id in Rules::TOGGLES {
            if id != "S25" && id != "S40" {
                assert_eq!(rules.letter(id), Rules::DEFAULT.letter(id), "{id}");
            }
        }
        // play_share 1: a listed play toggle always takes its other value.
        assert_eq!(rules.letter("S40"), Some('b'));
    }
    let never = RulesPlan::new(0.0, 0.0, &["S14", "S18", "S40"]).unwrap();
    for run in 0..200 {
        assert_eq!(never.draw(3, 1, run), Rules::DEFAULT);
    }
}

#[test]
fn a_bad_plan_is_refused_with_its_reason() {
    assert_eq!(
        RulesPlan::new(0.5, 0.5, &["S99"]),
        Err(PlanError::Rules(
            tarok_engine::rules::RulesError::UnknownToggle("S99".into())
        ))
    );
    assert_eq!(RulesPlan::new(0.5, 0.5, &["S6"]), Err(PlanError::Switch));
    assert_eq!(
        RulesPlan::new(0.5, 0.5, &["S25", "S25"]),
        Err(PlanError::Twice("S25".into()))
    );
    for share in [-0.1, 1.5, f64::NAN] {
        assert!(matches!(
            RulesPlan::new(share, 0.5, &[]),
            Err(PlanError::Share { .. })
        ));
        assert!(matches!(
            RulesPlan::new(0.5, share, &[]),
            Err(PlanError::Share { .. })
        ));
    }
    assert!(PlanError::Switch.to_string().contains("S6"));
    assert!(PlanError::Twice("S25".into()).to_string().contains("S25"));
}

#[test]
fn the_plan_lists_its_toggles_in_text_order() {
    let plan = RulesPlan::new(0.25, 0.5, &["S40", "S14", "S25"]).unwrap();
    assert_eq!(plan.toggles(), vec!["S14", "S25", "S40"]);
    assert_eq!(plan.default_share(), 0.25);
    assert_eq!(plan.play_share(), 0.5);
    assert!(!plan.is_default());
}

/// Moves every table on by random actions until each has finished `deals`
/// deals or more.
fn play_until(env: &mut VecEnv, deals: u64) {
    let mut step = 0;
    while (0..env.tables()).any(|table| env.position(table).unwrap().2 < deals) {
        env.run_random(50, step).unwrap();
        step += 1;
    }
}

#[test]
fn each_table_plays_its_runs_under_the_drawn_rules() {
    let plan = half_plan();
    let mut env = VecEnv::with_plan(4, 21, 2, plan).unwrap();
    for table in 0..4 {
        assert_eq!(env.rules(table), Some(plan.draw(21, table as u64, 0)));
        assert_eq!(
            env.game(table).unwrap().public().rules(),
            plan.draw(21, table as u64, 0)
        );
    }
    play_until(&mut env, DEALS_PER_RUN as u64 + 1);
    for table in 0..4 {
        let (run, _, _) = env.position(table).unwrap();
        assert!(run >= 1);
        let drawn = plan.draw(21, table as u64, run);
        assert_eq!(env.rules(table), Some(drawn));
        assert_eq!(env.game(table).unwrap().public().rules(), drawn);
    }
}

#[test]
fn a_finished_deal_reports_the_rules_it_was_played_under() {
    let plan = RulesPlan::new(0.0, 1.0, &all_toggles()).unwrap();
    let mut env = VecEnv::with_plan(8, 4, 2, plan).unwrap();
    let mut seen = 0;
    for step in 0..3_000 {
        let before: Vec<Rules> = (0..8).map(|table| env.rules(table).unwrap()).collect();
        env.run_random(1, step).unwrap();
        for (table, finished) in env.finished_rules().into_iter().enumerate() {
            let ended = env.finished_contracts()[table] >= 0;
            assert_eq!(finished.is_some(), ended);
            if let Some(rules) = finished {
                assert_eq!(rules, before[table]);
                seen += 1;
            }
        }
    }
    assert!(seen > 100, "{seen}");
}

#[test]
fn set_state_gives_the_same_rules() {
    let plan = half_plan();
    let mut env = VecEnv::with_plan(6, 31, 2, plan).unwrap();
    play_until(&mut env, DEALS_PER_RUN as u64 + 2);
    env.run_random(7, 99).unwrap();
    let state = env.state();
    assert_eq!(state.plan, plan);
    let mut other = VecEnv::with_plan(6, 31, 1, plan).unwrap();
    other.set_state(&state).unwrap();
    for table in 0..6 {
        assert_eq!(other.rules(table), env.rules(table));
        assert_eq!(
            other.game(table).unwrap().public().rules(),
            env.rules(table).unwrap()
        );
        assert_eq!(other.position(table), env.position(table));
    }
    assert_eq!(other.state(), state);
    // A state of another plan does not fit, and nothing changes.
    let mut default = VecEnv::new(6, 31, 1).unwrap();
    let before = default.state();
    assert!(default.set_state(&state).is_err());
    assert_eq!(default.state(), before);
}

#[test]
fn the_default_plan_deals_the_games_of_before() {
    // Each table's first game is the one the environment dealt before
    // spec 036: `Game::from_seed` of the deal seed and the first dealer,
    // built here without the environment.
    let env = VecEnv::with_plan(16, 77, 2, RulesPlan::DEFAULT).unwrap();
    for table in 0..16u64 {
        let old = Game::from_seed(deal_seed(77, table, 0, 0), first_dealer(table, 0));
        let game = env.game(table as usize).unwrap();
        let seat = old.to_act().unwrap();
        assert_eq!(game.to_act(), Some(seat));
        assert_eq!(observe(game, seat).state, observe(&old, seat).state);
        assert_eq!(game.public().rules(), Rules::DEFAULT);
    }
    // Moved on through a run boundary, every table still plays the Default.
    let mut env = env;
    play_until(&mut env, DEALS_PER_RUN as u64 + 1);
    for table in 0..16 {
        assert_eq!(env.rules(table), Some(Rules::DEFAULT));
    }
}
