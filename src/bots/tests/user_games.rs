//! Spec 033, criterion 11 (E5): `user_games` reads the app's export of
//! kept records and gives E2's loss for every move of the agent's seats,
//! and the user's own moves as a second table. Written from the criterion:
//! the file is read as the app writes it (the sessions, each with its
//! snapshot, each snapshot with the records of its finished deals); every
//! decision with a choice is one move, the user's seat (seat 0, the app's
//! `USER`) apart from the bot seats, and the agent is the bot seats of the
//! level "net" only; a move's chosen action is the
//! recorded one; its loss is E2's loss of that action; a record that does
//! not replay is named and left out; a file that is not an export is
//! refused.

use std::sync::Arc;

use serde_json::{Value, json};
use tarok_bots::decision_loss::{self, Kind, decisions};
use tarok_bots::user_games::{self, USER};
use tarok_bots::{BotKind, Model};
use tarok_engine::record::Record;
use tarok_engine::{Deal, Game, Seat};

/// A finished deal dealt from `seed`, played by `rule-v0` in all seats.
fn rule_deal(seed: u64, dealer: Seat) -> Game {
    let mut g = Game::new(&Deal::from_seed(seed), dealer);
    let mut bots: Vec<_> = (0..4)
        .map(|s| {
            BotKind::RuleV0.make(tarok_bots::Key {
                seed,
                deal: 0,
                seat: s,
                letter: tarok_bots::Letter::A,
            })
        })
        .collect();
    while let Some(seat) = g.to_act() {
        let view = tarok_bots::BotView::new(g.public(), g.private(seat), g.legal_actions());
        let a = bots[seat.index()].act(&view).action;
        g.apply(a).unwrap();
    }
    g
}

/// The app's snapshot of a session whose finished deals are `games`
/// (`engine-wasm/src/session.rs`, `Snapshot`).
fn snapshot(seed: &str, level: &str, games: &[(u64, Game)]) -> String {
    let rows: Vec<Value> = games
        .iter()
        .enumerate()
        .map(|(i, (s, g))| {
            json!({
                "deal": i + 1,
                "entries": [0, 0, 0, 0],
                "radelciAfter": [0, 0, 0, 0],
                "contract": null,
                "declarer": null,
                "record": Record::of_game(*s, g).unwrap().to_json(),
            })
        })
        .collect();
    json!({
        "snapshot_version": 1,
        "engine_version": tarok_engine::VERSION,
        "seed": seed,
        "level": level,
        "rows": rows,
        "current": {"deal": games.len() + 1, "dealer": 0, "radelci": [0, 0, 0, 0], "actions": [3, 4]},
        "ended": null,
    })
    .to_string()
}

/// A snapshot of the level "net", version 3: the model and the
/// temperature (`session.rs`).
fn net_snapshot(seed: &str, games: &[(u64, Game)]) -> String {
    let mut v: Value = serde_json::from_str(&snapshot(seed, "net", games)).unwrap();
    v["snapshot_version"] = json!(3);
    v["model"] = json!({"name": "tarok-c1", "sha256": "ab"});
    v["temperature"] = json!(150);
    v.to_string()
}

/// The app's export (`src/app/src/lib/records.ts`): the kept sessions as
/// they are stored.
fn export(sessions: &[(&str, &str, String)]) -> String {
    let list: Vec<Value> = sessions
        .iter()
        .map(|(id, level, snap)| {
            json!({
                "id": id,
                "status": "finished",
                "engineVersion": tarok_engine::VERSION,
                "level": level,
                "snapshot": snap,
                "deal": 1,
                "score": 0,
                "savedAt": 0,
            })
        })
        .collect();
    json!({
        "format": user_games::FORMAT,
        "formatVersion": 1,
        "appVersion": "test",
        "engineVersion": tarok_engine::VERSION,
        "exportedAt": "2026-12-12T12:00:00.000Z",
        "sessions": list,
    })
    .to_string()
}

fn two_sessions() -> (String, Vec<Game>) {
    let a: Vec<(u64, Game)> = (0..3)
        .map(|i| (100 + i, rule_deal(100 + i, Seat::ALL[i as usize])))
        .collect();
    let b: Vec<(u64, Game)> = vec![(200, rule_deal(200, Seat::ALL[2]))];
    let text = export(&[
        ("11", "rules", snapshot("11", "rules", &a)),
        ("12", "random", snapshot("12", "random", &b)),
    ]);
    let games = a.into_iter().chain(b).map(|(_, g)| g).collect();
    (text, games)
}

#[test]
fn c11_it_reads_the_apps_export_with_every_finished_deal() {
    let (text, games) = two_sessions();
    let read = user_games::read_export(&text).unwrap();
    assert_eq!(read.sessions, 2);
    assert_eq!(read.deals.len(), 4);
    assert!(read.skipped.is_empty(), "{:?}", read.skipped);
    for (d, g) in read.deals.iter().zip(&games) {
        assert_eq!(&d.game, g);
    }
    assert_eq!(read.deals[0].session, "11");
    assert_eq!(read.deals[3].level, "random");
    assert_eq!(
        read.deals.iter().map(|d| d.deal).collect::<Vec<_>>(),
        [1, 2, 3, 1]
    );
    // Every deal has its own id, for the draws and the clustering.
    let mut ids: Vec<u64> = read.deals.iter().map(|d| d.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 4);
    // The unfinished current deal has no record and is counted.
    assert_eq!(read.unfinished, 2);
    assert_eq!(read.deals[0].model, None);
    assert_eq!(read.deals[0].engine_version, tarok_engine::VERSION);
}

#[test]
fn c11_a_net_session_names_its_model_and_its_bots_are_the_agent() {
    let b = vec![(500, rule_deal(500, Seat::ALL[3]))];
    let read = user_games::read_export(&export(&[("51", "net", net_snapshot("51", &b))])).unwrap();
    assert_eq!(read.deals[0].model.as_deref(), Some("tarok-c1"));
    assert_eq!(read.deals[0].temperature, Some(150));
    let moves = user_games::moves(&read.deals);
    assert!(moves.iter().any(|m| m.player() == "agent"));
    assert!(moves.iter().all(|m| (m.player() == "user") == m.user));
    assert!(moves.iter().all(|m| m.user || m.player() == "agent"));
}

#[test]
fn c11_every_move_is_the_users_or_the_agents_with_its_recorded_action() {
    assert_eq!(USER, Seat::ALL[0], "the app's user sits in seat 0");
    let (text, _) = two_sessions();
    let read = user_games::read_export(&text).unwrap();
    let moves = user_games::moves(&read.deals);
    let mut expected = 0;
    for d in &read.deals {
        let positions = decisions(d.id, &d.game);
        expected += positions.len();
        let actions: Vec<_> = d.game.full().actions().collect();
        for p in positions {
            let m = moves
                .iter()
                .find(|m| m.position.deal == d.id && m.position.step == p.step)
                .expect("each decision is a move");
            assert_eq!(m.chosen, actions[p.step], "the recorded action");
            assert_eq!(m.user, p.seat == USER, "deal {} step {}", d.id, p.step);
            assert_eq!(m.level, d.level);
            let player = match (m.user, d.level.as_str()) {
                (true, _) => "user",
                (false, "rules") => "rules bots",
                (false, "random") => "random bots",
                _ => unreachable!(),
            };
            assert_eq!(m.player(), player);
            assert_eq!(m.position.seat, p.seat);
        }
    }
    assert_eq!(moves.len(), expected);
    let users = moves.iter().filter(|m| m.user).count();
    assert!(users > 0 && users < moves.len());
    let kinds: std::collections::BTreeSet<Kind> = moves.iter().map(|m| m.position.kind).collect();
    assert!(kinds.contains(&Kind::Card) && kinds.contains(&Kind::Bid));
}

#[test]
fn c11_a_record_that_does_not_replay_is_named_and_left_out() {
    let a: Vec<(u64, Game)> = (0..2)
        .map(|i| (300 + i, rule_deal(300 + i, Seat::ALL[0])))
        .collect();
    let snap = snapshot("21", "rules", &a);
    // The second record's seed changed: its actions do not fit that deal.
    let mut v: Value = serde_json::from_str(&snap).unwrap();
    let rec = v["rows"][1]["record"]
        .as_str()
        .unwrap()
        .replace("\"seed\":\"301\"", "\"seed\":\"999\"");
    v["rows"][1]["record"] = Value::String(rec);
    let text = export(&[("21", "rules", v.to_string())]);
    let read = user_games::read_export(&text).unwrap();
    assert_eq!(read.deals.len(), 1);
    assert_eq!(read.skipped.len(), 1);
    assert!(
        read.skipped[0].contains("21") && read.skipped[0].contains("deal 2"),
        "{:?}",
        read.skipped
    );
}

#[test]
fn c11_a_file_that_is_not_an_export_is_refused() {
    for text in ["", "[]", "{}", r#"{"format": "other", "sessions": []}"#] {
        assert!(user_games::read_export(text).is_err(), "{text:?}");
    }
    let bad_snapshot = export(&[("31", "rules", "not json".into())]);
    let read = user_games::read_export(&bad_snapshot).unwrap();
    assert_eq!(read.deals.len(), 0);
    assert_eq!(read.skipped.len(), 1);
}

/// The loss of a move is E2's loss (`decision_loss::measure`) of the
/// recorded action, among it and the model's most likely others.
#[test]
fn c11_the_loss_of_a_move_is_e2s_loss_of_the_recorded_action() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/tarok-c2/model.safetensors"
    );
    let model = Arc::new(Model::from_bytes(&std::fs::read(path).unwrap()).unwrap());
    let (text, _) = two_sessions();
    let read = user_games::read_export(&text).unwrap();
    let moves = user_games::moves(&read.deals);
    // A cheap finisher keeps the test short: rule-v0 in all seats.
    let finish = |g: &Game, s: Seat| tarok_bots::search::rule_playout(g, s);
    let mut checked = 0;
    let mut not_model = 0;
    for (i, m) in moves.iter().enumerate().step_by(7).take(12) {
        let stream = 5_000 + i as u64;
        let got = user_games::measure_move(&model, m, 4, 3, stream, &finish).unwrap();
        let (model_choice, policy) = decision_loss::model_choice(&model, &m.position);
        let actions = decision_loss::candidates(m.chosen, &policy, 3);
        let want =
            decision_loss::measure(&m.position, m.chosen, &actions, 4, stream, &finish).unwrap();
        assert_eq!(got, want, "move {i}");
        assert_eq!(got.chosen, m.chosen);
        assert_eq!(got.actions[0], m.chosen);
        assert!(got.loss >= 0.0);
        not_model += usize::from(model_choice != m.chosen);
        checked += 1;
    }
    assert_eq!(checked, 12);
    // rule-v0 played these deals, so some recorded actions are not the model's.
    assert!(not_model > 0);
}

/// The binary writes the two tables: the agent's moves and the user's.
#[test]
fn c11_the_binary_writes_the_agents_table_and_the_users() {
    let dir = std::env::temp_dir().join(format!("user-games-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = vec![(400, rule_deal(400, Seat::ALL[1]))];
    let b = vec![(401, rule_deal(401, Seat::ALL[2]))];
    let input = dir.join("zapisi.json");
    std::fs::write(
        &input,
        export(&[
            ("41", "rules", snapshot("41", "rules", &a)),
            ("42", "net", net_snapshot("42", &b)),
        ]),
    )
    .unwrap();
    let out = dir.join("out.json");
    let model = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/tarok-c2/model.safetensors"
    );
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_user_games"))
        .args([
            "--model", model, "--label", "tarok-c2", "--draws", "2", "--cap", "2", "--seed", "7",
        ])
        .arg("--records")
        .arg(&input)
        .arg("--out")
        .arg(&out)
        .status()
        .unwrap();
    assert!(status.success());
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    let moves = user_games::moves(
        &user_games::read_export(&std::fs::read_to_string(&input).unwrap())
            .unwrap()
            .deals,
    );
    let of = |player: &str| moves.iter().filter(|m| m.player() == player).count() as u64;
    let count = |t: &Value| -> u64 {
        t["kinds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k["positions"].as_u64().unwrap())
            .sum()
    };
    // The agent is the bot seats of the level "net" only.
    assert!(of("agent") > 0 && of("rules bots") > 0);
    assert_eq!(count(&v["agent"]), of("agent"));
    assert_eq!(count(&v["user"]), of("user"));
    assert_eq!(count(&v["other_bots"]["rules bots"]), of("rules bots"));
    assert_eq!(
        count(&v["user_by_level"]["net"]) + count(&v["user_by_level"]["rules"]),
        of("user")
    );
    assert_eq!(v["deals"], 2);
    let models = v["models_in_sessions"].as_array().unwrap();
    assert!(
        models
            .iter()
            .any(|m| m["model"] == "tarok-c1" && m["temperature_hundredths"] == 150)
    );
    assert_eq!(v["deal_ids"].as_array().unwrap().len(), 2);
    assert!(v["seconds"].as_f64().unwrap() > 0.0);
    std::fs::remove_dir_all(&dir).ok();
}
