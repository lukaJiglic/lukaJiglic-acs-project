//! The session (spec 019, criterion 10; D44, D88): running totals,
//! radelci per seat after each deal from the engine, the dealer moving one
//! seat per deal, and the settlement of leftover radelci at −70 each.
//! The session lives here, not in TypeScript.

use std::fmt;

use serde::{Deserialize, Serialize};
use tarok_engine::Seat;

use crate::seeds::first_dealer;
use crate::table::{BotMove, Level, Table, TableError};

/// −70 for each radelc left at the end of a session (D88).
pub const RADELC_LEFT: i32 = -70;

/// The version of the snapshot format.
pub const SNAPSHOT_VERSION: u32 = 1;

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
    rows: Vec<DealRow>,
    table: Table,
    ended: Option<Settlement>,
}

fn levels(level: Level) -> [Option<Level>; 4] {
    [None, Some(level), Some(level), Some(level)]
}

impl Session {
    /// A new session: deal 1, the first dealer from the seed, no radelci.
    pub fn new(seed: u64, level: Level) -> Session {
        Session {
            seed,
            level,
            rows: Vec::new(),
            table: Table::new(seed, 1, first_dealer(seed), [0; 4], levels(level)),
            ended: None,
        }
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
        self.rows.last().map_or([0; 4], |r| r.radelci_after)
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

    /// "Naslednja igra": books the finished deal and deals the next one.
    /// The dealer moves one seat in order of play.
    pub fn next_deal(&mut self) -> Result<(), SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        if !self.table.is_over() {
            return Err(SessionError::DealNotOver);
        }
        self.book();
        let deal = self.table.deal() + 1;
        let dealer = first_dealer(self.seed).plus((deal - 1) as usize);
        self.table = Table::new(self.seed, deal, dealer, self.radelci(), levels(self.level));
        Ok(())
    }

    /// "Končaj sejo": books a finished deal, drops an unfinished one, and
    /// settles each leftover radelc at −70 (D88).
    pub fn end(&mut self) -> Result<Settlement, SessionError> {
        if self.ended.is_some() {
            return Err(SessionError::Ended);
        }
        self.book();
        let radelci = self.radelci();
        let penalty = radelci.map(|r| RADELC_LEFT * i32::from(r));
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
        Snapshot {
            snapshot_version: SNAPSHOT_VERSION,
            engine_version: tarok_engine::VERSION.to_string(),
            seed: self.seed.to_string(),
            level: self.level.name().to_string(),
            rows: self.rows.clone(),
            current: CurrentDeal {
                deal: self.table.deal(),
                dealer: self.table.dealer().index() as u8,
                radelci: self.table.radelci(),
                actions: self.table.actions(),
            },
            ended: self.ended,
        }
    }

    /// Rebuilds a session: the current deal is replayed from its seed, so
    /// the bots' state is rebuilt too (criterion 49). A snapshot of another
    /// engine version is taken when its deal still replays (D135).
    pub fn restore(s: &Snapshot) -> Result<Session, SessionError> {
        if s.snapshot_version != SNAPSHOT_VERSION {
            return Err(SessionError::Snapshot(format!(
                "snapshot version {}",
                s.snapshot_version
            )));
        }
        let seed: u64 = s
            .seed
            .parse()
            .map_err(|_| SessionError::Snapshot("seed".into()))?;
        let level =
            Level::from_name(&s.level).ok_or_else(|| SessionError::Snapshot("level".into()))?;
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
        if dealer != first_dealer(seed).plus((deal - 1) as usize) {
            return Err(SessionError::Snapshot("dealer".into()));
        }
        if s.current.radelci != before.last().map_or([0; 4], |r| r.radelci_after) {
            return Err(SessionError::Snapshot("radelci".into()));
        }
        let table = Table::replay(
            seed,
            s.current.deal,
            dealer,
            s.current.radelci,
            levels(level),
            &s.current.actions,
        )
        .map_err(|e| {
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
            rows: s.rows.clone(),
            table,
            ended: s.ended,
        })
    }
}
