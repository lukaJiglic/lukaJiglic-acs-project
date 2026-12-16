//! A whole deal of a normal contract: bidding, contract choice, king call,
//! talon exchange, the round of announcements, twelve tricks, score.
//!
//! `Game` is a state machine. At each step one seat is to act
//! ([`Game::to_act`]), [`Game::legal_actions`] lists what it may do and
//! [`Game::apply`] does it. An action that is not legal returns an error
//! and changes nothing.
//!
//! What a seat may know is kept apart in three views:
//!
//! - [`Game::public`]: what all four seats see.
//! - [`Game::private`]: what one seat sees in addition: its hand and, for
//!   the declarer, its discards.
//! - [`Game::full`]: everything, also the true partner and the hidden
//!   discards. For tests, for the score and later for the critic. A player
//!   or an actor network must not read it.
//!
//! The rules are those of spec 005 (flow A), spec 009 (flow B: the round
//! of announcements and kontra, see [`crate::announce`]) and spec 010
//! (flow C: klop, berač, solo brez, valat as a contract, radelci).
//!
//! - Klop: no declarer. Forehand leads; the six talon cards go to the
//!   winners of the first six tricks, each turned after the fourth card of
//!   its trick (D160).
//! - Berač, solo brez, valat: the declarer plays alone, takes nothing from
//!   the talon, which is never shown, and leads. The round has kontra on
//!   the game only (D162). Berač ends when the declarer takes a trick,
//!   valat when the declarer loses one (D163).
//! - Radelci: each seat's count at the start is given to
//!   [`Game::with_radelci`]; the score gives the counts after the deal.
//! - Odprti berač and barvni valat, with the switch of [`Rules`] on
//!   ([`Game::with_rules`]; spec 010, criteria 46 to 60): odprti berač is
//!   played like berač, and the declarer's hand is shown to all after the
//!   first trick. Barvni valat is reached by a raise from solo tri, dve or
//!   ena at the declarer's first turn of the round; taroks do not beat the
//!   led suit.

use std::fmt;

use crate::action::{Action, ActionSet, Packet};
use crate::announce::{self, Bonus, Round, Target};
use crate::bidding::{BidEvent, Bidding};
use crate::card::{Card, Rank, Suit};
use crate::cardset::CardSet;
use crate::contract::Contract;
use crate::deal::{Deal, Seat};
use crate::play::{PlayState, TRICKS, Trick};
use crate::rules::Rules;
use crate::score::{self, Outcome, Score};
use crate::talon;

/// Where the deal stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// The auction.
    Bidding,
    /// The declarer names the contract: the winning bid or a higher one.
    ContractChoice,
    /// The declarer calls a king (tri, dve, ena only).
    KingCall,
    /// The talon is shown; the declarer takes a packet.
    TalonPick,
    /// The declarer puts cards down, one per action.
    Discard,
    /// The round of announcements and kontra (spec 009): the declarer
    /// speaks first, then the seats in order of play.
    Announcements,
    /// The twelve tricks.
    Play,
    /// The deal is finished and has a score.
    Over,
}

/// What everyone knows about the declarer's partner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PublicPartner {
    /// Not known yet: no king is called, or the called king has not been
    /// played. Single seats may be known as opponents all the same: see
    /// [`PublicView::side_of`].
    NotKnown,
    /// The declarer plays alone and all know it: a solo contract, the
    /// called king in the shown talon, the declarer played the called
    /// king, the round of announcements showed that the declarer holds
    /// it (D147, D148), or it showed all three other seats as opponents
    /// (D150).
    Alone,
    /// This seat is the partner and all know it: it played the called
    /// king, or the round of announcements showed that it holds it (spec
    /// 009, criteria 10, 14 and 15).
    With(Seat),
}

/// What an action of the round of announcements shows every seat about
/// the seat that takes it. See [`Game::shows`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    Nothing,
    /// The seat holds the called king: it is the partner, or the declarer
    /// who plays alone. The sides are public from the action on.
    HoldsTheKing,
    /// The seat does not hold the called king and is not the declarer: it
    /// is an opponent (D150, D151).
    Opponent,
}

/// What a public event is. Every event is seen by all four seats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    /// The deal starts. Always the first event.
    Start,
    /// A call in the auction: a bid, or `None` for a pass.
    Bid(Option<Contract>),
    /// The declarer names the contract to play.
    Contract(Contract),
    /// The declarer calls the king of a suit.
    King(Suit),
    /// A talon card is turned up. Six in a row, in the talon's order.
    TalonShown(Card),
    /// The declarer takes a packet.
    TalonTaken(Packet),
    /// The declarer puts down a tarok, face up (S14 a). Other discards are
    /// hidden and are not events.
    DiscardShown(Card),
    /// A seat announces a bonus (spec 009).
    Announce(Bonus),
    /// A seat raises the kontra level of the game or of a bonus by one.
    /// "Done" is no event (reading 1 of spec 009).
    Kontra(Target),
    /// Klop: a talon card turned and given to the winner of a trick, after
    /// its fourth card (spec 010, criterion 10; D160). Carries no seat and
    /// the trick's number.
    KlopTalon(Card),
    /// The declarer raises solo tri, dve or ena to barvni valat (spec 010,
    /// criterion 52; token 158).
    BarvniValat,
    /// Odprti berač: the declarer's hand is laid open for the rest of the
    /// deal, after the first trick (criterion 49; token 267). Carries the
    /// declarer's seat and trick 1. The cards are in
    /// [`PublicView::shown_hand`].
    HandShown,
    /// A card is played to a trick.
    Play(Card),
}

/// One public event of a deal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Event {
    pub kind: EventKind,
    /// The seat that did it. `None` for the start and the talon turned up.
    pub seat: Option<Seat>,
    /// The trick number, 1 to 12, of a played card. 0 for everything else.
    pub trick: u8,
    /// The position in the trick, 1 to 4, of a played card. 0 otherwise.
    pub position: u8,
}

/// Room for the events of a deal: the sequence limit of the encoding
/// (`docs/encoding.md` section 3). Without the round of announcements the
/// longest deal has 71. The round adds at most 29 ([`announce::MAX_SAID`]);
/// "done" is no event. No deal has more than 26 events before the round,
/// so none has more than 26 + 29 + 48 = 103.
pub const MAX_EVENTS: usize = 128;

/// Room for the actions of a deal.
///
/// Without the round of announcements the longest deal has 64 actions: 13
/// calls, the contract, a packet, 1 discard and 48 cards (solo ena after
/// the longest auction; a test walks every auction). With a called king
/// and three discards it is at most 67.
///
/// The round adds at most 29 announcements and kontras
/// ([`announce::MAX_SAID`]) and one "done" per turn. A round with `n`
/// turns in which something is said has at most `3 n + 4` turns: three
/// passes before the first such turn, two between two of them, three at
/// the end. With `n` = 29 that is 91 turns, so the round has at most 120
/// actions and a deal at most 187.
pub const MAX_ACTIONS: usize = 192;

/// Why an action was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameError {
    /// The deal is over.
    Over,
    /// The action is not among the legal actions of the seat to act.
    NotLegal(Action),
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameError::Over => write!(f, "the deal is over"),
            GameError::NotLegal(action) => write!(f, "{action:?} is not legal now"),
        }
    }
}

impl std::error::Error for GameError {}

/// One deal from the first bid to the score. It holds no heap data, so a
/// clone is cheap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    dealer: Seat,
    phase: Phase,
    /// The hands up to the end of the discards. From then on the hands are
    /// in `play`.
    hands: [CardSet; 4],
    talon: [Card; talon::TALON_SIZE],
    bidding: Bidding,
    declarer: Option<Seat>,
    contract: Option<Contract>,
    called: Option<Suit>,
    /// The seat that held the called king when it was called, if that is
    /// not the declarer. Hidden from the public view until the king falls.
    partner: Option<Seat>,
    /// The called king has been played to a trick.
    called_king_played: bool,
    taken: Option<Packet>,
    discards: CardSet,
    /// What was said in the round of announcements. Empty before it.
    round: Round,
    /// The round has shown who holds the called king, and so the sides:
    /// see [`Game::shows`]. A holder that is not the declarer is the
    /// partner; a declarer who holds it plays alone. Read only where a
    /// king was called and does not lie in the talon
    /// ([`PublicView::partner`]).
    partner_shown: bool,
    /// By seat: the round has shown this seat as an opponent of the
    /// declarer, by an action a holder of the called king could not take
    /// (D150, D151; see [`Game::shows`]). Read only while the partner is
    /// not public ([`PublicView::side_of`]).
    shown_opponents: [bool; 4],
    /// The radelci of each seat at the start of the deal (spec 010).
    radelci: [u8; 4],
    /// The rule switches of this game.
    rules: Rules,
    /// The contract named in the contract choice. It stays when solo tri,
    /// dve or ena is raised to barvni valat: the talon packets are those
    /// of the named contract.
    chosen: Option<Contract>,
    /// Odprti berač: the declarer's hand is open (after trick 1).
    hand_shown: bool,
    play: Option<PlayState>,
    /// The public events so far. Only the first `n_events` entries count.
    events: [Event; MAX_EVENTS],
    n_events: usize,
    /// The slots of the actions taken so far, hidden discards included.
    /// Only the first `n_actions` entries count.
    actions: [u8; MAX_ACTIONS],
    n_actions: usize,
}

/// The first event of every deal, and the filler of the unused entries.
const START: Event = Event {
    kind: EventKind::Start,
    seat: None,
    trick: 0,
    position: 0,
};

impl Game {
    /// A new deal. `dealer` deals; the next seat is forehand. The hands go
    /// to the seats by seat index, whoever deals.
    pub fn new(deal: &Deal, dealer: Seat) -> Game {
        Game::with_radelci(deal, dealer, [0; 4])
    }

    /// A new deal in which the seats hold radelci from earlier deals, by
    /// seat index (spec 010, criteria 26 to 33).
    pub fn with_radelci(deal: &Deal, dealer: Seat, radelci: [u8; 4]) -> Game {
        Game::with_rules(deal, dealer, radelci, Rules::DEFAULT)
    }

    /// A new deal under `rules` (spec 010, criterion 46). With
    /// [`Rules::DEFAULT`] this is [`Game::with_radelci`].
    pub fn with_rules(deal: &Deal, dealer: Seat, radelci: [u8; 4], rules: Rules) -> Game {
        Game {
            dealer,
            phase: Phase::Bidding,
            hands: deal.hands(),
            talon: deal.talon(),
            bidding: Bidding::with_rules(dealer.next(), rules),
            declarer: None,
            contract: None,
            called: None,
            partner: None,
            called_king_played: false,
            taken: None,
            discards: CardSet::EMPTY,
            round: Round::new(dealer),
            partner_shown: false,
            shown_opponents: [false; 4],
            radelci,
            rules,
            chosen: None,
            hand_shown: false,
            play: None,
            events: [START; MAX_EVENTS],
            n_events: 1,
            actions: [0; MAX_ACTIONS],
            n_actions: 0,
        }
    }

    /// A new deal of the cards of a seed (see [`Deal::from_seed`]).
    pub fn from_seed(seed: u64, dealer: Seat) -> Game {
        Game::new(&Deal::from_seed(seed), dealer)
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The seat that acts next, or `None` when the deal is over.
    pub fn to_act(&self) -> Option<Seat> {
        match self.phase {
            Phase::Bidding => self.bidding.to_speak(),
            Phase::ContractChoice | Phase::KingCall | Phase::TalonPick | Phase::Discard => {
                self.declarer
            }
            Phase::Announcements => Some(self.round.speaker()),
            Phase::Play => self.play.as_ref().map(PlayState::to_move),
            Phase::Over => None,
        }
    }

    /// What the seat to act may do. Empty when the deal is over.
    pub fn legal_actions(&self) -> ActionSet {
        let mut legal = ActionSet::EMPTY;
        match self.phase {
            Phase::Bidding => {
                if self.bidding.may_pass() {
                    legal.insert(Action::Pass);
                }
                for contract in Contract::ALL {
                    if self.bidding.may_bid(contract) {
                        legal.insert(Action::Bid(contract));
                    }
                }
            }
            Phase::ContractChoice => {
                // The winning bid or any higher contract (S3 a). A won klop
                // has no choice: it is played at once.
                if let Some((_, winning)) = self.bidding.winner() {
                    for contract in Contract::ALL {
                        if contract >= winning && self.rules.may_bid(contract) {
                            legal.insert(Action::Bid(contract));
                        }
                    }
                }
            }
            Phase::KingCall => {
                // All four suits, also one whose king the declarer holds.
                for suit in Suit::ALL {
                    legal.insert(Action::CallKing(suit));
                }
            }
            Phase::TalonPick => {
                if let Some(size) = self.packet_size() {
                    for packet in &Packet::ALL[..talon::packet_count(size)] {
                        legal.insert(Action::TakePacket(*packet));
                    }
                }
            }
            Phase::Discard => {
                if let Some(declarer) = self.declarer {
                    legal = ActionSet::discards(talon::discardable_under(
                        self.hand(declarer),
                        self.rules.discard_taroks,
                    ));
                }
            }
            Phase::Announcements => legal = self.round_actions(),
            Phase::Play => {
                if let Some(play) = &self.play {
                    legal = ActionSet::plays(play.legal_cards());
                }
            }
            Phase::Over => {}
        }
        legal
    }

    /// What the speaker may do in the round of announcements (spec 009,
    /// criteria 2 and 6 to 16).
    fn round_actions(&self) -> ActionSet {
        let seat = self.round.speaker();
        let mut legal = self.round_actions_of(seat, self.holds_the_called_king(seat));
        if self.may_raise() {
            legal.insert(Action::BarvniValat);
        }
        legal
    }

    /// May the declarer raise to barvni valat now (spec 010, criterion
    /// 51; reading 8)? With the switch on, in solo tri, dve or ena, as the
    /// first action of the round: the last action was the last discard.
    fn may_raise(&self) -> bool {
        self.rules.extra_contracts
            && matches!(
                self.contract,
                Some(Contract::SoloTri | Contract::SoloDve | Contract::SoloEna)
            )
            && self.declarer == Some(self.round.speaker())
            && self.n_actions > 0
            && matches!(
                Action::from_slot(usize::from(self.actions[self.n_actions - 1])),
                Some(Action::Discard(_))
            )
    }

    /// True if a king was called and `seat` has it in its hand.
    fn holds_the_called_king(&self, seat: Seat) -> bool {
        self.called_king()
            .is_some_and(|king| self.hand(seat).contains(king))
    }

    /// What `seat` may do at its turn of the round if it holds the called
    /// king (`holds_the_king`), or if it does not. Everything here follows
    /// from what the seat itself knows: whether it holds the called king,
    /// whether it holds the pagat, and the public state. With the true
    /// answer this is the legal set. With both answers it says what an
    /// action shows ([`Game::shows`]).
    fn round_actions_of(&self, seat: Seat, holds_the_king: bool) -> ActionSet {
        let mut legal = ActionSet::EMPTY;
        // "Done" is always legal: alone it is a pass.
        legal.insert(Action::Done);
        if self.contract.is_some_and(Contract::is_high) {
            // Berač, solo brez, valat: kontra on the game only, no
            // announcement (D162, S17 a). The declarer is alone and all
            // know it: kontra and sub by the others, re and mort by the
            // declarer.
            let level = self.round.level(Target::Game);
            let for_the_owner = announce::next_is_for_the_owner(level);
            if level < self.rules.kontra_levels.max_level()
                && for_the_owner == (self.declarer == Some(seat))
            {
                legal.insert(Action::Kontra(Target::Game));
            }
            return legal;
        }
        let hand = self.hand(seat);

        // Each bonus once in a deal, whoever said it (D141, B13-1 a).
        for bonus in Bonus::ALL {
            let may = match bonus {
                // For its side, by every seat.
                Bonus::Trula | Bonus::Kralji | Bonus::Valat => true,
                // Only the seat that holds the called king, the declarer
                // included (D141, B13-7 a). No king is called in a solo,
                // and nobody holds a king that lies in the talon.
                Bonus::KraljUltimo => holds_the_king,
                // Only the seat that holds the pagat.
                Bonus::PagatUltimo => hand.contains(Card::PAGAT),
            };
            if may && self.round.announced(bonus).is_none() {
                legal.insert(Action::Announce(bonus));
            }
        }

        // Kontra: one level up on the game or on an announced bonus. The
        // seat's own side: the declarer's if it is the declarer or holds
        // the called king.
        let own_side = self.declarer == Some(seat) || holds_the_king;
        for target in Target::ALL {
            // The side that owns the target, as far as the speaker knows
            // it. The game is the declarer's. A bonus is its announcer's,
            // and a seat that does not know the announcer's side may not
            // raise it (D141, B13-2 a).
            let owner = match target.bonus() {
                None => Some(true),
                Some(bonus) => self
                    .round
                    .announced(bonus)
                    .and_then(|announcer| self.side_known_as(seat, holds_the_king, announcer)),
            };
            let Some(owner) = owner else {
                continue;
            };
            let level = self.round.level(target);
            // Kontra and sub by the other side, re and mort by the owner.
            let for_the_owner = announce::next_is_for_the_owner(level);
            if level < self.rules.kontra_levels.max_level() && for_the_owner == (own_side == owner)
            {
                legal.insert(Action::Kontra(target));
            }
        }
        legal
    }

    /// True for the declarer and the true partner.
    fn on_declarer_side(&self, seat: Seat) -> bool {
        self.declarer == Some(seat) || self.partner == Some(seat)
    }

    /// What does this action of the round, about to be taken by `seat`,
    /// show every seat about `seat`?
    ///
    /// The standing rule (reading 3 of spec 009, D151): the engine shows
    /// every fact about the sides that every seat can work out from what
    /// was said and from who may say what, and no other. Every seat knows
    /// the rules of the round and the public state, so it can ask the two
    /// questions asked here: could `seat` take this action if it held the
    /// called king, and could it if it did not?
    ///
    /// - Only if it held the king: it holds it. A seat other than the
    ///   declarer is then the partner, and a declarer plays alone.
    /// - Only if it did not: it is an opponent. (For the declarer this
    ///   cannot come up: holding the king only adds to what it knows.)
    /// - In both cases: nothing.
    ///
    /// This is the one place that says what the round shows. The cases it
    /// gives are listed in criteria 10, 14 and 15 of the spec and, as a
    /// table, in its Results: kralj ultimo; re or mort on the game or on
    /// a bonus of the declarer (the partner); kontra or sub there (an
    /// opponent, D150); a raise of a bonus whose announcer's side is not
    /// public (a holder, D148); on a bonus of a seat shown as an
    /// opponent, kontra or sub by another seat than the declarer (the
    /// partner) and re or mort by another seat (an opponent, D151).
    ///
    /// Nothing asks whether the sides are public already: what an action
    /// shows then is known already.
    fn shows(&self, action: Action, seat: Seat) -> Shows {
        let if_it_holds = self.round_actions_of(seat, true).contains(action);
        let if_it_does_not = self.round_actions_of(seat, false).contains(action);
        match (if_it_holds, if_it_does_not) {
            (true, false) => Shows::HoldsTheKing,
            (false, true) => Shows::Opponent,
            _ => Shows::Nothing,
        }
    }

    /// Is `other` on the declarer's side? `None` if `observer` cannot know
    /// it. It knows it (spec 009, criterion 15) when
    ///
    /// - every seat knows it ([`PublicView::side_of`]): `other` is the
    ///   declarer, the partner is public or the declarer is publicly
    ///   alone, or `other` is shown as an opponent (D150);
    /// - `other` is `observer` itself;
    /// - `observer` holds the called king, or held it when it was played:
    ///   it is the partner, or the declarer who called its own king. For
    ///   such a seat every other seat but the declarer is an opponent.
    ///
    /// Nothing else is used. What one seat could work out from its own
    /// cards beyond this is left to the network (D151, item 2).
    fn side_known_to(&self, observer: Seat, other: Seat) -> Option<bool> {
        let holds_the_king = self.partner == Some(observer)
            || (self.declarer == Some(observer) && self.partner.is_none());
        self.side_known_as(observer, holds_the_king, other)
    }

    /// [`Game::side_known_to`] for an observer that holds the called king
    /// (`holds_the_king`) or does not.
    fn side_known_as(&self, observer: Seat, holds_the_king: bool, other: Seat) -> Option<bool> {
        if let Some(side) = self.public().side_of(other) {
            return Some(side);
        }
        if other == observer {
            // Its own side. The observer is not the declarer here: the
            // declarer's side is public.
            return Some(holds_the_king);
        }
        // To a holder of the called king every other seat but the
        // declarer is an opponent.
        holds_the_king.then_some(false)
    }

    /// Records what an action of the round shows, before the action is
    /// taken: [`Game::shows`] reads the state the action was legal in.
    fn note_what_is_shown(&mut self, action: Action) {
        let seat = self.round.speaker();
        match self.shows(action, seat) {
            Shows::Nothing => {}
            Shows::HoldsTheKing => self.partner_shown = true,
            Shows::Opponent => self.shown_opponents[seat.index()] = true,
        }
    }

    /// The seat to act takes an action. On an error nothing changes.
    pub fn apply(&mut self, action: Action) -> Result<(), GameError> {
        if self.phase == Phase::Over {
            return Err(GameError::Over);
        }
        if !self.legal_actions().contains(action) {
            return Err(GameError::NotLegal(action));
        }
        let seat = self.to_act();
        match (self.phase, action) {
            (Phase::Bidding, Action::Pass) => {
                self.log(EventKind::Bid(None), seat);
                self.bid(None);
            }
            (Phase::Bidding, Action::Bid(contract)) => {
                self.log(EventKind::Bid(Some(contract)), seat);
                self.bid(Some(contract));
            }
            (Phase::ContractChoice, Action::Bid(contract)) => {
                self.contract = Some(contract);
                self.chosen = Some(contract);
                self.log(EventKind::Contract(contract), seat);
                // After the choice the talon is shown, unless a king is
                // called first. A high contract takes nothing from the
                // talon and goes to the round at once.
                self.phase = if contract.calls_king() {
                    Phase::KingCall
                } else if contract.is_normal() {
                    self.log_talon();
                    Phase::TalonPick
                } else {
                    if let Some(declarer) = self.declarer {
                        self.round = Round::new(declarer);
                    }
                    Phase::Announcements
                };
            }
            (Phase::KingCall, Action::CallKing(suit)) => {
                self.log(EventKind::King(suit), seat);
                self.log_talon();
                self.called = Some(suit);
                let king = Card::court(suit, Rank::Kralj);
                // The partner is the seat that holds the king now. A
                // declarer who holds it, or a king in the talon: no partner.
                self.partner = Seat::ALL
                    .into_iter()
                    .find(|&seat| self.hands[seat.index()].contains(king))
                    .filter(|&holder| Some(holder) != self.declarer);
                self.phase = Phase::TalonPick;
            }
            (Phase::TalonPick, Action::TakePacket(packet)) => {
                self.log(EventKind::TalonTaken(packet), seat);
                self.taken = Some(packet);
                if let Some(declarer) = self.declarer {
                    let taken = self.taken_cards();
                    self.hands[declarer.index()] = self.hands[declarer.index()] | taken;
                }
                self.phase = Phase::Discard;
            }
            (Phase::Discard, Action::Discard(card)) => {
                if let Some(declarer) = self.declarer {
                    self.hands[declarer.index()].remove(card);
                }
                self.discards.insert(card);
                // A discarded tarok is shown to all; any other card is not.
                if card.is_tarok() {
                    self.log(EventKind::DiscardShown(card), seat);
                }
                if Some(self.discards.len() as usize) == self.packet_size()
                    && let Some(declarer) = self.declarer
                {
                    // Every hand is back to twelve. The round of
                    // announcements starts with the declarer.
                    self.round = Round::new(declarer);
                    self.phase = Phase::Announcements;
                }
            }
            (Phase::Announcements, Action::Announce(bonus)) => {
                self.log(EventKind::Announce(bonus), seat);
                self.note_what_is_shown(action);
                self.round.announce(bonus);
            }
            (Phase::Announcements, Action::Kontra(target)) => {
                self.log(EventKind::Kontra(target), seat);
                self.note_what_is_shown(action);
                self.round.raise(target);
            }
            (Phase::Announcements, Action::BarvniValat) => {
                // The raise (criteria 51 and 52). The round goes on under
                // the rules of the high contracts: kontra on the game only.
                self.contract = Some(Contract::BarvniValat);
                self.log(EventKind::BarvniValat, seat);
            }
            (Phase::Announcements, Action::Done) => {
                if self.round.done() {
                    // Forehand leads up to solo ena, whatever was
                    // announced. From berač upward the declarer leads.
                    let high = self.contract.is_some_and(Contract::is_high);
                    let leader = match self.declarer {
                        Some(declarer) if high => declarer,
                        _ => self.dealer.next(),
                    };
                    let mut play = PlayState::new(self.hands, leader)
                        .expect("four separate hands of twelve after the exchange")
                        .with_trula(self.rules.trula_trick);
                    if self.contract.is_some_and(Contract::is_negative) {
                        play = play.negative();
                    }
                    if self.contract == Some(Contract::BarvniValat) {
                        play = play.colour();
                    }
                    self.play = Some(play);
                    self.phase = Phase::Play;
                }
            }
            (Phase::Play, Action::Play(card)) => {
                if Some(card) == self.called_king() {
                    self.called_king_played = true;
                }
                if let Some(play) = &self.play {
                    let trick = play.trick_history().len() + 1;
                    let position = play.current_trick().len() + 1;
                    self.log_play(card, seat, trick, position);
                }
                let mut finished = None;
                if let Some(play) = &mut self.play {
                    let before = play.trick_history().len();
                    play.play(card).expect("a legal card is accepted");
                    if play.trick_history().len() > before {
                        finished = play.trick_history().last().copied();
                    }
                    if play.is_over() {
                        self.phase = Phase::Over;
                    }
                }
                if let Some(trick) = finished {
                    self.after_trick(&trick);
                }
            }
            // A legal action always belongs to the phase, so nothing else
            // gets here.
            _ => return Err(GameError::NotLegal(action)),
        }
        self.push_action(action);
        Ok(())
    }

    /// The score, once the deal is over.
    pub fn score(&self) -> Option<Score> {
        if self.phase != Phase::Over {
            return None;
        }
        let contract = self.contract?;
        let play = self.play.as_ref()?;
        if contract == Contract::Klop {
            let piles = Seat::ALL.map(|seat| play.pile(seat));
            let mut tricks_won = [0; 4];
            for trick in play.trick_history() {
                tricks_won[trick.winner.index()] += 1;
            }
            return Some(score::score_klop(
                piles,
                tricks_won,
                self.radelci,
                self.rules,
            ));
        }
        let full = self.full();
        if contract.is_high() {
            return Some(score::score_high(&score::HighOutcome {
                contract,
                declarer: self.declarer?,
                tricks: play.trick_history(),
                declarer_pile: full.declarer_pile(),
                round: &self.round,
                radelci: self.radelci,
                rules: self.rules,
            }));
        }
        let talon_with_opponents = if full.talon_rest_won() {
            CardSet::EMPTY
        } else {
            full.talon_rest()
        };
        Some(score::score(&Outcome {
            contract,
            declarer: self.declarer?,
            partner: self.partner,
            called_king: self.called_king(),
            tricks: play.trick_history(),
            declarer_pile: full.declarer_pile(),
            talon_with_opponents,
            round: &self.round,
            radelci: self.radelci,
            rules: self.rules,
        }))
    }

    /// What all four seats see.
    pub fn public(&self) -> PublicView<'_> {
        PublicView { game: self }
    }

    /// What one seat sees besides the public state.
    pub fn private(&self, seat: Seat) -> PrivateView<'_> {
        PrivateView { game: self, seat }
    }

    /// Everything, the hidden things too. Not for players.
    pub fn full(&self) -> FullView<'_> {
        FullView { game: self }
    }

    /// Adds a public event that is not a played card.
    ///
    /// Reading B12-7 (Batch 12, open): the contract, the called king, the
    /// taken packet and a shown discard carry the declarer's seat. The
    /// start and the six shown talon cards carry none. An announcement and
    /// a kontra carry the seat that said it.
    fn log(&mut self, kind: EventKind, seat: Option<Seat>) {
        self.push_event(Event {
            kind,
            seat,
            trick: 0,
            position: 0,
        });
    }

    /// Adds the six talon cards, turned up, in the talon's order.
    fn log_talon(&mut self) {
        for card in self.talon {
            self.log(EventKind::TalonShown(card), None);
        }
    }

    fn log_play(&mut self, card: Card, seat: Option<Seat>, trick: usize, position: usize) {
        // A trick number is at most 12 and a position at most 4.
        self.push_event(Event {
            kind: EventKind::Play(card),
            seat,
            trick: trick as u8,
            position: position as u8,
        });
    }

    /// No deal of the rules built so far has more than [`MAX_EVENTS`]
    /// events; the tests walk the longest. A later rule that adds events
    /// may pass the limit. Then this panics: a log that silently stopped
    /// would give the network a sequence with its end cut off.
    fn push_event(&mut self, event: Event) {
        assert!(
            self.n_events < MAX_EVENTS,
            "a deal has more than {MAX_EVENTS} public events (MAX_EVENTS in game.rs, the \
             sequence limit of docs/encoding.md): the limit must be raised"
        );
        self.events[self.n_events] = event;
        self.n_events += 1;
    }

    /// Adds the slot of an action to the history. Panics past
    /// [`MAX_ACTIONS`], for the same reason as [`Game::push_event`]: a
    /// history that silently stopped could not be replayed.
    fn push_action(&mut self, action: Action) {
        assert!(
            self.n_actions < MAX_ACTIONS,
            "a deal has more than {MAX_ACTIONS} actions (MAX_ACTIONS in game.rs): the limit \
             must be raised"
        );
        // The slot of an action is below 160 and fits a byte.
        self.actions[self.n_actions] = action.slot() as u8;
        self.n_actions += 1;
    }

    fn bid(&mut self, bid: Option<Contract>) {
        self.bidding.call(bid);
        match self.bidding.winner() {
            Some((_, Contract::Klop)) => {
                // Klop: no declarer, no choice, no talon pick, no round.
                // The contract is public at once; forehand leads (spec 010,
                // criterion 6).
                self.contract = Some(Contract::Klop);
                self.log(EventKind::Contract(Contract::Klop), None);
                let play = PlayState::new(self.hands, self.dealer.next())
                    .expect("four separate hands of twelve")
                    .negative()
                    .with_trula(self.rules.trula_trick)
                    .with_gifts(self.talon);
                self.play = Some(play);
                self.phase = Phase::Play;
            }
            Some((declarer, _)) => {
                self.declarer = Some(declarer);
                self.phase = Phase::ContractChoice;
            }
            None => {}
        }
    }

    /// After a complete trick: the klop talon card (D160), and the early
    /// end of berač and valat (D163).
    fn after_trick(&mut self, trick: &Trick) {
        let Some(play) = &self.play else {
            return;
        };
        let number = play.trick_history().len();
        if let Some(gift) = play.gift(number) {
            self.push_event(Event {
                kind: EventKind::KlopTalon(gift),
                seat: None,
                trick: number as u8,
                position: 0,
            });
        }
        let declarer_took_it = self.declarer == Some(trick.winner);
        let ends = match self.contract {
            Some(Contract::Berac | Contract::OdprtiBerac) => declarer_took_it,
            Some(Contract::Valat | Contract::BarvniValat) => !declarer_took_it,
            _ => false,
        };
        if ends {
            self.phase = Phase::Over;
        } else if number == 1 && self.contract == Some(Contract::OdprtiBerac) {
            // Odprti berač: the declarer lays its hand open (criterion 49).
            self.hand_shown = true;
            self.push_event(Event {
                kind: EventKind::HandShown,
                seat: self.declarer,
                trick: 1,
                position: 0,
            });
        }
    }

    fn hand(&self, seat: Seat) -> CardSet {
        match &self.play {
            Some(play) => play.hand(seat),
            None => self.hands[seat.index()],
        }
    }

    /// The packet size of the named contract; it stays after a raise to
    /// barvni valat.
    fn packet_size(&self) -> Option<usize> {
        self.chosen?.packet_size()
    }

    fn called_king(&self) -> Option<Card> {
        self.called.map(|suit| Card::court(suit, Rank::Kralj))
    }

    /// The talon is face up from the talon pick on, in the six normal
    /// contracts, and stays so after a raise to barvni valat. In klop and
    /// the other high contracts it is never shown as a whole (in klop its
    /// cards are turned one by one, see [`PublicView::klop_talon`]).
    fn talon_shown(&self) -> bool {
        self.chosen.is_some_and(Contract::is_normal)
            && matches!(
                self.phase,
                Phase::TalonPick
                    | Phase::Discard
                    | Phase::Announcements
                    | Phase::Play
                    | Phase::Over
            )
    }

    fn talon_set(&self) -> CardSet {
        self.talon.iter().copied().collect()
    }

    fn taken_cards(&self) -> CardSet {
        let cards = self
            .packet_size()
            .zip(self.taken)
            .and_then(|(size, packet)| talon::packet_cards(&self.talon, size, packet));
        cards.unwrap_or(&[]).iter().copied().collect()
    }

    fn tricks(&self) -> &[Trick] {
        match &self.play {
            Some(play) => play.trick_history(),
            None => &[],
        }
    }
}

/// The public state: what all four seats see. See [`Game::public`].
///
/// `Debug` is written by hand and prints the public state only. A derived
/// one would print the whole `Game` behind the view, hands included.
#[derive(Clone, Copy)]
pub struct PublicView<'a> {
    game: &'a Game,
}

impl fmt::Debug for PublicView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PublicView")
            .field("phase", &self.phase())
            .field("to_act", &self.to_act())
            .field("dealer", &self.dealer())
            .field("bids", &self.bids())
            .field("declarer", &self.declarer())
            .field("contract", &self.contract())
            .field("called_suit", &self.called_suit())
            .field("talon", &self.talon())
            .field("taken_packet", &self.taken_packet())
            .field("discards_made", &self.discards_made())
            .field("shown_discards", &self.shown_discards())
            .field("partner", &self.partner())
            .field("sides", &Seat::ALL.map(|seat| self.side_of(seat)))
            .field("announced", &Bonus::ALL.map(|bonus| self.announced(bonus)))
            .field(
                "kontra_levels",
                &Target::ALL.map(|target| self.kontra_level(target)),
            )
            .field("tricks", &self.tricks())
            .field("current_trick", &self.current_trick())
            .field("leader", &self.leader())
            .field("hand_sizes", &Seat::ALL.map(|seat| self.hand_size(seat)))
            .finish()
    }
}

impl<'a> PublicView<'a> {
    pub fn phase(&self) -> Phase {
        self.game.phase
    }

    /// The seat that acts next, or `None` when the deal is over.
    pub fn to_act(&self) -> Option<Seat> {
        self.game.to_act()
    }

    pub fn dealer(&self) -> Seat {
        self.game.dealer
    }

    /// The seat after the dealer. It has the highest priority in the
    /// bidding and leads the first trick.
    pub fn forehand(&self) -> Seat {
        self.game.dealer.next()
    }

    /// The public events of the deal so far, in the order they happened.
    /// The first is always [`EventKind::Start`]. The tokens of the encoding
    /// are these events, one token each.
    pub fn events(&self) -> &'a [Event] {
        &self.game.events[..self.game.n_events]
    }

    /// True once the called king has been played to a trick.
    pub fn called_king_played(&self) -> bool {
        self.game.called_king_played
    }

    /// The calls of the auction, in order.
    pub fn bids(&self) -> &'a [BidEvent] {
        self.game.bidding.calls()
    }

    pub fn has_passed(&self, seat: Seat) -> bool {
        self.game.bidding.has_passed(seat)
    }

    /// The highest bid so far and its seat.
    pub fn highest_bid(&self) -> Option<(Seat, Contract)> {
        self.game.bidding.highest()
    }

    /// The winner of the auction, once it is over.
    pub fn declarer(&self) -> Option<Seat> {
        self.game.declarer
    }

    /// The bid that won the auction.
    pub fn winning_bid(&self) -> Option<Contract> {
        self.game.bidding.winner().map(|(_, bid)| bid)
    }

    /// The contract the declarer plays: the winning bid or a higher one.
    pub fn contract(&self) -> Option<Contract> {
        self.game.contract
    }

    pub fn called_suit(&self) -> Option<Suit> {
        self.game.called
    }

    /// The king of the called suit.
    pub fn called_king(&self) -> Option<Card> {
        self.game.called_king()
    }

    /// The six talon cards in the order they lie, once they are shown.
    pub fn talon(&self) -> Option<[Card; 6]> {
        self.game.talon_shown().then_some(self.game.talon)
    }

    /// Cards per talon packet (3, 2 or 1), once the contract is named.
    pub fn packet_size(&self) -> Option<usize> {
        self.game.packet_size()
    }

    /// The cards of a talon packet in the talon's order, once the talon is
    /// shown. `None` if the contract has no packet with this index.
    pub fn packet(&self, packet: Packet) -> Option<&'a [Card]> {
        if !self.game.talon_shown() {
            return None;
        }
        talon::packet_cards(&self.game.talon, self.game.packet_size()?, packet)
    }

    /// The packet the declarer took.
    pub fn taken_packet(&self) -> Option<Packet> {
        self.game.taken
    }

    /// The cards of the packet the declarer took. Empty before that.
    pub fn taken_cards(&self) -> CardSet {
        self.game.taken_cards()
    }

    /// How many cards the declarer has put down.
    pub fn discards_made(&self) -> usize {
        self.game.discards.len() as usize
    }

    /// The discarded taroks: they are shown to all (S14 a). The other
    /// discards are hidden.
    pub fn shown_discards(&self) -> CardSet {
        self.game.discards & CardSet::TAROKS
    }

    /// True once the talon is shown and the called king lies in it.
    pub fn king_in_talon(&self) -> bool {
        self.game.talon_shown()
            && self
                .called_king()
                .is_some_and(|king| self.game.talon.contains(&king))
    }

    /// What everyone knows about the partner.
    pub fn partner(&self) -> PublicPartner {
        let Some(contract) = self.game.contract else {
            return PublicPartner::NotKnown;
        };
        // Klop has no declarer and no teams: nobody is a partner, and nobody
        // is known as an opponent (spec 010).
        if contract == Contract::Klop {
            return PublicPartner::NotKnown;
        }
        if !contract.calls_king() || self.king_in_talon() {
            return PublicPartner::Alone;
        }
        // Reading 3 of spec 009, with D147, D148 and D150: the called
        // king was played, it lies in the talon (above), or the round of
        // announcements showed who holds it (`Game::shows`).
        if !self.game.called_king_played && !self.game.partner_shown {
            // Or the round showed all three other seats as opponents: no
            // seat is left to be the partner (D150).
            let all_three = Seat::ALL.into_iter().all(|seat| {
                self.game.declarer == Some(seat) || self.game.shown_opponents[seat.index()]
            });
            return if all_three {
                PublicPartner::Alone
            } else {
                PublicPartner::NotKnown
            };
        }
        match self.game.partner {
            Some(partner) => PublicPartner::With(partner),
            None => PublicPartner::Alone,
        }
    }

    /// What everyone knows about the side of `seat`: `Some(true)` the
    /// declarer's side, `Some(false)` the opponents', `None` not known.
    ///
    /// The declarer's own side is always known. The other seats' sides
    /// are known once the partner is public or the declarer is publicly
    /// alone ([`PublicView::partner`]). Before that a single seat can be
    /// known as an opponent: it said kontra or sub on the game or on a
    /// bonus the declarer announced (D150), or re or mort on a bonus of a
    /// seat shown as an opponent (D151). Only an opponent may.
    pub fn side_of(&self, seat: Seat) -> Option<bool> {
        if self.game.declarer == Some(seat) {
            return Some(true);
        }
        match self.partner() {
            PublicPartner::With(partner) => Some(partner == seat),
            PublicPartner::Alone => Some(false),
            PublicPartner::NotKnown => self.game.shown_opponents[seat.index()].then_some(false),
        }
    }

    /// The seat that announced a bonus in the round of announcements.
    pub fn announced(&self, bonus: Bonus) -> Option<Seat> {
        self.game.round.announced(bonus)
    }

    /// Could the seat to speak take `action` in the round of announcements
    /// if it held the called king (`king`) and the pagat (`pagat`), or if it
    /// did not? Read from the public state alone, so every seat can ask it
    /// (spec 029: an entered deal does not know the other hands). False
    /// outside the round.
    pub fn could_say(&self, action: Action, king: bool, pagat: bool) -> bool {
        let game = self.game;
        if game.phase != Phase::Announcements {
            return false;
        }
        match action {
            Action::BarvniValat => game.may_raise(),
            Action::Announce(Bonus::PagatUltimo) => {
                pagat
                    && !game.contract.is_some_and(Contract::is_high)
                    && game.round.announced(Bonus::PagatUltimo).is_none()
            }
            _ => game
                .round_actions_of(game.round.speaker(), king)
                .contains(action),
        }
    }

    /// The kontra level of the game or of a bonus: 0 none, 1 kontra, 2 re,
    /// 3 sub, 4 mort.
    pub fn kontra_level(&self, target: Target) -> u8 {
        self.game.round.level(target)
    }

    /// The finished tricks, first to last.
    pub fn tricks(&self) -> &'a [Trick] {
        self.game.tricks()
    }

    /// The cards on the table, in the order of play.
    pub fn current_trick(&self) -> &'a [Card] {
        match &self.game.play {
            Some(play) => play.current_trick(),
            None => &[],
        }
    }

    /// The seat that led the current trick; after a finished trick, its
    /// winner. `None` before the play.
    pub fn leader(&self) -> Option<Seat> {
        self.game.play.as_ref().map(PlayState::leader)
    }

    /// The cards of the tricks a seat has won.
    pub fn tricks_won(&self, seat: Seat) -> CardSet {
        match &self.game.play {
            Some(play) => play.pile(seat),
            None => CardSet::EMPTY,
        }
    }

    /// Klop: the talon cards given to tricks so far, each turned after the
    /// fourth card of its trick (D160). Empty in every other contract.
    pub fn klop_talon(&self) -> CardSet {
        match &self.game.play {
            Some(play) => play.gifts_given(),
            None => CardSet::EMPTY,
        }
    }

    /// The klop talon card given to trick `trick` (1 to 12), once given.
    pub fn klop_gift(&self, trick: usize) -> Option<Card> {
        self.game.play.as_ref().and_then(|play| play.gift(trick))
    }

    /// Each seat's radelci at the start of the deal, by seat index. They
    /// are public (spec 010, criterion 31).
    pub fn radelci(&self) -> [u8; 4] {
        self.game.radelci
    }

    /// The rule switches of the game. Public: every seat knows the rules.
    pub fn rules(&self) -> Rules {
        self.game.rules
    }

    /// Odprti berač: the declarer's cards, open to all from the end of the
    /// first trick to the end of the deal (spec 010, criterion 49). `None`
    /// before that and in every other contract.
    pub fn shown_hand(&self) -> Option<CardSet> {
        let declarer = self.game.declarer?;
        self.game.hand_shown.then(|| self.game.hand(declarer))
    }

    /// How many cards a seat holds.
    pub fn hand_size(&self, seat: Seat) -> u32 {
        self.game.hand(seat).len()
    }
}

/// What one seat sees besides the public state. See [`Game::private`].
///
/// `Debug` is written by hand and prints the seat, its hand and its own
/// discards. Nothing of another seat.
#[derive(Clone, Copy)]
pub struct PrivateView<'a> {
    game: &'a Game,
    seat: Seat,
}

impl fmt::Debug for PrivateView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrivateView")
            .field("seat", &self.seat())
            .field("hand", &self.hand())
            .field("discards", &self.discards())
            .finish()
    }
}

impl PrivateView<'_> {
    pub fn seat(&self) -> Seat {
        self.seat
    }

    /// The cards the seat holds.
    pub fn hand(&self) -> CardSet {
        self.game.hand(self.seat)
    }

    /// The cards the seat has put down: all of them for the declarer,
    /// nothing for anyone else.
    pub fn discards(&self) -> CardSet {
        if self.game.declarer == Some(self.seat) {
            self.game.discards
        } else {
            CardSet::EMPTY
        }
    }

    /// True if this seat is the declarer's partner: it held the called king
    /// when the king was called. The seat itself knows that from its hand,
    /// long before the others do.
    pub fn is_called_partner(&self) -> bool {
        self.game.partner == Some(self.seat)
    }

    /// Is `other` on the declarer's side, as far as this seat knows?
    /// `None` if it cannot know: the partner is hidden, `other` is neither
    /// the declarer nor this seat nor shown as an opponent, and this seat
    /// does not hold the called king (spec 009, criterion 15, D150).
    pub fn knows_side_of(&self, other: Seat) -> Option<bool> {
        self.game.side_known_to(self.seat, other)
    }
}

/// Everything about the deal, hidden things included. See [`Game::full`].
/// Its `Debug` prints the whole game. So does the `Debug` of [`Game`].
#[derive(Clone, Copy, Debug)]
pub struct FullView<'a> {
    game: &'a Game,
}

impl FullView<'_> {
    /// The cards each seat holds now.
    pub fn hands(&self) -> [CardSet; 4] {
        Seat::ALL.map(|seat| self.game.hand(seat))
    }

    pub fn hand(&self, seat: Seat) -> CardSet {
        self.game.hand(seat)
    }

    /// The six talon cards in the order they lie, shown or not.
    pub fn talon(&self) -> [Card; 6] {
        self.game.talon
    }

    /// The true partner: the seat that held the called king when it was
    /// called. `None` before the call, in a solo, when the declarer held
    /// the king and when the king lay in the talon.
    pub fn partner(&self) -> Option<Seat> {
        self.game.partner
    }

    /// True for the declarer and the true partner.
    pub fn on_declarer_side(&self, seat: Seat) -> bool {
        self.game.on_declarer_side(seat)
    }

    /// All discards, the hidden ones too.
    pub fn discards(&self) -> CardSet {
        self.game.discards
    }

    /// Every action taken so far, in order, the hidden discards included.
    /// Replaying them on the same deal with the same dealer gives this
    /// game again.
    pub fn actions(&self) -> impl Iterator<Item = Action> + '_ {
        // Every stored slot is the slot of an action: nothing is dropped.
        self.action_slots()
            .iter()
            .filter_map(|&slot| Action::from_slot(usize::from(slot)))
    }

    /// The slots of the actions taken so far (`docs/encoding.md` section 5).
    pub fn action_slots(&self) -> &[u8] {
        &self.game.actions[..self.game.n_actions]
    }

    /// The talon cards the declarer did not take. All six before the pick.
    pub fn talon_rest(&self) -> CardSet {
        self.game.talon_set() - self.game.taken_cards()
    }

    /// True if the rest of the talon has gone to the declarer. Two ways:
    ///
    /// - The called king lay in the talon, the declarer took its packet,
    ///   played the king and won that trick (S12 a).
    /// - The declarer's side took all twelve tricks (D133, see below).
    ///   This is known only after the last trick.
    pub fn talon_rest_won(&self) -> bool {
        // D133 (spec 013, criterion 16): "In case of valat, the declarer
        // gets the packet he did not pick so he did not lose the mond".
        // Only the declarer's own valat: when the opponents take all
        // twelve, the packets stay with them.
        // Spec 010, criterion 20: in berač, solo brez and valat nobody takes
        // from the talon, and it counts for the opponents, all twelve tricks
        // or not.
        if self.game.contract.is_some_and(Contract::is_high) {
            return false;
        }
        let tricks = self.game.tricks();
        if tricks.len() == TRICKS
            && tricks
                .iter()
                .all(|trick| self.on_declarer_side(trick.winner))
        {
            return true;
        }
        let Some(king) = self.game.called_king() else {
            return false;
        };
        self.game.taken_cards().contains(king)
            && self
                .game
                .tricks()
                .iter()
                .find(|trick| trick.cards.contains(&king))
                .is_some_and(|trick| Some(trick.winner) == self.game.declarer)
    }

    /// The cards that count for the declarer's side so far: the tricks of
    /// the declarer and the partner, the discards, and the rest of the
    /// talon if it was won (see [`FullView::talon_rest_won`]).
    pub fn declarer_pile(&self) -> CardSet {
        let mut pile = self.game.discards;
        for trick in self.game.tricks() {
            if self.on_declarer_side(trick.winner) {
                pile = pile | trick.cards.into_iter().collect();
            }
        }
        if self.talon_rest_won() {
            pile = pile | self.talon_rest();
        }
        pile
    }

    /// The cards that count for the opponents so far: their tricks, and
    /// from the talon pick on the rest of the talon unless the declarer
    /// won it.
    pub fn opponents_pile(&self) -> CardSet {
        let mut pile = CardSet::EMPTY;
        for trick in self.game.tricks() {
            if !self.on_declarer_side(trick.winner) {
                pile = pile | trick.cards.into_iter().collect();
            }
        }
        // The talon goes to the opponents from the pick on, and in the high
        // contracts, where nobody takes from it, from the start (spec 010,
        // criterion 20). Klop has no opponents: the talon goes to the
        // tricks there.
        let high = self.game.contract.is_some_and(Contract::is_high);
        if (self.game.taken.is_some() || high) && !self.talon_rest_won() {
            pile = pile | self.talon_rest();
        }
        pile
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Game {
        Game::from_seed(0, Seat::ALL[0])
    }

    /// The logs take exactly their limit.
    #[test]
    fn the_logs_have_room_up_to_their_limits() {
        let mut game = fresh();
        // The start event is there from the beginning.
        for _ in 1..MAX_EVENTS {
            game.push_event(START);
        }
        assert_eq!(game.n_events, MAX_EVENTS);
        for _ in 0..MAX_ACTIONS {
            game.push_action(Action::Pass);
        }
        assert_eq!(game.n_actions, MAX_ACTIONS);
    }

    /// A full event log is a panic that names the limit, not a log that
    /// silently stops (spec 006, review item D11).
    #[test]
    #[should_panic(expected = "more than 128 public events")]
    fn the_event_log_panics_when_it_is_full() {
        let mut game = fresh();
        for _ in 0..MAX_EVENTS {
            game.push_event(START);
        }
    }

    #[test]
    #[should_panic(expected = "more than 192 actions")]
    fn the_action_history_panics_when_it_is_full() {
        let mut game = fresh();
        for _ in 0..=MAX_ACTIONS {
            game.push_action(Action::Pass);
        }
    }
}
