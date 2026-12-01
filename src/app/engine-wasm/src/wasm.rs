//! The wasm-bindgen layer: what the app's worker and the Node parity test
//! call. Views, results and snapshots cross as JSON strings; actions as
//! slots; seeds as BigInt. Errors become JavaScript `Error`s.

use serde::Serialize;
use tarok_engine::{Action, Deal, Game, Phase, Seat};
use wasm_bindgen::prelude::*;

use crate::session::{Session, Snapshot};
use crate::table::{Level, Table};

fn err(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("serialises")
}

/// A whole number in `0..=max` from JavaScript. A number the boundary
/// would cut down (65536 to slot 0, 258 to seat 2) is refused instead.
fn whole(x: f64, max: u32, what: &str) -> Result<u32, JsError> {
    if x.is_finite() && x.fract() == 0.0 && x >= 0.0 && x <= f64::from(max) {
        Ok(x as u32)
    } else {
        Err(err(format!("illegal {what} {x}")))
    }
}

fn slot(x: f64) -> Result<u16, JsError> {
    Ok(whole(x, u32::from(u16::MAX), "slot")? as u16)
}

fn seat(x: f64) -> Result<Seat, JsError> {
    Ok(Seat::ALL[whole(x, 3, "seat")? as usize])
}

fn level(name: &str) -> Result<Level, JsError> {
    Level::from_name(name).ok_or_else(|| err(format!("no level {name}")))
}

fn radelci(values: &[u8]) -> Result<[u8; 4], JsError> {
    values.try_into().map_err(|_| err("four radelci"))
}

/// The version of the engine crate in this module.
#[wasm_bindgen(js_name = engineVersion)]
pub fn engine_version() -> String {
    tarok_engine::VERSION.to_string()
}

/// The version of this binding crate.
#[wasm_bindgen(js_name = bindingVersion)]
pub fn binding_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// A session with one table (criteria 2 and 10).
#[wasm_bindgen(js_name = Session)]
pub struct WasmSession {
    inner: Session,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionInfo<'a> {
    seed: String,
    level: &'static str,
    deal: u64,
    dealer: u8,
    totals: [i32; 4],
    radelci: [u8; 4],
    rows: Vec<RowInfo<'a>>,
    ended: Option<crate::session::Settlement>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RowInfo<'a> {
    deal: u64,
    entries: &'a [i32; 4],
    radelci_after: &'a [u8; 4],
    contract: Option<u8>,
    declarer: Option<u8>,
}

#[wasm_bindgen(js_class = Session)]
impl WasmSession {
    /// A new session from a seed and the level of the three bots.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64, level_name: &str) -> Result<WasmSession, JsError> {
        Ok(WasmSession {
            inner: Session::new(seed, level(level_name)?),
        })
    }

    /// A session from a snapshot; the current deal is replayed.
    pub fn restore(snapshot: &str) -> Result<WasmSession, JsError> {
        let s = Snapshot::from_json(snapshot).map_err(err)?;
        Ok(WasmSession {
            inner: Session::restore(&s).map_err(err)?,
        })
    }

    /// The user's view of the current deal, as JSON.
    pub fn view(&self) -> String {
        self.inner.table().view().to_json()
    }

    /// The user's legal slots; empty when a bot is to act.
    pub fn legal(&self) -> Vec<u16> {
        self.inner.table().legal()
    }

    /// The seat to act, or -1 when the deal is over.
    #[wasm_bindgen(js_name = toAct)]
    pub fn to_act(&self) -> i32 {
        self.inner.table().to_act().map_or(-1, |s| s.index() as i32)
    }

    /// The user's action as a slot. An illegal slot throws and changes nothing.
    pub fn apply(&mut self, slot_in: f64) -> Result<(), JsError> {
        self.inner.apply_user(slot(slot_in)?).map_err(err)
    }

    /// The next bot acts. Returns `{"seat":…,"slot":…}`.
    #[wasm_bindgen(js_name = botStep)]
    pub fn bot_step(&mut self) -> Result<String, JsError> {
        let mv = self.inner.bot_step().map_err(err)?;
        Ok(json(&mv))
    }

    #[wasm_bindgen(js_name = isOver)]
    pub fn is_over(&self) -> bool {
        self.inner.table().is_over()
    }

    /// The result of the finished deal, as JSON; undefined before.
    pub fn result(&self) -> Option<String> {
        self.inner.table().result().map(|r| json(&r))
    }

    /// The session sheet: totals, radelci, the rows. Books a finished deal.
    pub fn info(&mut self) -> String {
        self.inner.book();
        let s = &self.inner;
        json(&SessionInfo {
            seed: s.seed().to_string(),
            level: s.level().name(),
            deal: s.deal_number(),
            dealer: s.table().dealer().index() as u8,
            totals: s.totals(),
            radelci: s.radelci(),
            rows: s
                .rows()
                .iter()
                .map(|r| RowInfo {
                    deal: r.deal,
                    entries: &r.entries,
                    radelci_after: &r.radelci_after,
                    contract: r.contract,
                    declarer: r.declarer,
                })
                .collect(),
            ended: s.settlement(),
        })
    }

    #[wasm_bindgen(js_name = nextDeal)]
    pub fn next_deal(&mut self) -> Result<(), JsError> {
        self.inner.next_deal().map_err(err)
    }

    /// "Končaj sejo": the settlement as JSON.
    pub fn end(&mut self) -> Result<String, JsError> {
        let s = self.inner.end().map_err(err)?;
        Ok(json(&s))
    }

    pub fn snapshot(&self) -> String {
        self.inner.snapshot().to_json()
    }
}

/// One table without a session (criterion 2): from a seed, a dealer, the
/// radelci and the level of each bot seat. Used by the parity tests.
#[wasm_bindgen(js_name = Table)]
pub struct WasmTable {
    inner: Table,
}

#[wasm_bindgen(js_class = Table)]
impl WasmTable {
    /// `levels` names the bots of seats 1, 2 and 3.
    #[wasm_bindgen(constructor)]
    pub fn new(
        session_seed: u64,
        deal: u64,
        dealer: f64,
        radelci_in: &[u8],
        levels: Vec<String>,
    ) -> Result<WasmTable, JsError> {
        if levels.len() != 3 {
            return Err(err("three bot levels"));
        }
        let mut l = [None; 4];
        for (i, name) in levels.iter().enumerate() {
            l[i + 1] = Some(level(name)?);
        }
        let inner = Table::try_new(session_seed, deal, seat(dealer)?, radelci(radelci_in)?, l)
            .map_err(err)?;
        Ok(WasmTable { inner })
    }

    pub fn view(&self) -> String {
        self.inner.view().to_json()
    }

    pub fn legal(&self) -> Vec<u16> {
        self.inner.legal()
    }

    #[wasm_bindgen(js_name = toAct)]
    pub fn to_act(&self) -> i32 {
        self.inner.to_act().map_or(-1, |s| s.index() as i32)
    }

    pub fn apply(&mut self, slot_in: f64) -> Result<(), JsError> {
        self.inner.apply_user(slot(slot_in)?).map_err(err)
    }

    #[wasm_bindgen(js_name = botStep)]
    pub fn bot_step(&mut self) -> Result<String, JsError> {
        Ok(json(&self.inner.bot_step().map_err(err)?))
    }

    #[wasm_bindgen(js_name = isOver)]
    pub fn is_over(&self) -> bool {
        self.inner.is_over()
    }

    pub fn actions(&self) -> Vec<u16> {
        self.inner.actions()
    }

    pub fn result(&self) -> Option<String> {
        self.inner.result().map(|r| json(&r))
    }
}

/// The bare engine, every seat driven from outside: the parity test of
/// the rules (criterion 8). The page never uses it; like the snapshot
/// (reading 4), it is built from a seed, so it adds nothing hidden that the
/// stored session does not already hold.
#[wasm_bindgen]
pub struct RawGame {
    game: Game,
}

#[wasm_bindgen]
impl RawGame {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64, dealer: f64, radelci_in: &[u8]) -> Result<RawGame, JsError> {
        Ok(RawGame {
            game: Game::with_radelci(&Deal::from_seed(seed), seat(dealer)?, radelci(radelci_in)?),
        })
    }

    /// The legal slots of the seat to act.
    pub fn legal(&self) -> Vec<u16> {
        self.game
            .legal_actions()
            .iter()
            .map(|a| a.slot() as u16)
            .collect()
    }

    pub fn apply(&mut self, slot_in: f64) -> Result<(), JsError> {
        let slot = slot(slot_in)?;
        let action =
            Action::from_slot(slot as usize).ok_or_else(|| err(format!("illegal slot {slot}")))?;
        self.game.apply(action).map_err(|e| err(format!("{e}")))
    }

    #[wasm_bindgen(js_name = isOver)]
    pub fn is_over(&self) -> bool {
        self.game.phase() == Phase::Over
    }

    /// The phase's name, as in the view.
    pub fn phase(&self) -> String {
        crate::view::phase_name(self.game.phase()).to_string()
    }

    pub fn entries(&self) -> Option<Vec<i32>> {
        self.game.score().map(|s| s.entries().to_vec())
    }

    /// The ten parts of each seat, 40 numbers, seat by seat.
    pub fn parts(&self) -> Option<Vec<i32>> {
        let score = self.game.score()?;
        Some(
            Seat::ALL
                .iter()
                .flat_map(|&s| {
                    let p = score.parts(s);
                    [
                        p.game,
                        p.difference,
                        p.trula,
                        p.kralji,
                        p.kralj_ultimo,
                        p.pagat_ultimo,
                        p.valat,
                        p.mondfang,
                        p.klop,
                        p.radelc,
                    ]
                })
                .collect(),
        )
    }
}
