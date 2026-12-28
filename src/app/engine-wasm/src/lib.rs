//! `tarok-wasm`: the engine and the bots of Tarok trener for the browser
//! (spec 019, stages a and d).
//!
//! The core is plain Rust and is tested natively:
//!
//! - [`Table`]: one deal. The user sits at engine seat 0 ([`USER`]); the
//!   three other seats are played by the bots of `tarok-bots`, each through
//!   a `BotView` built as the arena builds it (spec 011).
//! - [`Session`]: a run of deals with running totals, radelci and the
//!   settlement of leftover radelci at −70 each (D44, D88), and its
//!   [`Snapshot`], which a restore replays from the seeds.
//! - [`UserView`]: what the user's seat may see during a deal (D94).
//! - [`review`]: everything about a finished deal, from its record (spec 023).
//! - [`explain`]: what the network says about one decision, and what the
//!   seat knows there (spec 025).
//!
//! - [`agent`]: the trained network (spec 020): weights from bytes, one
//!   cache per seat, the five outputs as one array.
//!
//! - [`adviser`]: a deal from a real table, entered card by card (spec
//!   029).
//!
//! - [`lesson`]: a stored deal played again from the learner's seat (spec
//!   028).
//!
//! - [`single`]: a deal beside the session: from a link, of a date, or from
//!   a moment of a finished deal (spec 050).
//!
//! - [`calculator`]: what each player writes, from what is counted at a real
//!   table (spec 052).
//!
//! [`wasm`] holds the thin wasm-bindgen layer that the app's worker calls.
//! Actions cross the boundary as the slots of `docs/encoding.md` section 5.

#![forbid(unsafe_code)]

pub mod adviser;
pub mod agent;
pub mod calculator;
pub mod explain;
pub mod judge;
pub mod lesson;
pub mod parity;
pub mod review;
pub mod seeds;
pub mod session;
pub mod single;
pub mod table;
pub mod view;
pub mod wasm;
pub mod why;

pub use adviser::{Adviser, AdviserError, AdviserView, EntryJson, RefusalView, TurnView};
pub use explain::{Explanation, explain_game, explain_record};
pub use judge::{Judgement, judge_game, judge_record};
pub use lesson::{LessonAnswer, LessonDeal, LessonState};
pub use review::{DealReview, ReviewError, TalonTo, review, review_of};
pub use seeds::{deal_seed, first_dealer};
pub use session::{
    DealRow, LoadedModel, ModelRef, Session, SessionError, Settlement, SingleDeal, SingleMark,
    Snapshot, Strictness,
};
pub use single::{AgentDeal, daily_deal};
pub use table::{BotMove, DealResult, Level, Table, TableError, USER, result_of};
pub use view::UserView;
pub use why::{Why, why_game, why_record};
