//! Spec 033, criterion 7 (E3): the contract, claim and kontra table from
//! self-play. Written from the criterion before the code (D73). Each count
//! is checked against the game's own public record and score.

use std::sync::Arc;

use tarok_bots::arena::{Maker, play_seating};
use tarok_bots::eval_tables::{Side, Table, bonus_target};
use tarok_bots::net::ChoiceRule;
use tarok_bots::{BotKind, Model, NetMaker};
use tarok_engine::{Bonus, EventKind, Target};

const SEED: u64 = 33_700;

fn games_of(m: &dyn Maker, n: u64) -> Vec<tarok_engine::Game> {
    (0..n)
        .map(|d| play_seating(SEED, d, 0, [m, m]).unwrap().game)
        .collect()
}

fn games(n: u64) -> Vec<tarok_engine::Game> {
    games_of(&BotKind::RuleV0, n)
}

/// tarok-c2 says kontra in about one deal in eight; rule-v0 never does.
fn net_games(n: u64) -> Vec<tarok_engine::Game> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/tarok-c2/model.safetensors");
    let bytes = std::fs::read(path).expect("the release");
    let maker = NetMaker {
        model: Arc::new(Model::from_bytes(&bytes).expect("loads")),
        name: "tarok-c2".into(),
        rule: ChoiceRule::LikelyBeforePlay,
    };
    games_of(&maker, n)
}

#[test]
fn c07_contracts_count_every_deal_and_the_declarer_result() {
    let gs = games(600);
    let mut t = Table::default();
    for g in &gs {
        t.add(g);
    }
    assert_eq!(t.deals, 600);
    assert_eq!(t.contracts.values().map(|c| c.deals).sum::<u64>(), 600);
    for (name, row) in &t.contracts {
        let mine: Vec<_> = gs
            .iter()
            .filter(|g| g.public().contract().unwrap().to_string() == *name)
            .collect();
        assert_eq!(row.deals, mine.len() as u64, "{name}");
        if name == "klop" {
            continue;
        }
        let wins = mine
            .iter()
            .filter(|g| g.score().unwrap().declarer_won())
            .count();
        assert_eq!(row.declarer_wins, wins as u64, "{name}");
        let points: i64 = mine
            .iter()
            .map(|g| i64::from(g.score().unwrap().entry(g.public().declarer().unwrap())))
            .sum();
        assert_eq!(row.declarer_points, points, "{name}");
    }
    assert!(t.contracts.len() >= 4, "{:?}", t.contracts.keys());
}

#[test]
fn c07_every_claim_is_counted_once_with_its_side_and_result() {
    let gs = games(3_000);
    let mut t = Table::default();
    let mut announced = 0u64;
    for g in &gs {
        t.add(g);
        announced += g
            .public()
            .events()
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Announce(_)))
            .count() as u64;
    }
    let counted: u64 = t.claims.iter().flatten().map(|c| c.claims).sum();
    assert_eq!(counted, announced);
    assert!(announced > 50, "{announced} claims; the test needs some");
    for row in t.claims.iter().flatten() {
        assert!(row.made + row.failed <= row.claims);
    }
    // A made claim of the declarer's side writes plus for the declarer; a
    // made claim of the opponents writes minus. Checked on one bonus by hand.
    let mut made = [0u64; 2];
    let mut failed = [0u64; 2];
    for g in &gs {
        let p = g.public();
        let Some(seat) = p.announced(Bonus::Trula) else {
            continue;
        };
        let side = usize::from(!g.full().on_declarer_side(seat));
        let part = g.score().unwrap().parts(p.declarer().unwrap()).trula;
        made[side] += u64::from(if side == 0 { part > 0 } else { part < 0 });
        failed[side] += u64::from(if side == 0 { part < 0 } else { part > 0 });
    }
    let trula = bonus_target(Bonus::Trula) as usize - 1;
    assert_eq!(t.claims[trula][Side::Declarer as usize].made, made[0]);
    assert_eq!(t.claims[trula][Side::Opponents as usize].made, made[1]);
    assert_eq!(t.claims[trula][Side::Declarer as usize].failed, failed[0]);
    assert_eq!(t.claims[trula][Side::Opponents as usize].failed, failed[1]);
    assert!(made[0] > 0 && failed[0] > 0 && made[1] + failed[1] > 0);
}

#[test]
fn c07_every_kontra_level_is_counted_and_its_raiser_side_judged() {
    let gs = net_games(600);
    let mut t = Table::default();
    let mut kontras = 0u64;
    let mut game_kontra_won = 0u64;
    let mut game_kontra = 0u64;
    // Level 2 (re) on the game is said by the declarer's side.
    let mut game_re = 0u64;
    let mut game_re_won = 0u64;
    for g in &gs {
        t.add(g);
        // Every kontra, less those on a bonus a valat wiped out (its part
        // is 0): the table leaves those out.
        let score = g.score().unwrap();
        let parts = g.public().declarer().map(|d| *score.parts(d));
        kontras += g
            .public()
            .events()
            .iter()
            .filter(|e| match e.kind {
                EventKind::Kontra(target) => {
                    let p = parts.unwrap();
                    let part = match target {
                        Target::Game => 1,
                        Target::Trula => p.trula,
                        Target::Kralji => p.kralji,
                        Target::KraljUltimo => p.kralj_ultimo,
                        // S41 b: the announcer's own line (spec 041).
                        Target::PagatUltimo => {
                            let by = g.public().announced(Bonus::PagatUltimo);
                            score.parts(by.unwrap()).pagat_ultimo
                        }
                        Target::Valat => p.valat,
                    };
                    part != 0
                }
                _ => false,
            })
            .count() as u64;
        // Level 1 on the game is said by the opponents: it succeeds when the
        // declarer loses.
        if g.public().kontra_level(Target::Game) >= 1 {
            game_kontra += 1;
            game_kontra_won += u64::from(!g.score().unwrap().declarer_won());
        }
        if g.public().kontra_level(Target::Game) >= 2 {
            game_re += 1;
            game_re_won += u64::from(g.score().unwrap().declarer_won());
        }
    }
    let counted: u64 = t.kontras.iter().flatten().map(|k| k.count).sum();
    assert_eq!(counted, kontras);
    assert!(game_kontra > 10, "{game_kontra} kontras on the game");
    assert_eq!(t.kontras[0][0].count, game_kontra);
    assert_eq!(t.kontras[0][0].won, game_kontra_won);
    assert!(game_re > 0, "no re on the game in the sample");
    assert_eq!(t.kontras[0][1].count, game_re);
    assert_eq!(t.kontras[0][1].won, game_re_won);
}

#[test]
fn c07_the_json_holds_rates_and_shares() {
    let gs = games(200);
    let mut t = Table::default();
    for g in &gs {
        t.add(g);
    }
    let v = t.to_json("rule-v0", SEED);
    assert_eq!(v["bot"], "rule-v0");
    assert_eq!(v["seed"], SEED);
    assert_eq!(v["deals"], 200);
    assert!(v["engine_version"].is_string());
    assert!(v["normal_deals"].as_u64().unwrap() > 100);
    for c in v["contracts"].as_array().unwrap() {
        let klop = c["contract"] == "klop";
        assert!(c["contract"].is_string() && c["deals"].as_u64().unwrap() > 0);
        assert!(c["share"].as_f64().unwrap() > 0.0);
        for key in ["declarer_win_rate", "declarer_mean_points"] {
            assert_eq!(c[key].is_null(), klop, "{key} of {}", c["contract"]);
        }
    }
    for c in v["claims"].as_array().unwrap() {
        for key in [
            "bonus",
            "side",
            "claims",
            "rate_per_deal",
            "rate_per_normal_deal",
            "made",
            "failed",
        ] {
            assert!(!c[key].is_null(), "{key}");
        }
    }
    assert!(v["claims"].as_array().unwrap().len() == 10);
    assert!(v["kontras"].as_array().unwrap().len() == 24);
}
