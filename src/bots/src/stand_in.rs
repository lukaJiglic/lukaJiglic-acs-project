//! The stand-in deal of an entered deal (spec 029, criteria 1 to 5).
//!
//! The adviser knows twelve cards and what happens at a real table. The
//! engine plays whole deals. So the module keeps a whole deal that fits
//! everything entered so far, with the unknown cards at random places. The
//! network reads only what the learner's seat sees, so every fitting deal
//! gives the same advice. The stand-in is never shown and never told as if
//! it were true (reading 2).
//!
//! **An entry that fits** the stand-in is played on it. If it does not (the
//! stand-in gave that card to another seat), the hidden cards are dealt
//! again ([`Redrawer::with`]) with the new card in its place.
//!
//! **What an entry says about hidden cards** is kept as a [`Fact`]: cards a
//! place cannot hold, with the entry that says so. A seat that did not
//! follow or trump; the pagat rule and the duty to beat in klop and berač;
//! who holds the called king, from kralj ultimo and from a kontra that only
//! one side may say; who holds the pagat; under S14 b a tarok put down. A
//! pass, the king call and a claimed trula or kings say nothing.
//!
//! **When no deal fits.** The fillings of the places are counted, not tried,
//! so "no deal fits" is certain. The answer then names a smallest set of
//! earlier entries that cannot stand beside the new one.
//!
//! **Cards that come up by themselves**: the talon, klop's talon cards and
//! the open hand of odprti berač are turned up by the action before them.
//! The stand-in turns up its own, wrong ones, so the module waits for the
//! true cards and then plays that action again on a deal that holds them.

use std::collections::HashMap;

use tarok_engine::deal::shuffled_deck;
use tarok_engine::rules::TarokDiscard;
use tarok_engine::talon::{KINGS, NEVER_DISCARDED};
use tarok_engine::{Action, ActionSet, Card, CardSet, Deal, EventKind, Game, Phase, Rules, Seat};

use crate::redraw::{Given, PLACES, Redraw, Redrawer, follow_bans, hidden, negative_play_bans};

/// One thing that happened at the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A seat acts: a bid, the contract, a king, a packet, an announcement,
    /// a kontra, "done", a card; the learner's own discards as well.
    Act { seat: Seat, action: Action },
    /// A talon card turned up: the six in their order, or klop's.
    Talon(Card),
    /// A tarok another declarer puts down, face up.
    Shown(Card),
    /// Another declarer's other discards are face down.
    NoMoreShown,
    /// A card of another declarer's open hand in odprti berač.
    Open(Card),
}

/// What has to be entered next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Act(Seat),
    /// The talon card at this position, 0 to 5.
    Talon(usize),
    /// Taroks this declarer puts down: at most `left` more.
    Shown {
        declarer: Seat,
        left: usize,
    },
    /// Cards of this declarer's open hand: `left` more.
    Open {
        declarer: Seat,
        left: usize,
    },
    Over,
}

/// Why an entry was refused. Nothing has changed then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Something else has to be entered now ([`StandIn::turn`]).
    NotNow,
    OutOfTurn {
        next: Seat,
    },
    /// The rules do not allow it, whatever the hidden cards are. `entries`
    /// are the entries that rule it out, if there are such.
    NotLegal {
        entries: Vec<usize>,
    },
    /// No deal fits it beside these earlier entries, and `own_hand` if the
    /// learner's own cards speak against it.
    Contradicts {
        entries: Vec<usize>,
        own_hand: bool,
    },
    /// A deal fits by the count, but none was found. Not a contradiction.
    NotFound,
}

/// An action of this phase, legal or not.
fn fits_phase(phase: Phase, action: Action) -> bool {
    match action {
        Action::Pass | Action::Bid(_) => matches!(phase, Phase::Bidding | Phase::ContractChoice),
        Action::CallKing(_) => phase == Phase::KingCall,
        Action::TakePacket(_) => phase == Phase::TalonPick,
        Action::Discard(_) => phase == Phase::Discard,
        Action::Play(_) => phase == Phase::Play,
        _ => phase == Phase::Announcements,
    }
}

/// What may be entered next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Possible {
    /// The actions of the seat to act that some fitting deal allows.
    pub actions: ActionSet,
    /// The cards to enter at [`Turn::Talon`], `Shown` and `Open`.
    pub cards: CardSet,
    pub no_more_shown: bool,
}

/// Cards that the places cannot hold from now on, and the entry that says
/// so.
#[derive(Clone, Copy, Debug)]
struct Fact {
    entry: usize,
    bans: [CardSet; PLACES],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Talon positions `from` to `to`.
    Talon {
        from: usize,
        to: usize,
    },
    Open(Seat),
    Shown(Seat),
}

/// Cards that are up at the table and not entered yet.
#[derive(Clone, Debug)]
struct Waiting {
    /// The game before the action that turned them up.
    before: Game,
    /// That action. None for discards: they are actions themselves.
    action: Option<(Seat, Action)>,
    kind: Kind,
    cards: CardSet,
    /// The same, in the order they were entered: shown discards are events
    /// in that order.
    order: Vec<Card>,
    talon: [Option<Card>; 6],
    /// Cards to enter at most.
    size: usize,
}

impl Waiting {
    fn put(&mut self, card: Card) {
        self.cards.insert(card);
        self.order.push(card);
    }
}

#[derive(Clone, Debug)]
struct State {
    game: Game,
    /// Its cards before the first bid.
    deal: Deal,
    waiting: Option<Waiting>,
    /// How many facts hold here.
    facts: usize,
}

/// An entry that passed every check but the draw.
struct Plan {
    before: Game,
    /// The hidden cards have to be dealt again under this.
    redraw: Option<Given>,
    action: Option<(Seat, Action)>,
    /// The taroks shown among another declarer's discards, in order.
    discards: Option<Vec<Card>>,
    fact: Option<[CardSet; PLACES]>,
    /// Still waiting: the game stays as it is.
    waiting: Option<Waiting>,
}

/// The answers of one call of [`StandIn::possible`]: two cards that the same
/// places may hold are alike.
type Memo = HashMap<(u64, u16), bool>;

/// A deal that fits what was entered. See the module text.
#[derive(Clone, Debug)]
pub struct StandIn {
    me: Seat,
    hand: CardSet,
    entries: Vec<Entry>,
    facts: Vec<Fact>,
    /// One more than the entries: the last is now.
    states: Vec<State>,
    most_tries: u32,
}

const NO_BANS: [CardSet; PLACES] = [CardSet::EMPTY; PLACES];

fn join(a: &mut [CardSet; PLACES], b: &[CardSet; PLACES]) {
    for (a, b) in a.iter_mut().zip(b) {
        *a = *a | *b;
    }
}

/// The card lies with `seat` and nowhere else.
fn only_at(seat: Seat, card: Card) -> [CardSet; PLACES] {
    let mut bans = [CardSet::single(card); PLACES];
    bans[seat.index()] = CardSet::EMPTY;
    bans
}

impl StandIn {
    /// A new deal: the learner's seat, the dealer, the learner's twelve
    /// cards, the radelci by seat and the rules. `None` if the hand is not
    /// twelve cards.
    pub fn new(
        me: Seat,
        dealer: Seat,
        hand: CardSet,
        radelci: [u8; 4],
        rules: Rules,
    ) -> Option<StandIn> {
        if hand.len() != 12 {
            return None;
        }
        let mut rest = shuffled_deck(hand.bits())
            .into_iter()
            .filter(|&c| !hand.contains(c));
        let mut hands = [hand; 4];
        for seat in Seat::ALL.into_iter().filter(|&s| s != me) {
            hands[seat.index()] = rest.by_ref().take(12).collect();
        }
        let mut talon = [Card::PAGAT; 6];
        for (slot, card) in talon.iter_mut().zip(rest) {
            *slot = card;
        }
        let deal = Deal::new(hands, talon).ok()?;
        Some(StandIn {
            me,
            hand,
            entries: Vec::new(),
            facts: Vec::new(),
            states: vec![State {
                game: Game::with_rules(&deal, dealer, radelci, rules),
                deal,
                waiting: None,
                facts: 0,
            }],
            most_tries: 1,
        })
    }

    pub fn me(&self) -> Seat {
        self.me
    }

    /// A game that fits the entries. While cards that are up have to be
    /// entered ([`Turn::Talon`], `Shown`, `Open`) it shows wrong ones there.
    pub fn game(&self) -> &Game {
        &self.now().game
    }

    /// The cards of [`StandIn::game`] before the first bid.
    pub fn deal(&self) -> &Deal {
        &self.now().deal
    }

    /// The cards whose place the learner does not know. None once all twelve
    /// tricks are played: the cards nobody played are then the discards or
    /// the talon.
    pub fn unseen(&self) -> CardSet {
        let game = self.game();
        if game.public().tricks().len() == 12 {
            CardSet::EMPTY
        } else {
            hidden(game, self.me)
        }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The cards entered so far at [`Turn::Talon`], `Shown` or `Open`, in
    /// order.
    pub fn up(&self) -> &[Card] {
        self.now().waiting.as_ref().map_or(&[], |w| &w.order)
    }

    /// The most draws one entry has taken.
    pub fn most_tries(&self) -> u32 {
        self.most_tries
    }

    fn now(&self) -> &State {
        self.states.last().expect("never empty")
    }

    pub fn turn(&self) -> Turn {
        let state = self.now();
        match &state.waiting {
            Some(w) => {
                let left = w.size - w.cards.len() as usize;
                match w.kind {
                    Kind::Talon { to, .. } => Turn::Talon(to - left),
                    Kind::Shown(declarer) => Turn::Shown { declarer, left },
                    Kind::Open(declarer) => Turn::Open { declarer, left },
                }
            }
            None => state.game.to_act().map_or(Turn::Over, Turn::Act),
        }
    }

    /// Steps back one entry. `None` if there is none.
    pub fn undo(&mut self) -> Option<Entry> {
        let entry = self.entries.pop()?;
        self.states.pop();
        let facts = self.now().facts;
        self.facts.truncate(facts);
        Some(entry)
    }

    /// Takes one entry. On an error nothing changes.
    pub fn enter(&mut self, entry: Entry) -> Result<(), Refusal> {
        let plan = self.plan(entry, None)?;
        let state = self.carry_out(plan)?;
        self.entries.push(entry);
        self.states.push(state);
        Ok(())
    }

    /// What may be entered next: exactly what [`StandIn::enter`] accepts.
    pub fn possible(&self) -> Possible {
        let mut out = Possible {
            actions: ActionSet::EMPTY,
            cards: CardSet::EMPTY,
            no_more_shown: false,
        };
        let mut memo = Memo::new();
        let mut ok = |entry| self.plan(entry, Some(&mut memo)).is_ok();
        match self.turn() {
            Turn::Over => {}
            Turn::Act(seat) => {
                let game = self.game();
                let hidden_hand = seat != self.me;
                match game.phase() {
                    Phase::Play if hidden_hand => {
                        out.actions = ActionSet::plays(
                            Card::all()
                                .filter(|&c| {
                                    ok(Entry::Act {
                                        seat,
                                        action: Action::Play(c),
                                    })
                                })
                                .collect(),
                        );
                    }
                    Phase::Announcements if hidden_hand => {
                        out.actions = (0..Action::SLOTS)
                            .filter_map(Action::from_slot)
                            .filter(|&action| {
                                matches!(
                                    action,
                                    Action::Announce(_)
                                        | Action::Kontra(_)
                                        | Action::BarvniValat
                                        | Action::Done
                                ) && ok(Entry::Act { seat, action })
                            })
                            .collect();
                    }
                    _ => out.actions = game.legal_actions(),
                }
            }
            Turn::Talon(_) => out.cards = Card::all().filter(|&c| ok(Entry::Talon(c))).collect(),
            Turn::Open { .. } => out.cards = Card::all().filter(|&c| ok(Entry::Open(c))).collect(),
            Turn::Shown { .. } => {
                out.cards = Card::all().filter(|&c| ok(Entry::Shown(c))).collect();
                out.no_more_shown = ok(Entry::NoMoreShown);
            }
        }
        out
    }

    /// Every ban of the facts so far.
    fn bans(&self) -> [CardSet; PLACES] {
        let mut out = NO_BANS;
        for fact in &self.facts {
            join(&mut out, &fact.bans);
        }
        out
    }

    /// The checks of an entry, without the draw. With a `memo` a refusal
    /// does not look for the entries to name.
    fn plan(&self, entry: Entry, memo: Option<&mut Memo>) -> Result<Plan, Refusal> {
        let state = self.now();
        match (entry, &state.waiting) {
            (Entry::Act { seat, action }, None) => {
                let next = state.game.to_act().ok_or(Refusal::NotNow)?;
                if seat != next {
                    return Err(Refusal::OutOfTurn { next });
                }
                self.plan_action(&state.game, seat, action, memo)
            }
            (Entry::Talon(card), Some(w)) if matches!(w.kind, Kind::Talon { .. }) => {
                self.reasons(None, card)?;
                let mut w = w.clone();
                let Kind::Talon { from, .. } = w.kind else {
                    unreachable!()
                };
                w.talon[from + w.cards.len() as usize] = Some(card);
                w.put(card);
                self.plan_waiting(w, NO_BANS, false, Some(card), memo)
            }
            (Entry::Open(card), Some(w)) if matches!(w.kind, Kind::Open(_)) => {
                let Kind::Open(declarer) = w.kind else {
                    unreachable!()
                };
                self.reasons(Some(declarer), card)?;
                let mut w = w.clone();
                w.put(card);
                self.plan_waiting(w, NO_BANS, false, Some(card), memo)
            }
            (Entry::Shown(card), Some(w)) if matches!(w.kind, Kind::Shown(_)) => {
                let Kind::Shown(declarer) = w.kind else {
                    unreachable!()
                };
                if !card.is_tarok() || NEVER_DISCARDED.contains(card) {
                    return Err(Refusal::NotLegal {
                        entries: Vec::new(),
                    });
                }
                self.reasons(Some(declarer), card)?;
                let mut w = w.clone();
                w.put(card);
                // Under S14 b no other card but kings was left to put down.
                let mut fact = NO_BANS;
                if w.before.public().rules().discard_taroks == TarokDiscard::OnlyForced {
                    fact[declarer.index()] = CardSet::FULL - CardSet::TAROKS - KINGS;
                }
                self.plan_waiting(w, fact, false, Some(card), memo)
            }
            (Entry::NoMoreShown, Some(w)) if matches!(w.kind, Kind::Shown(_)) => {
                self.plan_waiting(w.clone(), NO_BANS, true, None, memo)
            }
            _ => Err(Refusal::NotNow),
        }
    }

    /// An action of a seat.
    fn plan_action(
        &self,
        game: &Game,
        seat: Seat,
        action: Action,
        memo: Option<&mut Memo>,
    ) -> Result<Plan, Refusal> {
        if !fits_phase(game.phase(), action) {
            return Err(Refusal::NotNow);
        }
        let public = game.public();
        let legal = game.legal_actions().contains(action);
        let as_it_is = |fact| Plan {
            before: game.clone(),
            redraw: None,
            action: Some((seat, action)),
            discards: None,
            fact,
            waiting: None,
        };
        // What the learner may do depends on what the learner sees.
        if seat == self.me {
            return if legal {
                Ok(as_it_is(None))
            } else {
                Err(self.not_legal(game, action))
            };
        }
        let mut held = [CardSet::EMPTY; 4];
        let mut key = None;
        let fact = match action {
            Action::Play(card) => {
                self.reasons(Some(seat), card)?;
                // An open hand is known: nothing to deal again.
                if let Some(open) = public.shown_hand()
                    && public.declarer() == Some(seat)
                {
                    return if legal {
                        Ok(as_it_is(None))
                    } else if !open.contains(card) {
                        let is_open = |e: &Entry| matches!(e, Entry::Open(_));
                        let entries = (0..self.entries.len())
                            .filter(|&i| is_open(&self.entries[i]))
                            .collect();
                        Err(Refusal::Contradicts {
                            entries,
                            own_hand: false,
                        })
                    } else {
                        Err(self.not_legal(game, action))
                    };
                }
                let table = public.current_trick();
                let mut gone = follow_bans(table.first().copied(), card);
                if public.contract().is_some_and(|c| c.is_negative()) {
                    let trula = public.rules().trula_trick;
                    gone = gone | negative_play_bans(table, card, trula);
                }
                let mut fact = NO_BANS;
                fact[seat.index()] = gone;
                held[seat.index()] = CardSet::single(card);
                key = Some(card);
                fact
            }
            Action::Announce(_) | Action::Kontra(_) | Action::BarvniValat | Action::Done => {
                let pagat = action == Action::Announce(tarok_engine::Bonus::PagatUltimo);
                let with_king = public.could_say(action, true, pagat);
                let without = public.could_say(action, false, pagat);
                let mut fact = NO_BANS;
                match public.called_king() {
                    Some(king) if with_king && !without => {
                        self.reasons(Some(seat), king)?;
                        fact = only_at(seat, king);
                    }
                    Some(king) if without && !with_king => {
                        fact[seat.index()].insert(king);
                    }
                    Some(_) if with_king => {}
                    None if without => {}
                    _ => return Err(self.not_legal(game, action)),
                }
                if pagat {
                    self.reasons(Some(seat), Card::PAGAT)?;
                    join(&mut fact, &only_at(seat, Card::PAGAT));
                }
                fact
            }
            _ if legal => return Ok(as_it_is(None)),
            _ => return Err(self.not_legal(game, action)),
        };
        let says = (fact != NO_BANS).then_some(fact);
        if legal {
            return Ok(as_it_is(says));
        }
        let given = Given {
            held,
            ..Given::default()
        };
        let given = self.feasible(game, given, &fact, key, memo)?;
        Ok(Plan {
            redraw: Some(given),
            ..as_it_is(says)
        })
    }

    /// Cards that are up: with `done`, or when all are entered, the action
    /// that turned them up is played again on a deal that holds them.
    fn plan_waiting(
        &self,
        w: Waiting,
        fact: [CardSet; PLACES],
        done: bool,
        card: Option<Card>,
        memo: Option<&mut Memo>,
    ) -> Result<Plan, Refusal> {
        let mut given = Given {
            talon: w.talon,
            ..Given::default()
        };
        if let Some((seat, Action::Play(card))) = w.action
            && seat != self.me
        {
            given.held[seat.index()].insert(card);
        }
        let mut discards = None;
        match w.kind {
            Kind::Talon { .. } => {}
            Kind::Open(declarer) => {
                given.held[declarer.index()] = given.held[declarer.index()] | w.cards;
            }
            Kind::Shown(_) => {
                discards = Some(w.order.clone());
                given.discards = Some(w.cards);
            }
        }
        let given = self.feasible(&w.before, given, &fact, card, memo)?;
        let whole = done || w.cards.len() as usize == w.size;
        Ok(Plan {
            before: w.before.clone(),
            redraw: whole.then_some(given),
            action: w.action,
            discards,
            fact: (fact != NO_BANS).then_some(fact),
            waiting: (!whole).then_some(w),
        })
    }

    /// `given` with every ban, if some deal fits it.
    fn feasible(
        &self,
        before: &Game,
        mut given: Given,
        fact: &[CardSet; PLACES],
        card: Option<Card>,
        memo: Option<&mut Memo>,
    ) -> Result<Given, Refusal> {
        let possible = |given: &Given| {
            Redrawer::with(before.public(), before.private(self.me), given)
                .is_some_and(|mut r| r.possible())
        };
        given.bans = self.bans();
        join(&mut given.bans, fact);
        let Some(memo) = memo else {
            return if possible(&given) {
                Ok(given)
            } else {
                Err(self.contradicts(given, fact, possible))
            };
        };
        // Two cards that the same places may hold, with the same fact, give
        // the same count.
        let fits = match card {
            Some(card) => {
                let public = before.public();
                let mut like = 0u16;
                for (p, bans) in given.bans.iter().enumerate() {
                    like |= u16::from(bans.contains(card)) << p;
                }
                let discardable = !card.is_tarok() && !NEVER_DISCARDED.contains(card);
                like |= u16::from(discardable) << PLACES;
                like |= u16::from(public.taken_cards().contains(card)) << (PLACES + 1);
                let told = fact.iter().fold(CardSet::EMPTY, |a, &b| a | b);
                *memo
                    .entry((told.bits(), like))
                    .or_insert_with(|| possible(&given))
            }
            None => possible(&given),
        };
        if fits {
            Ok(given)
        } else {
            Err(Refusal::Contradicts {
                entries: Vec::new(),
                own_hand: false,
            })
        }
    }

    /// The entries whose facts speak against `card` in the hand of `place`
    /// (or, for `None`, in the talon): where the card was seen before, and
    /// why it cannot be there.
    fn reasons(&self, place: Option<Seat>, card: Card) -> Result<(), Refusal> {
        let public = self.game().public();
        let own_hand = place != Some(self.me)
            && (self.hand.contains(card) || self.game().private(self.me).hand().contains(card));
        let with_declarer = place.is_some() && place == public.declarer();
        // While the talon is being entered the game still shows wrong cards.
        let talon_is_true = !matches!(self.turn(), Turn::Talon(_));
        let taken = talon_is_true && public.taken_cards().contains(card);
        let mut entries: Vec<usize> = Vec::new();
        for (i, entry) in self.entries.iter().enumerate() {
            let seen = match *entry {
                Entry::Act { action, .. } => match action {
                    Action::Play(c) | Action::Discard(c) => c == card,
                    Action::TakePacket(_) => taken && !with_declarer,
                    _ => false,
                },
                Entry::Talon(c) => c == card && !(taken && with_declarer),
                Entry::Shown(c) => c == card,
                // Also a card named twice while the hand is being entered.
                Entry::Open(c) => {
                    c == card && (!with_declarer || matches!(self.turn(), Turn::Open { .. }))
                }
                Entry::NoMoreShown => false,
            };
            if seen {
                entries.push(i);
            }
        }
        if let Some(seat) = place {
            entries.extend(
                self.facts
                    .iter()
                    .filter(|f| f.bans[seat.index()].contains(card))
                    .map(|f| f.entry),
            );
        }
        if entries.is_empty() && !own_hand {
            return Ok(());
        }
        entries.sort_unstable();
        entries.dedup();
        Err(Refusal::Contradicts { entries, own_hand })
    }

    /// A smallest set of earlier entries that leaves no deal: an entry whose
    /// facts are not needed for that is left out.
    fn contradicts(
        &self,
        mut given: Given,
        fact: &[CardSet; PLACES],
        possible: impl Fn(&Given) -> bool,
    ) -> Refusal {
        let mut kept: Vec<usize> = self.facts.iter().map(|f| f.entry).collect();
        kept.dedup();
        let mut k = 0;
        while k < kept.len() {
            given.bans = *fact;
            for f in &self.facts {
                if f.entry != kept[k] && kept.contains(&f.entry) {
                    join(&mut given.bans, &f.bans);
                }
            }
            if possible(&given) {
                k += 1;
            } else {
                kept.remove(k);
            }
        }
        Refusal::Contradicts {
            own_hand: kept.is_empty(),
            entries: kept,
        }
    }

    /// Refused by the rules alone, with the entry that rules it out: the
    /// highest bid, the same announcement, the card that was led.
    fn not_legal(&self, game: &Game, action: Action) -> Refusal {
        let public = game.public();
        let find = |wanted: Action| {
            self.entries
                .iter()
                .position(|e| matches!(e, Entry::Act { action, .. } if *action == wanted))
        };
        let entry = match action {
            Action::Bid(_) | Action::Pass => {
                public.highest_bid().and_then(|(_, c)| find(Action::Bid(c)))
            }
            Action::Announce(bonus) => find(Action::Announce(bonus)),
            Action::Play(_) => public
                .current_trick()
                .first()
                .and_then(|&led| find(Action::Play(led))),
            _ => None,
        };
        Refusal::NotLegal {
            entries: entry.into_iter().collect(),
        }
    }

    /// The draw, and the action on it.
    fn carry_out(&mut self, plan: Plan) -> Result<State, Refusal> {
        let state = if let Some(waiting) = plan.waiting {
            State {
                game: self.game().clone(),
                deal: *self.deal(),
                waiting: Some(waiting),
                facts: 0,
            }
        } else {
            let mut before = plan.before;
            let mut deal = *self.deal();
            if let Some(given) = &plan.redraw {
                let Redraw {
                    game,
                    deal: drawn,
                    tries,
                    discards,
                } = Redrawer::with(before.public(), before.private(self.me), given)
                    .and_then(|mut r| r.draw(self.entries.len() as u64).ok())
                    .ok_or(Refusal::NotFound)?;
                self.most_tries = self.most_tries.max(tries);
                before = game;
                deal = drawn;
                if let Some(shown) = plan.discards {
                    // The hidden ones first: under S14 b a tarok goes last.
                    for card in discards.into_iter().chain(shown) {
                        before
                            .apply(Action::Discard(card))
                            .map_err(|_| Refusal::NotFound)?;
                    }
                }
            }
            match plan.action {
                None => State {
                    game: before,
                    deal,
                    waiting: None,
                    facts: 0,
                },
                Some((seat, action)) => {
                    let mut game = before.clone();
                    game.apply(action).map_err(|_| Refusal::NotFound)?;
                    // The cards this action turned up, unless they are the
                    // true ones by now.
                    let waiting = if self.now().waiting.is_some() {
                        None
                    } else {
                        self.turned_up(before, seat, action, &game)
                    };
                    State {
                        game,
                        deal,
                        waiting,
                        facts: 0,
                    }
                }
            }
        };
        if let Some(bans) = plan.fact {
            self.facts.push(Fact {
                entry: self.entries.len(),
                bans,
            });
        }
        Ok(State {
            facts: self.facts.len(),
            ..state
        })
    }

    /// The cards that are up after `action` and that the learner has to
    /// enter.
    fn turned_up(&self, before: Game, seat: Seat, action: Action, after: &Game) -> Option<Waiting> {
        let public = after.public();
        let mut kind = None;
        let mut size = 0;
        for event in &public.events()[before.public().events().len()..] {
            match event.kind {
                EventKind::TalonShown(_) => {
                    kind = Some(Kind::Talon { from: 0, to: 6 });
                    size = 6;
                }
                EventKind::KlopTalon(_) => {
                    let to = usize::from(event.trick);
                    kind = Some(Kind::Talon { from: to - 1, to });
                    size = 1;
                }
                EventKind::HandShown if public.declarer() != Some(self.me) => {
                    let declarer = public.declarer().expect("odprti berač has one");
                    kind = Some(Kind::Open(declarer));
                    size = public.hand_size(declarer) as usize;
                }
                _ => {}
            }
        }
        if after.phase() == Phase::Discard && seat != self.me {
            return Some(Waiting {
                before: after.clone(),
                action: None,
                kind: Kind::Shown(seat),
                cards: CardSet::EMPTY,
                order: Vec::new(),
                talon: [None; 6],
                size: public.packet_size().expect("a packet was taken"),
            });
        }
        Some(Waiting {
            before,
            action: Some((seat, action)),
            kind: kind?,
            cards: CardSet::EMPTY,
            order: Vec::new(),
            talon: [None; 6],
            size,
        })
    }
}
