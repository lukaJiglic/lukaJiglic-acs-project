//! E5: the user's games (spec 033, criterion 11; D258).
//!
//! The app's Settings write "Izvozi zapise iger": one JSON file with the
//! sessions it keeps, each as stored (`src/app/src/lib/records.ts`). A
//! session holds the binding's snapshot as a JSON string; the snapshot's
//! `rows` hold the game record (D59) of each finished deal. This module
//! reads that file, plays every record again, and splits the decisions
//! into the user's moves (seat 0, the app's `USER`) and the bots' (the
//! three other seats). The bots are the agent only at the level "net";
//! at the levels "rules" and "random" they are `rule-v0` and random play,
//! kept apart ([`Move::player`]). The loss of a move is E2's loss
//! ([`decision_loss::measure`]) of the recorded action, among it and the
//! model's most likely other actions.
//!
//! The current deal of a session that is not over has no record: it is
//! counted and left out. A record that does not replay (another engine,
//! a broken file) is named and left out.
//!
//! Like the rest of the evaluation suite, this file reads the whole game:
//! it measures games and plays no seat.

use std::sync::Arc;

use serde_json::Value;
use tarok_engine::record::Record;
use tarok_engine::{Action, Game, Seat};

use crate::decision_loss::{self, Finish, Position, PositionLoss};
use crate::net::Model;

/// The `format` field of the app's export.
pub const FORMAT: &str = "tarok-trener-zapisi-iger";

/// The user's seat in the app (`engine-wasm/src/table.rs`, `USER`).
pub const USER: Seat = Seat::ALL[0];

/// One finished deal of the export.
#[derive(Clone, Debug)]
pub struct UserDeal {
    /// The session's id (its seed, a decimal string).
    pub session: String,
    /// The session's level: random, rules or net.
    pub level: String,
    /// The deal's number in its session, from 1.
    pub deal: u64,
    /// A number of its own in the file, for the draws and the clustering.
    pub id: u64,
    /// The model of the level "net" as the snapshot names it, with its
    /// temperature in card play in hundredths (snapshot versions 2 and 3).
    pub model: Option<String>,
    pub temperature: Option<u64>,
    /// The engine that wrote the record (D135: another version is taken
    /// when it replays).
    pub engine_version: String,
    pub game: Game,
}

/// What the export holds.
#[derive(Clone, Debug)]
pub struct Read {
    pub sessions: usize,
    pub deals: Vec<UserDeal>,
    /// Sessions whose current deal is not over: no record.
    pub unfinished: usize,
    /// A line for each record or snapshot that could not be used.
    pub skipped: Vec<String>,
}

/// Reads the app's export. A text that is not an export is an error; a
/// session or record that cannot be used is named in `skipped`.
pub fn read_export(text: &str) -> Result<Read, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(format!(
            "not an export of the app: the field format is not \"{FORMAT}\""
        ));
    }
    let sessions = v
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or("the export has no list of sessions")?;
    let mut read = Read {
        sessions: sessions.len(),
        deals: Vec::new(),
        unfinished: 0,
        skipped: Vec::new(),
    };
    for (k, s) in sessions.iter().enumerate() {
        let id = s
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("?")
            .to_string();
        let snapshot: Value = match s
            .get("snapshot")
            .and_then(Value::as_str)
            .map(serde_json::from_str)
        {
            Some(Ok(snap)) => snap,
            _ => {
                read.skipped
                    .push(format!("session {id}: the snapshot cannot be read"));
                continue;
            }
        };
        let model = snapshot
            .pointer("/model/name")
            .and_then(Value::as_str)
            .map(str::to_string);
        let temperature = match (snapshot.get("temperature").and_then(Value::as_u64), &model) {
            (Some(t), _) => Some(t),
            // Version 2 of the level "net" played at T = 1 (session.rs).
            (None, Some(_)) => Some(100),
            (None, None) => None,
        };
        let level = snapshot
            .get("level")
            .and_then(Value::as_str)
            .unwrap_or("?")
            .to_string();
        let rows = snapshot
            .get("rows")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let current = snapshot
            .pointer("/current/deal")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let ended = snapshot.get("ended").is_some_and(|e| !e.is_null());
        if !ended
            && !rows
                .iter()
                .any(|r| r.get("deal").and_then(Value::as_u64) == Some(current))
        {
            read.unfinished += 1;
        }
        for r in rows {
            let deal = r.get("deal").and_then(Value::as_u64).unwrap_or(0);
            let game = r
                .get("record")
                .and_then(Value::as_str)
                .ok_or_else(|| "no record".to_string())
                .and_then(|text| Record::from_json(text).map_err(|e| e.to_string()))
                .and_then(|rec| {
                    let g = rec.replay().map_err(|e| e.to_string())?;
                    Ok((rec.engine_version, g))
                });
            match game {
                Ok((engine_version, game)) => read.deals.push(UserDeal {
                    session: id.clone(),
                    level: level.clone(),
                    deal,
                    id: ((k as u64) << 20) | deal,
                    model: model.clone(),
                    temperature,
                    engine_version,
                    game,
                }),
                Err(e) => read.skipped.push(format!("session {id}, deal {deal}: {e}")),
            }
        }
    }
    Ok(read)
}

/// One decision with a choice in a user's deal.
#[derive(Clone, Debug)]
pub struct Move {
    pub position: Position,
    /// The recorded action.
    pub chosen: Action,
    /// The user's move (seat 0), else a bot's.
    pub user: bool,
    /// The session's level: random, rules or net.
    pub level: String,
}

impl Move {
    /// Who made the move: "user", "agent" (a bot seat at the level
    /// "net"), else "<level> bots".
    pub fn player(&self) -> String {
        match (self.user, self.level.as_str()) {
            (true, _) => "user".into(),
            (false, "net") => "agent".into(),
            (false, level) => format!("{level} bots"),
        }
    }
}

/// Every decision with more than one legal action, in deal order.
pub fn moves(deals: &[UserDeal]) -> Vec<Move> {
    let mut out = Vec::new();
    for d in deals {
        let actions: Vec<Action> = d.game.full().actions().collect();
        for position in decision_loss::decisions(d.id, &d.game) {
            out.push(Move {
                chosen: actions[position.step],
                user: position.seat == USER,
                level: d.level.clone(),
                position,
            });
        }
    }
    out
}

/// E2's loss of a move: the recorded action and the model's most likely
/// others, at most `cap`, on `draws` redraws, finished by `finish`.
pub fn measure_move(
    model: &Arc<Model>,
    m: &Move,
    draws: usize,
    cap: usize,
    stream: u64,
    finish: &Finish<'_>,
) -> Option<PositionLoss> {
    let (_, policy) = decision_loss::model_choice(model, &m.position);
    let actions = decision_loss::candidates(m.chosen, &policy, cap);
    decision_loss::measure(&m.position, m.chosen, &actions, draws, stream, finish)
}
