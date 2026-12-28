//! The session (spec 019, criterion 10; D44, D88): running totals,
//! radelci per seat after each deal from the engine, the dealer moving one
//! seat per deal, and the settlement of leftover radelci at −70 each.
//! The session lives here, not in TypeScript.

use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tarok_bots::Model;
use tarok_bots::net::MAX_TEMPERATURE_HUNDREDTHS;
use tarok_engine::{Rules, Seat};

use crate::explain::Explanation;
use crate::judge::Judgement;
use crate::seeds::first_dealer;
use crate::table::{BotMove, Level, Net, Table, TableError, USER};
use crate::why::Why;

/// −70 for each radelc left at the end of a session (D88).
pub const RADELC_LEFT: i32 = -70;

/// The version of the snapshot format of the levels "random" and "rules".
pub const SNAPSHOT_VERSION: u32 = 1;

/// The version of a snapshot of the level "net": version 1 with the model's
/// name and SHA-256 and the temperature of card play in hundredths (spec
/// 032, criterion 30). Version 1 is still written for the other levels, so
/// an older app reads their sessions.
pub const SNAPSHOT_VERSION_NET: u32 = 3;

/// The version of the level "net" before spec 032 part 1b: the model, no
/// temperature (spec 022, reading 4). Still read, as T = 1 (spec 032,
/// reading 7).
pub const SNAPSHOT_VERSION_NET_2: u32 = 2;

/// A snapshot of the levels "random" and "rules" under rules other than
/// the Default: version 1 with the rules (spec 036, criterion 21).
pub const SNAPSHOT_VERSION_RULES: u32 = 4;

/// A snapshot of the level "net" under rules other than the Default:
/// version 3 with the rules.
pub const SNAPSHOT_VERSION_NET_RULES: u32 = 5;

/// The temperature a version-2 snapshot is read with: T = 1, what the
/// level played from spec 032 part 1 to part 1b.
pub const VERSION_2_TEMPERATURE: u16 = 100;

/// A loaded model and what names it: its name and the SHA-256 of its file,
/// as the page computed it from the bytes it loaded.
#[derive(Clone)]
pub struct LoadedModel {
    pub model: Arc<Model>,
    pub name: String,
    pub sha256: String,
}

impl LoadedModel {
    pub fn reference(&self) -> ModelRef {
        ModelRef {
            name: self.name.clone(),
            sha256: self.sha256.clone(),
        }
    }
}

/// The model a snapshot of the level "net" was played with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelRef {
    pub name: String,
    pub sha256: String,
}

/// One finished deal in the session sheet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DealRow {
    pub deal: u64,
    pub entries: [i32; 4],
    pub radelci_after: [u8; 4],
    pub contract: Option<u8>,
    pub declarer: Option<u8>,
    /// The game record (D59), kept for the review of a later spec.
    pub record: String,
    /// The decisions at which the user asked for a hint ("s pomočjo", spec
    /// 025, criterion 20). Left out when empty: such a session reads and
    /// writes as before spec 025.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<u32>,
    /// Coached play (spec 026, criterion 18): the decisions at which the
    /// coach stopped the user, and those of them where the user took the
    /// move back. Left out when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub taken_back: Vec<u32>,
}

/// How strict the coach is (spec 026). The points behind it are in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Strictness {
    Mild,
    Medium,
    Strict,
}

impl Strictness {
    pub fn from_name(name: &str) -> Option<Strictness> {
        match name {
            "mild" => Some(Strictness::Mild),
            "medium" => Some(Strictness::Medium),
            "strict" => Some(Strictness::Strict),
            _ => None,
        }
    }
}

/// The end of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settlement {
    /// Each seat's leftover radelci.
    pub radelci: [u8; 4],
    /// −70 per leftover radelc.
    pub penalty: [i32; 4],
    /// The final totals: the running totals plus the penalty.
    pub totals: [i32; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionError {
    DealNotOver,
    Ended,
    /// The table refused an action.
    Table(TableError),
    /// The snapshot cannot be read.
    Snapshot(String),
    /// The current deal does not replay with this engine.
    Replay(TableError),
    /// A snapshot of another engine version that does not replay (D135).
    OtherEngine {
        found: String,
        expected: String,
        why: String,
    },
    /// The level "net" without a loaded model: the session waits for it
    /// and is not closed (spec 022, criterion 13).
    NoModel,
    /// A session of the level "net" played with another model (criterion
    /// 12): it is closed and kept.
    OtherModel {
        found: ModelRef,
        loaded: ModelRef,
    },
    /// A temperature above 10 (spec 032, criterion 23).
    Temperature(u16),
    /// A single deal has no next deal (spec 050, criterion 1).
    Single,
    /// The session is not coached, or the coach did not stop here (spec 026).
    NoStop,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionError::DealNotOver => write!(f, "the deal is not over"),
            SessionError::Ended => write!(f, "the session has ended"),
            SessionError::Table(e) => write!(f, "{e}"),
            SessionError::Snapshot(why) => write!(f, "the snapshot cannot be read: {why}"),
            SessionError::Replay(e) => write!(f, "the deal does not replay: {e}"),
            SessionError::OtherEngine {
                found,
                expected,
                why,
            } => {
                write!(
                    f,
                    "a session of engine {found} does not replay on engine {expected}: {why}"
                )
            }
            SessionError::NoModel => write!(f, "the level net needs a loaded model"),
            SessionError::OtherModel { found, loaded } => write!(
                f,
                "a session of model {} ({}) does not resume with model {} ({})",
                found.name, found.sha256, loaded.name, loaded.sha256
            ),
            SessionError::Single => write!(f, "a single deal has no next deal"),
            SessionError::NoStop => write!(f, "the coach did not stop at this decision"),
            SessionError::Temperature(t) => write!(
                f,
                "temperature {t} hundredths is above {MAX_TEMPERATURE_HUNDREDTHS}"
            ),
        }
    }
}

impl std::error::Error for SessionError {}

/// The current deal in a snapshot: enough to replay it from its seed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentDeal {
    pub deal: u64,
    pub dealer: u8,
    pub radelci: [u8; 4],
    pub actions: Vec<u16>,
    /// As [`DealRow::hints`], for the deal in play.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<u32>,
    /// As [`DealRow::stops`] and [`DealRow::taken_back`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub taken_back: Vec<u32>,
}

/// What a single deal starts from (spec 050, reading 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SingleDeal {
    /// The seed of the cards, as a record names it.
    pub cards: u64,
    pub dealer: Seat,
    pub radelci: [u8; 4],
    /// The level of the three bots, and the level "net"'s temperature.
    pub level: Level,
    pub temperature: u16,
    pub rules: Rules,
    /// Moves already made, from the first bid on. They are not asked of the
    /// bots (reading 3).
    pub moves: Vec<u16>,
}

/// The mark of a single deal in a snapshot. The snapshot's seed is then
/// that of the cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SingleMark {
    /// How many of the actions were already made at the start.
    pub forced: u32,
}

/// What is stored after every action (criterion 52). It holds the seed
/// (reading 4); the views built from it still hold no hidden card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub snapshot_version: u32,
    pub engine_version: String,
    /// The session seed as a decimal string: 64 bits do not survive
    /// JavaScript's numbers.
    pub seed: String,
    pub level: String,
    pub rows: Vec<DealRow>,
    pub current: CurrentDeal,
    pub ended: Option<Settlement>,
    /// Versions 2 and 3: the model of the level "net".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    /// Version 3 only: the temperature of the level "net" in card play, in
    /// hundredths (spec 032, criterion 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<u16>,
    /// Versions 4 and 5: the rules of the session in the text form, every
    /// toggle (spec 036, criterion 21). The earlier versions, which never
    /// hold it, are sessions under the Default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<String>,
    /// A coached session ("Vodena igra") and its strictness (spec 026,
    /// criterion 18). Left out in the other sessions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coach: Option<Strictness>,
    /// A single deal (spec 050). Left out in the sessions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub single: Option<SingleMark>,
}

impl Snapshot {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a snapshot serialises")
    }

    pub fn from_json(text: &str) -> Result<Snapshot, SessionError> {
        serde_json::from_str(text).map_err(|e| SessionError::Snapshot(e.to_string()))
    }
}

pub struct Session {
    seed: u64,
    level: Level,
    model: Option<LoadedModel>,
    /// The level "net"'s temperature in card play, in hundredths; `None`
    /// for the other levels. The session keeps it for all its deals (spec
    /// 032, reading 6).
    temperature: Option<u16>,
    /// The rules of every deal of the session (spec 036, reading 1).
    rules: Rules,
    rows: Vec<DealRow>,
    table: Table,
    /// The decisions of the current deal with a hint, rising.
    hints: Vec<u32>,
    /// Coached play: its strictness, and the current deal's stops and moves
    /// taken back, by decision, rising.
    coach: Option<Strictness>,
    stops: Vec<u32>,
    taken_back: Vec<u32>,
    ended: Option<Settlement>,
    /// A single deal, not a session of deals (spec 050).
    single: Option<SingleMark>,
}

/// The model and the temperature a level keeps: the level "net" needs both,
/// the others keep neither.
pub(crate) fn net_choice(
    level: Level,
    model: Option<LoadedModel>,
    temperature: u16,
) -> Result<(Option<LoadedModel>, Option<u16>), SessionError> {
    if level != Level::Net {
        return Ok((None, None));
    }
    if temperature > MAX_TEMPERATURE_HUNDREDTHS {
        return Err(SessionError::Temperature(temperature));
    }
    Ok((Some(model.ok_or(SessionError::NoModel)?), Some(temperature)))
}

pub(crate) fn levels(level: Level) -> [Option<Level>; 4] {
    [None, Some(level), Some(level), Some(level)]
}

/// The table's net from the session's model and temperature.
pub(crate) fn net_of(model: Option<&LoadedModel>, temperature: Option<u16>) -> Option<Net> {
    model.map(|m| Net {
        model: Arc::clone(&m.model),
        temperature: temperature.expect("a session of the level net has a temperature"),
    })
}

impl Session {
    /// A new session: deal 1, the first dealer from the seed, no radelci.
    pub fn new(seed: u64, level: Level) -> Session {
        Session::new_with(seed, level, None, 0).expect("the levels random and rules need no model")
    }

    /// A new session with the model of the level "net" (spec 022) and its
    /// temperature in card play, in hundredths (spec 032 part 1b). Without
    /// a model the level "net" is refused (criterion 10); a temperature
    /// above 10 is refused. The other levels keep neither.
    pub fn new_with(
        seed: u64,
        level: Level,
        model: Option<LoadedModel>,
        temperature: u16,
    ) -> Result<Session, SessionError> {
        Session::new_under(seed, level, model, temperature, Rules::DEFAULT)
    }

    /// [`Session::new_with`] under `rules`, kept for the whole session
    /// (spec 036, criterion 21).
    pub fn new_under(
        seed: u64,
        level: Level,
        model: Option<LoadedModel>,
        temperature: u16,
        rules: Rules,
    ) -> Result<Session, SessionError> {
        let (model, temperature) = net_choice(level, model, temperature)?;
        let table = Table::try_new_under(
            seed,
            1,
            first_dealer(seed),
            [0; 4],
            levels(level),
            net_of(model.as_ref(), temperature),
            rules,
        )
        .map_err(SessionError::Table)?;
        Ok(Session {
            seed,
            level,
            model,
            temperature,
            rules,
            rows: Vec::new(),
            table,
            hints: Vec::new(),
            coach: None,
            stops: Vec::new(),
            taken_back: Vec::new(),
            ended: None,
            single: None,
        })
    }

    /// A single deal (spec 050): one table, no next deal, no radelc
    /// settled. An illegal move in the list is refused.
    pub fn single(deal: SingleDeal, model: Option<LoadedModel>) -> Result<Session, SessionError> {
        let (model, temperature) = net_choice(deal.level, model, deal.temperature)?;
        let table = Table::single(
            deal.cards,
            deal.dealer,
            deal.radelci,
            levels(deal.level),
            net_of(model.as_ref(), temperature),
            deal.rules,
            &deal.moves,
        )
        .map_err(SessionError::Table)?;
        Ok(Session {
            seed: deal.cards,
            level: deal.level,
            model,
            temperature,
            rules: deal.rules,
            rows: Vec::new(),
            table,
            hints: Vec::new(),
            coach: None,
            stops: Vec::new(),
            taken_back: Vec::new(),
            ended: None,
            single: Some(SingleMark {
                forced: deal.moves.len() as u32,
            }),
        })
    }

    pub fn is_single(&self) -> bool {
        self.single.is_some()
    }

    /// The level "net"'s temperature in hundredths; `None` for the other
    /// levels.
    pub fn temperature(&self) -> Option<u16> {
        self.temperature
    }

    /// The rules of the session.
    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The model of the level "net".
    pub fn model(&self) -> Option<&LoadedModel> {
        self.model.as_ref()
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn level(&self) -> Level {
        self.level
    }

    pub fn table(&self) -> &Table {
        &self.table
    }

    pub fn table_mut(&mut self) -> &mut Table {
        &mut self.table
    }

    /// The number of the current deal, from 1.
    pub fn deal_number(&self) -> u64 {
        self.table.deal()
    }

    fn booked(&self) -> bool {
        self.rows
            .last()
            .is_some_and(|r| r.deal == self.table.deal())
    }

    /// Writes the current deal into the session sheet once it is over.
    /// Calling it again does nothing.
    pub fn book(&mut self) {
        if self.booked() {
            return;
        }
        if let Some(result) = self.table.result() {
            self.rows.push(DealRow {
                deal: self.table.deal(),
                entries: result.entries,
                radelci_after: result.radelci_after,
                contract: result.contract,
                declarer: result.declarer,
                record: result.record,
                hints: self.hints.clone(),
                stops: self.stops.clone(),
                taken_back: self.taken_back.clone(),
            });
        }
    }

    /// The finished deals.
    pub fn rows(&self) -> &[DealRow] {
        &self.rows
    }

    /// The running totals of the booked deals.
    pub fn totals(&self) -> [i32; 4] {
        let mut t = [0i32; 4];
        for row in &self.rows {
            for (total, entry) in t.iter_mut().zip(row.entries) {
                *total += entry;
            }
        }
        t
    }

    /// Each seat's radelci after the booked deals.
    pub fn radelci(&self) -> [u8; 4] {
        let start = match self.single {
            Some(_) => self.table.radelci(),
            None => [0; 4],
        };
        self.rows.last().map_or(start, |r| r.radelci_after)
    }

    pub fn is_ended(&self) -> bool {
        self.ended.is_some()
    }

    pub fn settlement(&self) -> Option<Settlement> {
        self.ended
    }

    /// The user's action at the table; refused once the session has ended.
    pub fn apply_user(&mut self, slot: u16) -> Result<(), SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        self.table.apply_user(slot).map_err(SessionError::Table)
    }

    /// The next bot acts; refused once the session has ended.
    pub fn bot_step(&mut self) -> Result<BotMove, SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        self.table.bot_step().map_err(SessionError::Table)
    }

    /// What `model` says about the user's decision (spec 025): the level of
    /// the session does not matter. Refused when the user is not to act and
    /// once the session has ended. The decision counts as one hint, however
    /// often it is asked (reading 6).
    pub fn explain(&mut self, model: &Arc<Model>) -> Result<Explanation, SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        let e = self.table.explain(model).map_err(SessionError::Table)?;
        if self.hints.last() != Some(&e.decision) {
            self.hints.push(e.decision);
        }
        Ok(e)
    }

    /// Runs the model over the deal up to the user's decision and keeps only
    /// its cache, so a first hint late in a deal is as quick as the others.
    /// No hint is counted and the snapshot stays the same.
    pub fn warm(&mut self, model: &Arc<Model>) -> Result<(), SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        self.table.warm(model).map_err(SessionError::Table)
    }

    /// What `model` says about the user's intended action, or a whole
    /// discard set (spec 026, criterion 4). Refused as `explain` is, and for
    /// an illegal action or set. Not a hint: nothing is counted and the
    /// snapshot stays the same.
    pub fn judge(&mut self, model: &Arc<Model>, slots: &[u16]) -> Result<Judgement, SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        self.table.judge(model, slots).map_err(SessionError::Table)
    }

    /// What the choice depends on, and the counterfactual (spec 027): the
    /// second and third layer of a hint or of a stop. Refused as `explain`
    /// is. Nothing is counted and the snapshot stays the same.
    pub fn why(
        &mut self,
        model: &Arc<Model>,
        choice: u16,
        wanted: Option<u16>,
    ) -> Result<Why, SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        self.table
            .why(model, choice, wanted)
            .map_err(SessionError::Table)
    }

    /// The decisions of the current deal at which a hint was asked.
    pub fn hints(&self) -> &[u32] {
        &self.hints
    }

    /// Makes the session a coached one, for all its deals.
    pub fn set_coach(&mut self, strictness: Strictness) {
        self.coach = Some(strictness);
    }

    pub fn coach(&self) -> Option<Strictness> {
        self.coach
    }

    /// The coach stopped the user's action at this decision. Counted once
    /// per decision, so a stop seen again after a reload is still one.
    pub fn note_stop(&mut self) -> Result<(), SessionError> {
        let k = self.coached_decision()?;
        if self.stops.last() != Some(&k) {
            self.stops.push(k);
        }
        Ok(())
    }

    /// The user took the stopped action back. Counted once per decision.
    pub fn note_taken_back(&mut self) -> Result<(), SessionError> {
        let k = self.coached_decision()?;
        if self.stops.last() != Some(&k) {
            return Err(SessionError::NoStop);
        }
        if self.taken_back.last() != Some(&k) {
            self.taken_back.push(k);
        }
        Ok(())
    }

    /// The user's decision in a coached session.
    fn coached_decision(&self) -> Result<u32, SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        if self.coach.is_none() {
            return Err(SessionError::NoStop);
        }
        match self.table.to_act() {
            None => Err(SessionError::Table(TableError::Over)),
            Some(USER) => Ok(self.table.actions().len() as u32),
            Some(_) => Err(SessionError::Table(TableError::NotYourTurn)),
        }
    }

    /// The coach's stops in the current deal, and the moves taken back.
    pub fn stops(&self) -> &[u32] {
        &self.stops
    }

    pub fn taken_back(&self) -> &[u32] {
        &self.taken_back
    }

    /// "Naslednja igra": books the finished deal and deals the next one.
    /// The dealer moves one seat in order of play.
    pub fn next_deal(&mut self) -> Result<(), SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        if self.is_single() {
            return Err(SessionError::Single);
        }
        if !self.table.is_over() {
            return Err(SessionError::DealNotOver);
        }
        self.book();
        let deal = self.table.deal() + 1;
        let dealer = first_dealer(self.seed).plus((deal - 1) as usize);
        self.table = Table::try_new_under(
            self.seed,
            deal,
            dealer,
            self.radelci(),
            levels(self.level),
            net_of(self.model.as_ref(), self.temperature),
            self.rules,
        )
        .expect("the session holds the model its level needs");
        self.hints.clear();
        self.stops.clear();
        self.taken_back.clear();
        Ok(())
    }

    /// "Končaj sejo": books a finished deal, drops an unfinished one, and
    /// settles each leftover radelc at −70 (D88). A single deal settles
    /// none (spec 050, reading 1).
    pub fn end(&mut self) -> Result<Settlement, SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        self.book();
        let radelci = self.radelci();
        let each = if self.is_single() { 0 } else { RADELC_LEFT };
        let penalty = radelci.map(|r| each * i32::from(r));
        let mut totals = self.totals();
        for (t, p) in totals.iter_mut().zip(penalty) {
            *t += p;
        }
        let s = Settlement {
            radelci,
            penalty,
            totals,
        };
        self.ended = Some(s);
        Ok(s)
    }

    pub fn snapshot(&self) -> Snapshot {
        // A snapshot without rules holds the Default of before spec 036:
        // the side writes pagat ultimo (S41 a). Every other rule set, the
        // Default of today included, is named.
        let default = self.rules == Rules::DEFAULT.before_s41();
        Snapshot {
            snapshot_version: match (self.model.is_some(), default) {
                (true, true) => SNAPSHOT_VERSION_NET,
                (false, true) => SNAPSHOT_VERSION,
                (true, false) => SNAPSHOT_VERSION_NET_RULES,
                (false, false) => SNAPSHOT_VERSION_RULES,
            },
            engine_version: tarok_engine::VERSION.to_string(),
            seed: self.seed.to_string(),
            level: self.level.name().to_string(),
            rows: self.rows.clone(),
            current: CurrentDeal {
                deal: self.table.deal(),
                dealer: self.table.dealer().index() as u8,
                radelci: self.table.radelci(),
                actions: self.table.actions(),
                hints: self.hints.clone(),
                stops: self.stops.clone(),
                taken_back: self.taken_back.clone(),
            },
            ended: self.ended,
            model: self.model.as_ref().map(LoadedModel::reference),
            temperature: self.temperature,
            rules: (!default).then(|| self.rules.to_string()),
            coach: self.coach,
            single: self.single,
        }
    }

    /// Rebuilds a session: the current deal is replayed from its seed, so
    /// the bots' state is rebuilt too (criterion 49). A snapshot of another
    /// engine version is taken when its deal still replays (D135).
    pub fn restore(s: &Snapshot) -> Result<Session, SessionError> {
        Session::restore_with(s, None)
    }

    /// [`Session::restore`] with the loaded model, if any. A snapshot of the
    /// level "net" needs the model of the same SHA-256: without one it
    /// waits ([`SessionError::NoModel`]); with another it is refused
    /// ([`SessionError::OtherModel`]).
    pub fn restore_with(
        s: &Snapshot,
        loaded: Option<&LoadedModel>,
    ) -> Result<Session, SessionError> {
        let seed: u64 = s
            .seed
            .parse()
            .map_err(|_| SessionError::Snapshot("seed".into()))?;
        let level =
            Level::from_name(&s.level).ok_or_else(|| SessionError::Snapshot("level".into()))?;
        let net = level == Level::Net;
        // The rules: held by versions 4 and 5 only; the others are the
        // Default as it was before S41 (spec 041, criterion 5).
        let with_rules = matches!(
            s.snapshot_version,
            SNAPSHOT_VERSION_RULES | SNAPSHOT_VERSION_NET_RULES
        );
        let rules = match (&s.rules, with_rules) {
            (None, false) => Rules::DEFAULT.before_s41(),
            (Some(text), true) => Rules::parse_stored(text)
                .map_err(|e| SessionError::Snapshot(format!("rules: {e}")))?,
            _ => {
                return Err(SessionError::Snapshot(format!(
                    "snapshot version {} and rules {:?}",
                    s.snapshot_version, s.rules
                )));
            }
        };
        let temperature = match (s.snapshot_version, net, &s.model, s.temperature) {
            (SNAPSHOT_VERSION | SNAPSHOT_VERSION_RULES, false, None, None) => None,
            (SNAPSHOT_VERSION_NET_2, true, Some(_), None) => Some(VERSION_2_TEMPERATURE),
            (SNAPSHOT_VERSION_NET | SNAPSHOT_VERSION_NET_RULES, true, Some(_), Some(t))
                if t <= MAX_TEMPERATURE_HUNDREDTHS =>
            {
                Some(t)
            }
            (version, _, _, t) => {
                return Err(SessionError::Snapshot(format!(
                    "snapshot version {version} with level {} and temperature {t:?}",
                    s.level
                )));
            }
        };
        let model = match (&s.model, loaded) {
            (None, _) => None,
            (Some(_), None) => return Err(SessionError::NoModel),
            (Some(found), Some(m)) if found.sha256 != m.sha256 => {
                return Err(SessionError::OtherModel {
                    found: found.clone(),
                    loaded: m.reference(),
                });
            }
            (Some(_), Some(m)) => Some(m.clone()),
        };
        let dealer =
            Seat::new(s.current.dealer).ok_or_else(|| SessionError::Snapshot("dealer".into()))?;
        // The current deal must follow from the rows: its number, its dealer
        // and its radelci at the start.
        let deal = s.current.deal;
        let before: Vec<&DealRow> = s.rows.iter().filter(|r| r.deal < deal).collect();
        let numbered = s
            .rows
            .iter()
            .enumerate()
            .all(|(k, r)| r.deal == k as u64 + 1);
        let booked_now = s.rows.len() as u64 == deal;
        if deal < 1
            || !numbered
            || !(before.len() as u64 + 1 == deal && (booked_now || s.rows.len() == before.len()))
        {
            return Err(SessionError::Snapshot("deal numbers".into()));
        }
        if let Some(mark) = s.single {
            // Its dealer and radelci are its own.
            if deal != 1 || mark.forced as usize > s.current.actions.len() {
                return Err(SessionError::Snapshot("single deal".into()));
            }
        } else if dealer != first_dealer(seed).plus((deal - 1) as usize) {
            return Err(SessionError::Snapshot("dealer".into()));
        }
        if s.single.is_none()
            && s.current.radelci != before.last().map_or([0; 4], |r| r.radelci_after)
        {
            return Err(SessionError::Snapshot("radelci".into()));
        }
        let net = net_of(model.as_ref(), temperature);
        let (radelci, actions) = (s.current.radelci, &s.current.actions);
        let replayed = match s.single {
            // The moves already made as they were, then the rest as in a
            // session.
            Some(mark) => {
                let (made, rest) = actions.split_at(mark.forced as usize);
                Table::single(seed, dealer, radelci, levels(level), net, rules, made)
                    .and_then(|mut table| table.replay_on(rest).map(|()| table))
            }
            None => Table::replay_under(
                seed,
                deal,
                dealer,
                radelci,
                levels(level),
                net,
                rules,
                actions,
            ),
        };
        let table = replayed.map_err(|e| {
            if s.engine_version == tarok_engine::VERSION {
                SessionError::Replay(e)
            } else {
                SessionError::OtherEngine {
                    found: s.engine_version.clone(),
                    expected: tarok_engine::VERSION.to_string(),
                    why: e.to_string(),
                }
            }
        })?;
        Ok(Session {
            seed,
            level,
            model,
            temperature,
            rules,
            rows: s.rows.clone(),
            table,
            hints: s.current.hints.clone(),
            coach: s.coach,
            stops: s.current.stops.clone(),
            taken_back: s.current.taken_back.clone(),
            ended: s.ended,
            single: s.single,
        })
    }
}
