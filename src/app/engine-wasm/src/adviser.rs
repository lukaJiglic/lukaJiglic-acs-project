//! "Svetovalec" (spec 029): an evening at a real table, entered deal by
//! deal. The learner sits at engine seat 0. The module holds the rules, the
//! radelci, the finished deals and the open one, as a [`StandIn`].
//!
//! The stand-in deal never leaves the module as if it were true (reading
//! 2): the view is the learner's seat's, and while cards that are up at the
//! table have still to be entered, the ones the stand-in shows are cut out.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tarok_bots::stand_in::{Entry, Refusal, StandIn, Turn};
use tarok_bots::{Model, SeatAgent};
use tarok_engine::record::Record;
use tarok_engine::{Action, Card, CardSet, Contract, Rules, Seat};

use crate::explain::{USER_LEVEL, warm_game};
use crate::judge::{Judgement, judge_game};
use crate::session::{DealRow, RADELC_LEFT, Settlement};
use crate::table::{DealResult, TableError, USER, result_on};
use crate::view::UserView;
use crate::why::{Why, why_game};

/// The version of the stored form.
pub const ADVISER_VERSION: u32 = 1;

/// An entry as the page and the store write it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", deny_unknown_fields)]
pub enum EntryJson {
    Act { seat: u8, slot: u16 },
    Talon { card: u8 },
    Shown { card: u8 },
    NoMoreShown,
    Open { card: u8 },
}

impl From<Entry> for EntryJson {
    fn from(entry: Entry) -> EntryJson {
        match entry {
            Entry::Act { seat, action } => EntryJson::Act {
                seat: seat.index() as u8,
                slot: action.slot() as u16,
            },
            Entry::Talon(card) => EntryJson::Talon { card: card.index() },
            Entry::Shown(card) => EntryJson::Shown { card: card.index() },
            Entry::NoMoreShown => EntryJson::NoMoreShown,
            Entry::Open(card) => EntryJson::Open { card: card.index() },
        }
    }
}

impl EntryJson {
    fn entry(self) -> Result<Entry, AdviserError> {
        let card = |c: u8| Card::from_index(c).ok_or(AdviserError::Input("card"));
        Ok(match self {
            EntryJson::Act { seat, slot } => Entry::Act {
                seat: Seat::new(seat).ok_or(AdviserError::Input("seat"))?,
                action: Action::from_slot(usize::from(slot)).ok_or(AdviserError::Input("slot"))?,
            },
            EntryJson::Talon { card: c } => Entry::Talon(card(c)?),
            EntryJson::Shown { card: c } => Entry::Shown(card(c)?),
            EntryJson::NoMoreShown => Entry::NoMoreShown,
            EntryJson::Open { card: c } => Entry::Open(card(c)?),
        })
    }
}

/// Why the adviser refused something. Nothing has changed then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdviserError {
    /// An entry that does not fit ([`Refusal`]).
    Refused(Refusal),
    /// Not twelve different cards.
    Hand,
    /// The hand of this deal is not entered yet, or it is already.
    NotNow,
    NotOver,
    Ended,
    /// A number out of range.
    Input(&'static str),
    Table(TableError),
    Snapshot(String),
}

impl std::fmt::Display for AdviserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AdviserError::Refused(why) => write!(f, "refused: {why:?}"),
            AdviserError::Hand => write!(f, "a hand is twelve different cards"),
            AdviserError::NotNow => write!(f, "not now"),
            AdviserError::NotOver => write!(f, "the deal is not over"),
            AdviserError::Ended => write!(f, "the session has ended"),
            AdviserError::Input(what) => write!(f, "illegal {what}"),
            AdviserError::Table(e) => write!(f, "{e}"),
            AdviserError::Snapshot(why) => write!(f, "the stored session cannot be read: {why}"),
        }
    }
}

impl std::error::Error for AdviserError {}

/// A refused entry, for the page. `entries` are indices of the deal's
/// entries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum RefusalView {
    NotNow,
    OutOfTurn {
        seat: u8,
    },
    /// The rules do not allow it.
    NotLegal {
        entries: Vec<usize>,
    },
    /// It contradicts these entries (criterion 3).
    #[serde(rename_all = "camelCase")]
    Contradicts {
        entries: Vec<usize>,
        own_hand: bool,
    },
    NotFound,
}

impl From<Refusal> for RefusalView {
    fn from(why: Refusal) -> RefusalView {
        match why {
            Refusal::NotNow => RefusalView::NotNow,
            Refusal::OutOfTurn { next } => RefusalView::OutOfTurn {
                seat: next.index() as u8,
            },
            Refusal::NotLegal { entries } => RefusalView::NotLegal { entries },
            Refusal::Contradicts { entries, own_hand } => {
                RefusalView::Contradicts { entries, own_hand }
            }
            Refusal::NotFound => RefusalView::NotFound,
        }
    }
}

/// What has to be entered next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum TurnView {
    /// The learner's twelve cards.
    Hand,
    Act {
        seat: u8,
    },
    Talon {
        index: usize,
    },
    Shown {
        declarer: u8,
        left: usize,
    },
    Open {
        declarer: u8,
        left: usize,
    },
    Over,
}

/// Everything the page shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdviserView {
    pub deal: u64,
    pub dealer: u8,
    /// The radelci at the start of this deal.
    pub radelci: [u8; 4],
    pub turn: TurnView,
    /// The view of the learner's seat; none before the hand is entered.
    pub view: Option<UserView>,
    pub entries: Vec<EntryJson>,
    /// The cards entered so far at this turn (talon, shown taroks, open
    /// hand). At the turn `hand`, the last hand entered for this deal, to
    /// start from after an undo.
    pub up: Vec<u8>,
    /// What may be entered next: slots of the seat to act, or cards.
    pub slots: Vec<u16>,
    pub cards: Vec<u8>,
    pub no_more_shown: bool,
    pub result: Option<DealResult>,
    /// The sums of the finished deals, the open one's result included.
    pub totals: [i32; 4],
    pub rows: Vec<RowView>,
    pub ended: Option<Settlement>,
    /// The text form of the rules.
    pub rules: String,
}

/// A finished deal, without its record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowView {
    pub deal: u64,
    pub entries: [i32; 4],
    pub radelci_after: [u8; 4],
    pub contract: Option<u8>,
    pub declarer: Option<u8>,
}

/// The stored form. A reload enters everything again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdviserSnapshot {
    pub adviser_version: u32,
    pub engine_version: String,
    pub rules: String,
    /// The radelci the seats came with.
    pub start_radelci: [u8; 4],
    pub rows: Vec<DealRow>,
    pub deal: u64,
    pub dealer: u8,
    pub hand: Option<Vec<u8>>,
    pub entries: Vec<EntryJson>,
    pub ended: Option<Settlement>,
}

/// See the module text.
pub struct Adviser {
    rules: Rules,
    start_radelci: [u8; 4],
    rows: Vec<DealRow>,
    deal: u64,
    dealer: Seat,
    hand: CardSet,
    stand: Option<StandIn>,
    ended: Option<Settlement>,
    /// The network's cache of the learner's seat, with its model.
    cache: Option<(Arc<Model>, SeatAgent)>,
}

impl Adviser {
    /// The first deal of an evening: who deals, and the radelci of the seats.
    pub fn new(dealer: Seat, radelci: [u8; 4], rules: Rules) -> Adviser {
        Adviser {
            rules,
            start_radelci: radelci,
            rows: Vec::new(),
            deal: 1,
            dealer,
            hand: CardSet::EMPTY,
            stand: None,
            ended: None,
            cache: None,
        }
    }

    /// The radelci at the start of the open deal.
    pub fn radelci(&self) -> [u8; 4] {
        self.rows
            .last()
            .map_or(self.start_radelci, |r| r.radelci_after)
    }

    pub fn stand_in(&self) -> Option<&StandIn> {
        self.stand.as_ref()
    }

    pub fn rows(&self) -> &[DealRow] {
        &self.rows
    }

    fn open(&self) -> Result<(), AdviserError> {
        match self.ended {
            Some(_) => Err(AdviserError::Ended),
            None => Ok(()),
        }
    }

    /// The learner's twelve cards.
    pub fn set_hand(&mut self, cards: &[u8]) -> Result<(), AdviserError> {
        self.open()?;
        if self.stand.is_some() {
            return Err(AdviserError::NotNow);
        }
        let mut hand = CardSet::EMPTY;
        for &c in cards {
            let card = Card::from_index(c).ok_or(AdviserError::Input("card"))?;
            if hand.contains(card) {
                return Err(AdviserError::Hand);
            }
            hand.insert(card);
        }
        let stand = StandIn::new(USER, self.dealer, hand, self.radelci(), self.rules);
        self.stand = Some(stand.ok_or(AdviserError::Hand)?);
        self.hand = hand;
        Ok(())
    }

    /// Takes one entry (criterion 1).
    pub fn enter(&mut self, entry: EntryJson) -> Result<(), AdviserError> {
        self.open()?;
        let stand = self.stand.as_mut().ok_or(AdviserError::NotNow)?;
        stand.enter(entry.entry()?).map_err(AdviserError::Refused)
    }

    /// Steps back one entry; before the first one, back to the hand. False
    /// if there is nothing to take back.
    pub fn undo(&mut self) -> bool {
        if self.ended.is_some() {
            return false;
        }
        let Some(stand) = self.stand.as_mut() else {
            return false;
        };
        if stand.undo().is_none() {
            self.stand = None;
        }
        // The cache may hold tokens of what was taken back.
        self.cache = None;
        true
    }

    /// What `model` says about the learner's intended action, or a whole
    /// discard set, as the coach asks it (reading 3).
    pub fn judge(&mut self, model: &Arc<Model>, slots: &[u16]) -> Result<Judgement, AdviserError> {
        self.ask(model, |agent, stand| {
            let game = stand.game();
            let k = game.full().actions().count();
            judge_game(model, agent, game, k, Some(USER_LEVEL), slots)
        })
    }

    /// What the learner's choice depends on, and the counterfactual (spec
    /// 027), for the move that was asked about.
    pub fn why(
        &mut self,
        model: &Arc<Model>,
        choice: u16,
        wanted: Option<u16>,
    ) -> Result<Why, AdviserError> {
        self.ask(model, |agent, stand| {
            let game = stand.game();
            let k = game.full().actions().count();
            why_game(model, agent, game, k, choice, wanted)
        })
    }

    /// The model reads the deal so far, so the next answer is quick.
    pub fn warm(&mut self, model: &Arc<Model>) -> Result<(), AdviserError> {
        self.ask(model, |agent, stand| warm_game(model, agent, stand.game()))
    }

    fn ask<T>(
        &mut self,
        model: &Arc<Model>,
        ask: impl FnOnce(&mut SeatAgent, &StandIn) -> Result<T, TableError>,
    ) -> Result<T, AdviserError> {
        self.open()?;
        let stand = self.stand.as_ref().ok_or(AdviserError::NotNow)?;
        if stand.turn() != Turn::Act(USER) {
            return Err(AdviserError::Table(TableError::NotYourTurn));
        }
        // Taken out, so an error drops it. Another model starts anew.
        let mut agent = match self.cache.take() {
            Some((of, agent)) if Arc::ptr_eq(&of, model) => agent,
            _ => model.new_seat(),
        };
        let answer = ask(&mut agent, stand).map_err(AdviserError::Table)?;
        self.cache = Some((Arc::clone(model), agent));
        Ok(answer)
    }

    /// The result of the open deal once all is entered.
    pub fn result(&self) -> Option<DealResult> {
        let stand = self.stand.as_ref()?;
        if stand.turn() != Turn::Over {
            return None;
        }
        let record = Record::of_entered(stand.deal(), USER, stand.unseen(), stand.game())
            .expect("a finished deal has a record");
        result_on(stand.game(), stand.deal(), record.to_json())
    }

    /// Puts a finished deal into the rows and clears the open one.
    fn book(&mut self) {
        if let Some(r) = self.result() {
            self.rows.push(DealRow {
                deal: self.deal,
                entries: r.entries,
                radelci_after: r.radelci_after,
                contract: r.contract,
                declarer: r.declarer,
                record: r.record,
                hints: Vec::new(),
                stops: Vec::new(),
                taken_back: Vec::new(),
            });
        }
        self.stand = None;
        self.cache = None;
        self.hand = CardSet::EMPTY;
    }

    fn move_on(&mut self) {
        self.deal += 1;
        self.dealer = self.dealer.next();
    }

    /// "Nova igra" (criterion 15): the same seats, the radelci carried on,
    /// the next dealer.
    pub fn next_deal(&mut self) -> Result<(), AdviserError> {
        self.open()?;
        if self.result().is_none() {
            return Err(AdviserError::NotOver);
        }
        self.book();
        self.move_on();
        Ok(())
    }

    /// Ends the open deal without a score: a rule was broken at the table
    /// (D315). The radelci stay as they were and the dealer moves on.
    pub fn drop_deal(&mut self) -> Result<(), AdviserError> {
        self.open()?;
        self.stand = None;
        self.book();
        self.move_on();
        Ok(())
    }

    /// "Končaj sejo": a finished deal counts, an open one does not, and each
    /// radelc left costs 70 (D88).
    pub fn end(&mut self) -> Result<Settlement, AdviserError> {
        self.open()?;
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

    /// The sums of the booked deals.
    fn totals(&self) -> [i32; 4] {
        let mut totals = [0; 4];
        for row in &self.rows {
            for (t, e) in totals.iter_mut().zip(row.entries) {
                *t += e;
            }
        }
        totals
    }

    pub fn view(&self) -> AdviserView {
        let result = self.result();
        let mut totals = self.totals();
        if let Some(r) = &result {
            for (t, e) in totals.iter_mut().zip(r.entries) {
                *t += e;
            }
        }
        let mut out = AdviserView {
            deal: self.deal,
            dealer: self.dealer.index() as u8,
            radelci: self.radelci(),
            turn: TurnView::Hand,
            view: None,
            entries: Vec::new(),
            up: self.hand.iter().map(|c| c.index()).collect(),
            slots: Vec::new(),
            cards: Vec::new(),
            no_more_shown: false,
            result,
            totals,
            rows: self
                .rows
                .iter()
                .map(|r| RowView {
                    deal: r.deal,
                    entries: r.entries,
                    radelci_after: r.radelci_after,
                    contract: r.contract,
                    declarer: r.declarer,
                })
                .collect(),
            ended: self.ended,
            rules: self.rules.to_string(),
        };
        let Some(stand) = &self.stand else {
            return out;
        };
        let turn = stand.turn();
        let possible = stand.possible();
        out.turn = match turn {
            Turn::Act(seat) => TurnView::Act {
                seat: seat.index() as u8,
            },
            Turn::Talon(index) => TurnView::Talon { index },
            Turn::Shown { declarer, left } => TurnView::Shown {
                declarer: declarer.index() as u8,
                left,
            },
            Turn::Open { declarer, left } => TurnView::Open {
                declarer: declarer.index() as u8,
                left,
            },
            Turn::Over => TurnView::Over,
        };
        out.view = Some(told(UserView::of(stand.game(), USER), turn));
        out.entries = stand.entries().iter().map(|&e| e.into()).collect();
        out.up = stand.up().iter().map(|c| c.index()).collect();
        out.slots = possible.actions.iter().map(|a| a.slot() as u16).collect();
        out.cards = possible.cards.iter().map(|c| c.index()).collect();
        out.no_more_shown = possible.no_more_shown;
        out
    }

    pub fn snapshot(&self) -> AdviserSnapshot {
        AdviserSnapshot {
            adviser_version: ADVISER_VERSION,
            engine_version: tarok_engine::VERSION.to_string(),
            rules: self.rules.to_string(),
            start_radelci: self.start_radelci,
            rows: self.rows.clone(),
            deal: self.deal,
            dealer: self.dealer.index() as u8,
            hand: self
                .stand
                .is_some()
                .then(|| self.hand.iter().map(|c| c.index()).collect()),
            entries: self.stand.as_ref().map_or(Vec::new(), |s| {
                s.entries().iter().map(|&e| e.into()).collect()
            }),
            ended: self.ended,
        }
    }

    /// Enters a stored session again (criterion 11). Another engine version
    /// is taken if its entries still fit (D135).
    pub fn restore(text: &str) -> Result<Adviser, AdviserError> {
        let bad = AdviserError::Snapshot;
        let s: AdviserSnapshot = serde_json::from_str(text).map_err(|e| bad(e.to_string()))?;
        if s.adviser_version != ADVISER_VERSION {
            return Err(bad(format!("version {}", s.adviser_version)));
        }
        let rules = Rules::parse_stored(&s.rules).map_err(|e| bad(e.to_string()))?;
        let dealer = Seat::new(s.dealer).ok_or_else(|| bad("dealer".into()))?;
        // The deals rise; a dropped one has no row. Only an ended session
        // may have a row for its last deal.
        let rising = s.rows.windows(2).all(|w| w[0].deal < w[1].deal);
        let last = s.rows.last().map_or(0, |r| r.deal);
        if !rising || last > s.deal || (last == s.deal && s.ended.is_none()) {
            return Err(bad("deal numbers".into()));
        }
        let mut out = Adviser::new(dealer, s.start_radelci, rules);
        out.rows = s.rows;
        out.deal = s.deal;
        if let Some(hand) = &s.hand {
            out.set_hand(hand)
                .map_err(|e| bad(format!("the hand: {e}")))?;
        }
        for (i, entry) in s.entries.into_iter().enumerate() {
            out.enter(entry)
                .map_err(|e| bad(format!("entry {i}: {e}")))?;
        }
        out.ended = s.ended;
        Ok(out)
    }
}

/// The view without the cards that are up at the table and not entered yet:
/// the stand-in shows wrong ones there.
fn told(mut view: UserView, turn: Turn) -> UserView {
    match turn {
        Turn::Talon(_) if view.contract == Some(Contract::Klop.index() as u8) => {
            if let Some(trick) = view.tricks.last_mut() {
                trick.gift = None;
            }
            if view.events.last().is_some_and(|e| e.kind == "klopTalon") {
                view.events.pop();
            }
        }
        Turn::Talon(_) => {
            view.talon = None;
            view.events.retain(|e| e.kind != "talonShown");
            // Whether the called king lies in the talon is not known yet.
            if view.called_king.is_some() {
                view.partner = None;
                view.alone = false;
                let declarer = view.declarer;
                view.sides = std::array::from_fn(|s| (declarer == Some(s as u8)).then_some(true));
            }
        }
        Turn::Open { .. } => view.shown_hand = None,
        _ => {}
    }
    view
}
