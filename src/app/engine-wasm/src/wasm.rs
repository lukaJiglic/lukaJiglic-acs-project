//! The wasm-bindgen layer: what the app's worker and the Node parity test
//! call. Views, results and snapshots cross as JSON strings; actions as
//! slots; seeds as BigInt. Errors become JavaScript `Error`s.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tarok_engine::record::Record;
use tarok_engine::{Action, Deal, Game, Phase, Rules, Seat};
use wasm_bindgen::prelude::*;

use crate::adviser::{Adviser, AdviserError, EntryJson, RefusalView};
use crate::agent::{self, OUTPUT_LEN};
use crate::calculator;
use crate::lesson::LessonDeal;
use crate::session::{LoadedModel, Session, SingleDeal, Snapshot, Strictness};
use crate::single::{AgentDeal, daily_deal};
use crate::table::{DEFAULT_TEMPERATURE, Level, Net, Table, USER};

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

fn loaded(model: &WasmModel, name: &str, sha256: &str) -> LoadedModel {
    LoadedModel {
        model: Arc::clone(&model.inner),
        name: name.to_string(),
        sha256: sha256.to_string(),
    }
}

/// The rules from JavaScript: missing or empty is the Default; else a
/// preset name or the text form (spec 036, criterion 21).
fn rules(text: Option<String>) -> Result<Rules, JsError> {
    let text = text.unwrap_or_default();
    let text = text.trim();
    if let Some(r) = Rules::preset(text) {
        return Ok(r);
    }
    Rules::parse(text).map_err(|e| err(format!("rules: {e}")))
}

/// The rules as the page reads them: the preset's name ("custom" when none
/// matches), the text form and each toggle's letter.
#[derive(Serialize)]
struct RulesInfo {
    preset: &'static str,
    text: String,
    values: BTreeMap<&'static str, String>,
}

fn rules_info(r: Rules) -> RulesInfo {
    RulesInfo {
        preset: r.preset_name(),
        text: r.to_string(),
        values: Rules::TOGGLES
            .iter()
            .map(|&id| (id, r.letter(id).expect("a listed toggle").to_string()))
            .collect(),
    }
}

#[derive(Serialize)]
struct ToggleInfo {
    id: &'static str,
    letters: &'static str,
    default: char,
}

#[derive(Serialize)]
struct Catalog {
    toggles: Vec<ToggleInfo>,
    presets: BTreeMap<&'static str, BTreeMap<&'static str, String>>,
}

/// The rule toggles the engine knows, their letters and Default letter,
/// and each preset's letters (spec 036, criterion 22). The app's rules
/// screen is tested against it.
#[wasm_bindgen(js_name = rulesCatalog)]
pub fn rules_catalog() -> String {
    json(&Catalog {
        toggles: Rules::TOGGLES
            .iter()
            .map(|&id| ToggleInfo {
                id,
                letters: Rules::letters(id).expect("a listed toggle"),
                default: Rules::DEFAULT.letter(id).expect("a listed toggle"),
            })
            .collect(),
        presets: Rules::PRESETS
            .iter()
            .map(|&name| {
                (
                    name,
                    rules_info(Rules::preset(name).expect("a preset")).values,
                )
            })
            .collect(),
    })
}

/// The rules of a text (a preset name or the text form) as the page reads
/// them; an unknown toggle or letter is an error.
#[wasm_bindgen(js_name = rulesInfo)]
pub fn rules_info_of(text: Option<String>) -> Result<String, JsError> {
    Ok(json(&rules_info(rules(text)?)))
}

fn radelci(values: &[u8]) -> Result<[u8; 4], JsError> {
    values.try_into().map_err(|_| err("four radelci"))
}

/// The version of the engine crate in this module.
#[wasm_bindgen(js_name = engineVersion)]
pub fn engine_version() -> String {
    tarok_engine::VERSION.to_string()
}

/// The review of a finished deal from its JSON record (spec 023): the
/// result, the hands, the talon, every event and trick. A record that does
/// not replay is an error.
#[wasm_bindgen]
pub fn review(record: &str) -> Result<String, JsError> {
    crate::review::review(record)
        .map(|r| r.to_json())
        .map_err(err)
}

/// What `model` says about decision `decision` of a finished deal, for the
/// seat that took it, as JSON (spec 025, criterion 7). `level` names the
/// bots' level of the deal's session; the record does not hold it. A record
/// that does not replay is an error, as in `review`.
#[wasm_bindgen(js_name = explainRecord)]
pub fn explain_record(
    model: &WasmModel,
    record: &str,
    decision: f64,
    level_name: Option<String>,
) -> Result<String, JsError> {
    let level = level_name.as_deref().map(level).transpose()?;
    let k = whole(decision, u32::MAX, "decision")? as usize;
    crate::explain::explain_record(&model.inner, record, k, level)
        .map(|e| e.to_json())
        .map_err(err)
}

/// What `model` says about every decision of `seat` in a finished deal, as a
/// JSON list in the order of play (spec 026, criterion 6). A discard set is
/// one entry. A record that does not replay is an error, as in `review`.
#[wasm_bindgen(js_name = judgeRecord)]
pub fn judge_record(model: &WasmModel, record: &str, seat_in: f64) -> Result<String, JsError> {
    let index = whole(seat_in, 3, "seat")? as usize;
    crate::judge::judge_record(&model.inner, record, Seat::ALL[index])
        .map(|list| json(&list))
        .map_err(err)
}

/// [`judge_record`] one decision at a time (spec 051, criterion 12).
#[wasm_bindgen(js_name = RecordJudge)]
pub struct WasmRecordJudge {
    inner: crate::judge::RecordJudge,
}

#[wasm_bindgen(js_class = RecordJudge)]
impl WasmRecordJudge {
    /// The decisions of the user's seat.
    pub fn start(model: &WasmModel, record: &str) -> Result<WasmRecordJudge, JsError> {
        Ok(WasmRecordJudge {
            inner: crate::judge::RecordJudge::new(Arc::clone(&model.inner), record, USER)
                .map_err(err)?,
        })
    }

    /// A `Judgement` as JSON; undefined after the last.
    pub fn step(&mut self) -> Result<Option<String>, JsError> {
        let judged = self.inner.next().transpose().map_err(err)?;
        Ok(judged.map(|j| j.to_json()))
    }
}

/// What the choice at decision `decision` of a finished deal depends on, and
/// the counterfactual for `wanted`, as JSON (spec 027). `choice` is the
/// agent's action there, as `explainRecord` gave it.
#[wasm_bindgen(js_name = whyRecord)]
pub fn why_record(
    model: &WasmModel,
    record: &str,
    decision: f64,
    choice: f64,
    wanted: Option<f64>,
) -> Result<String, JsError> {
    let k = whole(decision, u32::MAX, "decision")? as usize;
    crate::why::why_record(
        &model.inner,
        record,
        k,
        slot(choice)?,
        wanted.map(slot).transpose()?,
    )
    .map(|w| w.to_json())
    .map_err(err)
}

/// The version of this binding crate.
#[wasm_bindgen(js_name = bindingVersion)]
pub fn binding_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// A single deal as the page names it (spec 050).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SingleJson {
    /// The seed of the cards, a decimal string as in a record.
    cards: String,
    dealer: u8,
    radelci: [u8; 4],
    level: String,
    #[serde(default)]
    temperature: u16,
    /// As in `Session`: missing or empty is the Default.
    #[serde(default)]
    rules: Option<String>,
    #[serde(default)]
    moves: Vec<u16>,
}

fn single_deal(text: &str) -> Result<SingleDeal, JsError> {
    let d: SingleJson =
        serde_json::from_str(text).map_err(|e| err(format!("a single deal: {e}")))?;
    Ok(SingleDeal {
        cards: d
            .cards
            .parse()
            .map_err(|_| err("a single deal: no such cards"))?,
        dealer: Seat::new(d.dealer).ok_or_else(|| err("a single deal: no such dealer"))?,
        radelci: d.radelci,
        level: level(&d.level)?,
        temperature: d.temperature,
        rules: rules(d.rules)?,
        moves: d.moves,
    })
}

/// "Računalo" (spec 052): what each player writes for a deal told as a
/// `Sheet`. Gives `{"result": …}`, or `{"refused": …}` with what cannot be.
#[wasm_bindgen(js_name = calculateDeal)]
pub fn calculate_deal(sheet: &str) -> Result<String, JsError> {
    let sheet = serde_json::from_str(sheet).map_err(|e| err(format!("sheet: {e}")))?;
    Ok(match calculator::calculate(&sheet) {
        Ok(result) => json(&BTreeMap::from([("result", result)])),
        Err(why) => json(&BTreeMap::from([("refused", why)])),
    })
}

/// The deal of a date YYYYMMDD ("Igra dneva"): `{"cards": "…", "dealer": n}`.
#[wasm_bindgen(js_name = dailyDeal)]
pub fn daily_deal_js(date: f64) -> Result<String, JsError> {
    #[derive(Serialize)]
    struct Daily {
        cards: String,
        dealer: u8,
    }
    let (cards, dealer) = daily_deal(whole(date, 99_991_231, "date")?);
    Ok(json(&Daily {
        cards: cards.to_string(),
        dealer: dealer.index() as u8,
    }))
}

/// The agent in the user's seat of a single deal (spec 050, criterion 8).
#[wasm_bindgen(js_name = AgentDeal)]
pub struct WasmAgentDeal {
    inner: AgentDeal,
}

#[wasm_bindgen(js_class = AgentDeal)]
impl WasmAgentDeal {
    /// The deal from its first bid; `deal` is JSON, see [`SingleJson`].
    pub fn start(
        deal: &str,
        model: &WasmModel,
        name: &str,
        sha256: &str,
    ) -> Result<WasmAgentDeal, JsError> {
        Ok(WasmAgentDeal {
            inner: AgentDeal::new(&single_deal(deal)?, loaded(model, name, sha256)).map_err(err)?,
        })
    }

    /// The next action. True once the deal is over.
    pub fn step(&mut self) -> Result<bool, JsError> {
        self.inner.step().map_err(err)
    }

    /// What each seat writes; undefined before the end.
    pub fn entries(&self) -> Option<Vec<i32>> {
        self.inner.entries().map(|e| e.to_vec())
    }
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
    /// The model of the level "net": its name and SHA-256.
    model: Option<crate::session::ModelRef>,
    /// The rules of the session (spec 036, criterion 21).
    rules: RulesInfo,
    /// The level "net"'s temperature in card play, in hundredths (spec 032).
    temperature: Option<u16>,
    /// The number of hints asked in the current deal (spec 025, criterion 20).
    hints: usize,
    /// A coached session's strictness (spec 026, criterion 18), and the
    /// current deal's numbers of stops and of moves taken back.
    coach: Option<Strictness>,
    stops: usize,
    taken_back: usize,
    /// A single deal, not a session of deals (spec 050).
    single: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RowInfo<'a> {
    deal: u64,
    entries: &'a [i32; 4],
    radelci_after: &'a [u8; 4],
    contract: Option<u8>,
    declarer: Option<u8>,
    hints: usize,
    stops: usize,
    taken_back: usize,
}

#[wasm_bindgen(js_class = Session)]
impl WasmSession {
    /// A new session from a seed and the level of the three bots. The
    /// level "net" needs `startWithModel`; here it is refused with an
    /// error, not a trap.
    ///
    /// `rules` is a preset name or the text form; missing or empty is the
    /// Default. The session keeps them for all its deals.
    #[wasm_bindgen(constructor)]
    pub fn new(
        seed: u64,
        level_name: &str,
        rules_text: Option<String>,
    ) -> Result<WasmSession, JsError> {
        Ok(WasmSession {
            inner: Session::new_under(
                seed,
                level(level_name)?,
                None,
                DEFAULT_TEMPERATURE,
                rules(rules_text)?,
            )
            .map_err(err)?,
        })
    }

    /// A session from a snapshot; the current deal is replayed.
    pub fn restore(snapshot: &str) -> Result<WasmSession, JsError> {
        let s = Snapshot::from_json(snapshot).map_err(err)?;
        Ok(WasmSession {
            inner: Session::restore(&s).map_err(err)?,
        })
    }

    /// A new session whose level may be "net", played by `model` (spec
    /// 022) at `temperature` hundredths in card play (spec 032 part 1b).
    /// `name` and `sha256` name the weight file; the page computes the hash
    /// from the bytes it loaded. A temperature above 10 is refused.
    #[wasm_bindgen(js_name = startWithModel)]
    pub fn start_with_model(
        seed: u64,
        level_name: &str,
        model: &WasmModel,
        name: &str,
        sha256: &str,
        temperature: u16,
        rules_text: Option<String>,
    ) -> Result<WasmSession, JsError> {
        Ok(WasmSession {
            inner: Session::new_under(
                seed,
                level(level_name)?,
                Some(loaded(model, name, sha256)),
                temperature,
                rules(rules_text)?,
            )
            .map_err(err)?,
        })
    }

    /// A single deal of the levels "random" and "rules" (spec 050): `deal`
    /// is JSON, see [`SingleJson`]. An illegal move in its list throws.
    pub fn single(deal: &str) -> Result<WasmSession, JsError> {
        Ok(WasmSession {
            inner: Session::single(single_deal(deal)?, None).map_err(err)?,
        })
    }

    /// The same with the loaded model, for the level "net" too.
    #[wasm_bindgen(js_name = singleWithModel)]
    pub fn single_with_model(
        deal: &str,
        model: &WasmModel,
        name: &str,
        sha256: &str,
    ) -> Result<WasmSession, JsError> {
        Ok(WasmSession {
            inner: Session::single(single_deal(deal)?, Some(loaded(model, name, sha256)))
                .map_err(err)?,
        })
    }

    /// [`WasmSession::restore`] with the loaded model. A session of the
    /// level "net" resumes only with the model of the same SHA-256.
    #[wasm_bindgen(js_name = restoreWithModel)]
    pub fn restore_with_model(
        snapshot: &str,
        model: &WasmModel,
        name: &str,
        sha256: &str,
    ) -> Result<WasmSession, JsError> {
        let s = Snapshot::from_json(snapshot).map_err(err)?;
        Ok(WasmSession {
            inner: Session::restore_with(&s, Some(&loaded(model, name, sha256))).map_err(err)?,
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

    /// What `model` says about the user's decision, as JSON (spec 025,
    /// criterion 4). An error when the user is not to act or the deal is
    /// over. The deal does not change.
    pub fn explain(&mut self, model: &WasmModel) -> Result<String, JsError> {
        self.inner
            .explain(&model.inner)
            .map(|e| e.to_json())
            .map_err(err)
    }

    /// What `model` says about the user's intended action, or a whole discard
    /// set, as JSON (spec 026, criterion 4). Nothing is made and no hint is
    /// counted. An illegal action or set throws.
    pub fn judge(&mut self, model: &WasmModel, slots: &[u16]) -> Result<String, JsError> {
        self.inner
            .judge(&model.inner, slots)
            .map(|j| j.to_json())
            .map_err(err)
    }

    /// What the choice depends on, and the counterfactual for `wanted`, as
    /// JSON (spec 027). `choice` is the agent's action as `explain` gave it.
    pub fn why(
        &mut self,
        model: &WasmModel,
        choice: f64,
        wanted: Option<f64>,
    ) -> Result<String, JsError> {
        self.inner
            .why(&model.inner, slot(choice)?, wanted.map(slot).transpose()?)
            .map(|w| w.to_json())
            .map_err(err)
    }

    /// Makes the session a coached one: `mild`, `medium` or `strict` (spec
    /// 026, criterion 18).
    #[wasm_bindgen(js_name = setCoach)]
    pub fn set_coach(&mut self, strictness: &str) -> Result<(), JsError> {
        let s = Strictness::from_name(strictness)
            .ok_or_else(|| err(format!("unknown strictness {strictness}")))?;
        self.inner.set_coach(s);
        Ok(())
    }

    /// The coach stopped the user's action at this decision.
    #[wasm_bindgen(js_name = noteStop)]
    pub fn note_stop(&mut self) -> Result<(), JsError> {
        self.inner.note_stop().map_err(err)
    }

    /// The user took the stopped action back.
    #[wasm_bindgen(js_name = noteTakenBack)]
    pub fn note_taken_back(&mut self) -> Result<(), JsError> {
        self.inner.note_taken_back().map_err(err)
    }

    /// Prepares the hint at the user's decision (spec 025, criterion 21):
    /// the model reads the deal so far. No hint is counted.
    pub fn warm(&mut self, model: &WasmModel) -> Result<(), JsError> {
        self.inner.warm(&model.inner).map_err(err)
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
                    hints: r.hints.len(),
                    stops: r.stops.len(),
                    taken_back: r.taken_back.len(),
                })
                .collect(),
            ended: s.settlement(),
            model: s.model().map(LoadedModel::reference),
            temperature: s.temperature(),
            rules: rules_info(s.rules()),
            hints: s.hints().len(),
            coach: s.coach(),
            stops: s.stops().len(),
            taken_back: s.taken_back().len(),
            single: s.is_single(),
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

/// "Svetovalec": an evening at a real table (spec 029).
#[wasm_bindgen(js_name = Adviser)]
pub struct WasmAdviser {
    inner: Adviser,
}

#[wasm_bindgen(js_class = Adviser)]
impl WasmAdviser {
    /// The first deal: the dealer's seat, the four seats' radelci, and the
    /// rules as in `Session`.
    #[wasm_bindgen(constructor)]
    pub fn new(
        dealer: f64,
        radelci_in: &[u8],
        rules_text: Option<String>,
    ) -> Result<WasmAdviser, JsError> {
        Ok(WasmAdviser {
            inner: Adviser::new(seat(dealer)?, radelci(radelci_in)?, rules(rules_text)?),
        })
    }

    /// A stored session; every entry is entered again.
    pub fn restore(snapshot: &str) -> Result<WasmAdviser, JsError> {
        Ok(WasmAdviser {
            inner: Adviser::restore(snapshot).map_err(err)?,
        })
    }

    /// What the page shows, as JSON.
    pub fn view(&self) -> String {
        json(&self.inner.view())
    }

    /// The learner's twelve cards.
    #[wasm_bindgen(js_name = setHand)]
    pub fn set_hand(&mut self, cards: &[u8]) -> Result<(), JsError> {
        self.inner.set_hand(cards).map_err(err)
    }

    /// One entry, as JSON. Gives nothing when it was taken, and the reason
    /// as JSON when it does not fit. Anything else throws.
    pub fn enter(&mut self, entry: &str) -> Result<Option<String>, JsError> {
        let entry: EntryJson = serde_json::from_str(entry).map_err(err)?;
        match self.inner.enter(entry) {
            Ok(()) => Ok(None),
            Err(AdviserError::Refused(why)) => Ok(Some(json(&RefusalView::from(why)))),
            Err(e) => Err(err(e)),
        }
    }

    /// Steps back one entry. False if there is none.
    pub fn undo(&mut self) -> bool {
        self.inner.undo()
    }

    /// As `Session.judge`.
    pub fn judge(&mut self, model: &WasmModel, slots: &[u16]) -> Result<String, JsError> {
        self.inner
            .judge(&model.inner, slots)
            .map(|j| j.to_json())
            .map_err(err)
    }

    /// What the choice depends on, and the counterfactual for `wanted`, as
    /// JSON (spec 027). `choice` is the agent's action as `explain` gave it.
    pub fn why(
        &mut self,
        model: &WasmModel,
        choice: f64,
        wanted: Option<f64>,
    ) -> Result<String, JsError> {
        self.inner
            .why(&model.inner, slot(choice)?, wanted.map(slot).transpose()?)
            .map(|w| w.to_json())
            .map_err(err)
    }

    /// As `Session.warm`.
    pub fn warm(&mut self, model: &WasmModel) -> Result<(), JsError> {
        self.inner.warm(&model.inner).map_err(err)
    }

    #[wasm_bindgen(js_name = nextDeal)]
    pub fn next_deal(&mut self) -> Result<(), JsError> {
        self.inner.next_deal().map_err(err)
    }

    /// Ends the open deal without a score (D315).
    #[wasm_bindgen(js_name = dropDeal)]
    pub fn drop_deal(&mut self) -> Result<(), JsError> {
        self.inner.drop_deal().map_err(err)
    }

    /// The record of a finished deal of the evening, by its number; nothing
    /// if there is none.
    pub fn record(&self, deal: f64) -> Result<Option<String>, JsError> {
        let deal = u64::from(whole(deal, u32::MAX, "deal")?);
        let mut rows = self.inner.rows().iter();
        Ok(rows.find(|r| r.deal == deal).map(|r| r.record.clone()))
    }

    /// "Končaj sejo": the settlement as JSON.
    pub fn end(&mut self) -> Result<String, JsError> {
        Ok(json(&self.inner.end().map_err(err)?))
    }

    pub fn snapshot(&self) -> String {
        json(&self.inner.snapshot())
    }
}

/// A deal of a lesson, played again from the learner's seat (spec 028).
#[wasm_bindgen(js_name = LessonDeal)]
pub struct WasmLessonDeal {
    inner: LessonDeal,
}

#[wasm_bindgen(js_class = LessonDeal)]
impl WasmLessonDeal {
    /// The deal of a game record, before its first move.
    #[wasm_bindgen(constructor)]
    pub fn new(record: &str) -> Result<WasmLessonDeal, JsError> {
        Ok(WasmLessonDeal {
            inner: LessonDeal::new(record).map_err(err)?,
        })
    }

    /// Hand `n` of a round of bidding practice (spec 051).
    pub fn bidding(
        seed: u64,
        n: f64,
        model: &WasmModel,
        name: &str,
        sha256: &str,
    ) -> Result<WasmLessonDeal, JsError> {
        let n = whole(n, u32::MAX, "hand")?;
        Ok(WasmLessonDeal {
            inner: LessonDeal::bidding(seed, n, loaded(model, name, sha256)).map_err(err)?,
        })
    }

    /// As `Session.why`, at the learner's decision.
    pub fn why(
        &mut self,
        model: &WasmModel,
        choice: f64,
        wanted: Option<f64>,
    ) -> Result<String, JsError> {
        self.inner
            .why(&model.inner, slot(choice)?, wanted.map(slot).transpose()?)
            .map(|w| w.to_json())
            .map_err(err)
    }

    /// What the learner sees and knows, as JSON.
    pub fn state(&self) -> String {
        json(&self.inner.state())
    }

    /// Makes the next stored move.
    pub fn step(&mut self) -> Result<(), JsError> {
        self.inner.step().map_err(err)
    }

    /// The agent's word on a move of the learner, and the stored move, as
    /// JSON.
    pub fn judge(&mut self, model: &WasmModel, slots: &[u16]) -> Result<String, JsError> {
        self.inner
            .judge(&model.inner, slots)
            .map(|a| json(&a))
            .map_err(err)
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

    /// [`WasmTable::new`] with the loaded model, for levels that include
    /// "net" (spec 022). Used by the browser tests to name the seats.
    #[wasm_bindgen(js_name = withModel)]
    pub fn with_model(
        session_seed: u64,
        deal: u64,
        dealer: f64,
        radelci_in: &[u8],
        levels: Vec<String>,
        model: &WasmModel,
    ) -> Result<WasmTable, JsError> {
        if levels.len() != 3 {
            return Err(err("three bot levels"));
        }
        let mut l = [None; 4];
        for (i, name) in levels.iter().enumerate() {
            l[i + 1] = Some(level(name)?);
        }
        let inner = Table::try_new_with(
            session_seed,
            deal,
            seat(dealer)?,
            radelci(radelci_in)?,
            l,
            Some(Net {
                model: Arc::clone(&model.inner),
                temperature: DEFAULT_TEMPERATURE,
            }),
        )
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
    seed: u64,
    game: Game,
}

#[wasm_bindgen]
impl RawGame {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64, dealer: f64, radelci_in: &[u8]) -> Result<RawGame, JsError> {
        Ok(RawGame {
            seed,
            game: Game::with_radelci(&Deal::from_seed(seed), seat(dealer)?, radelci(radelci_in)?),
        })
    }

    /// The seat to act, or -1 when the deal is over (spec 020).
    #[wasm_bindgen(js_name = toAct)]
    pub fn to_act(&self) -> i32 {
        self.game.to_act().map_or(-1, |s| s.index() as i32)
    }

    /// The observation of the seat to act (spec 020, criterion 28): the
    /// 128 tokens of 5 fields, as the encoder writes them.
    #[wasm_bindgen(js_name = obsTokens)]
    pub fn obs_tokens(&self) -> Result<Vec<i16>, JsError> {
        Ok(agent::observe(&self.game, self.acting()?).tokens)
    }

    #[wasm_bindgen(js_name = obsTokenCount)]
    pub fn obs_token_count(&self) -> Result<u32, JsError> {
        Ok(agent::observe(&self.game, self.acting()?).n_tokens as u32)
    }

    #[wasm_bindgen(js_name = obsState)]
    pub fn obs_state(&self) -> Result<Vec<f32>, JsError> {
        Ok(agent::observe(&self.game, self.acting()?).state)
    }

    /// The legal mask as 160 bytes, 1 where legal.
    #[wasm_bindgen(js_name = obsMask)]
    pub fn obs_mask(&self) -> Result<Vec<u8>, JsError> {
        Ok(agent::observe(&self.game, self.acting()?)
            .mask
            .iter()
            .map(|&m| u8::from(m))
            .collect())
    }

    /// The game record of D59 as JSON, once the deal is over (spec 020, criterion 30).
    pub fn record(&self) -> Result<String, JsError> {
        Record::of_game(self.seed, &self.game)
            .map(|r| r.to_json())
            .map_err(err)
    }

    fn acting(&self) -> Result<Seat, JsError> {
        self.game
            .to_act()
            .ok_or_else(|| err("the deal is over: no seat to act"))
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

fn mask_of(bytes: &[u8]) -> Vec<bool> {
    bytes.iter().map(|&b| b != 0).collect()
}

/// A trained network loaded from the bytes of a weight file (spec 020,
/// criterion 28). The module fetches nothing; the page hands it the bytes.
#[wasm_bindgen(js_name = NetModel)]
pub struct WasmModel {
    inner: Arc<agent::Model>,
}

#[wasm_bindgen(js_class = NetModel)]
impl WasmModel {
    /// `belief`: the weights of a belief network, by whose guess the search
    /// then draws the hidden hands (specs 044 and 054).
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8], belief: Option<Vec<u8>>) -> Result<WasmModel, JsError> {
        let mut model = agent::Model::from_bytes(bytes)
            .map_err(err)?
            .with_home_suits();
        if let Some(belief) = belief {
            model = model.with_belief(&belief).map_err(err)?;
        }
        Ok(WasmModel {
            inner: Arc::new(model),
        })
    }

    /// The encoding version the network reads: 1 or 2. The level "net",
    /// `explain` and `explainRecord` map version 2's suit order themselves.
    /// `prefix` and `SeatAgent.step` do not: they take and give arrays in
    /// the network's own order. The same holds for the called suit, which a
    /// version 1 network reads as pik (spec 040, part 2).
    #[wasm_bindgen(js_name = encodingVersion)]
    pub fn encoding_version(&self) -> u32 {
        self.inner.encoding_version()
    }

    /// The rule values the model was trained on and those measured (spec
    /// 036, readings 14 and 15): `{"trained": {"S14": "a", …}, "measured":
    /// {…}}`, each toggle with its letters. A file without the lists reads
    /// as the Default.
    pub fn rules(&self) -> String {
        let lists = self.inner.rules();
        let letters = |v: &tarok_bots::RuleValues| -> BTreeMap<&'static str, String> {
            Rules::TOGGLES
                .iter()
                .map(|&id| (id, v.letters(id)))
                .collect()
        };
        json(&BTreeMap::from([
            ("trained", letters(&lists.trained)),
            ("measured", letters(&lists.measured)),
        ]))
    }

    /// `transformer` or `mlp`.
    pub fn kind(&self) -> String {
        format!("{:?}", self.inner.network().kind()).to_lowercase()
    }

    /// The length of an output array: 550.
    #[wasm_bindgen(js_name = outputLength)]
    pub fn output_length() -> u32 {
        OUTPUT_LEN as u32
    }

    /// One decision from its whole prefix: tokens (640 values), the token
    /// count, the state (1,382) and the mask (160 bytes).
    pub fn prefix(
        &self,
        tokens: &[i16],
        n_tokens: u32,
        state: &[f32],
        mask: &[u8],
    ) -> Result<Vec<f32>, JsError> {
        self.inner
            .prefix(tokens, n_tokens as usize, state, &mask_of(mask))
            .map_err(err)
    }

    /// A new agent for one seat, with its own cache.
    #[wasm_bindgen(js_name = newSeat)]
    pub fn new_seat(&self) -> WasmSeat {
        WasmSeat {
            inner: self.inner.new_seat(),
        }
    }
}

/// One seat's agent with its cache (spec 020, criteria 10 and 28).
#[wasm_bindgen(js_name = SeatAgent)]
pub struct WasmSeat {
    inner: agent::SeatAgent,
}

#[wasm_bindgen(js_class = SeatAgent)]
impl WasmSeat {
    pub fn step(
        &mut self,
        model: &WasmModel,
        tokens: &[i16],
        n_tokens: u32,
        state: &[f32],
        mask: &[u8],
    ) -> Result<Vec<f32>, JsError> {
        self.inner
            .step(
                &model.inner,
                tokens,
                n_tokens as usize,
                state,
                &mask_of(mask),
            )
            .map_err(err)
    }

    pub fn len(&self) -> u32 {
        self.inner.len() as u32
    }

    #[wasm_bindgen(js_name = isEmpty)]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn truncate(&mut self, n: u32) {
        self.inner.truncate(n as usize);
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }
}
