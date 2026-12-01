//! What the user's seat may see during a deal (spec 019, criterion 5;
//! D94): the engine's public view and the seat's own private view, and
//! nothing else. No other hand, no hidden discard, no unshown talon card,
//! no bot state. Cards are card indices (`docs/encoding.md` section 1),
//! seats are engine seats 0 to 3.

use serde::Serialize;
use tarok_engine::{Bonus, CardSet, EventKind, Game, Packet, Phase, PublicPartner, Seat, Target};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventView {
    pub kind: &'static str,
    pub seat: Option<u8>,
    pub trick: u8,
    pub position: u8,
    /// The card, contract, suit, packet, bonus or target index of the event.
    pub value: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrickView {
    pub leader: u8,
    /// The four cards in the order of play; `cards[i]` is seat `leader + i`.
    pub cards: [u8; 4],
    pub winner: u8,
    /// Klop: the talon card given to this trick (D160).
    pub gift: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayedView {
    pub seat: u8,
    pub card: u8,
}

/// The user's view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserView {
    pub phase: &'static str,
    pub to_act: Option<u8>,
    pub user_seat: u8,
    pub dealer: u8,
    pub forehand: u8,
    /// The user's cards.
    pub hand: Vec<u8>,
    pub hand_sizes: [u32; 4],
    /// The public events so far, in order.
    pub events: Vec<EventView>,
    pub declarer: Option<u8>,
    /// The contract index: klop 0, tri 1, … valat 11.
    pub contract: Option<u8>,
    pub called_king: Option<u8>,
    /// The six talon cards, only once the engine shows them.
    pub talon: Option<Vec<u8>>,
    pub packet_size: Option<u8>,
    pub taken_packet: Option<u8>,
    /// Discarded taroks, shown to all (S14 a).
    pub shown_discards: Vec<u8>,
    /// The user's own discards, when the user is the declarer.
    pub own_discards: Vec<u8>,
    pub discards_made: u8,
    /// The partner once the engine makes it public.
    pub partner: Option<u8>,
    /// The declarer is publicly alone.
    pub alone: bool,
    /// Each seat's side as far as all know: true the declarer's side.
    pub sides: [Option<bool>; 4],
    /// The user holds the called king (the user's own knowledge).
    pub user_is_partner: bool,
    /// Who announced each bonus (trula, kralji, kralj ultimo, pagat ultimo, valat).
    pub announced: [Option<u8>; 5],
    /// Kontra level per target (game, then the five bonuses): 0 to 4.
    pub kontra: [u8; 6],
    pub tricks: Vec<TrickView>,
    pub current: Vec<PlayedView>,
    pub leader: Option<u8>,
    pub tricks_taken: [u8; 4],
    pub radelci: [u8; 4],
    /// Odprti berač only (off in Default).
    pub shown_hand: Option<Vec<u8>>,
}

pub fn cards(set: CardSet) -> Vec<u8> {
    set.iter().map(|c| c.index()).collect()
}

pub fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Bidding => "bidding",
        Phase::ContractChoice => "contractChoice",
        Phase::KingCall => "kingCall",
        Phase::TalonPick => "talonPick",
        Phase::Discard => "discard",
        Phase::Announcements => "announcements",
        Phase::Play => "play",
        Phase::Over => "over",
    }
}

fn seat(s: Seat) -> u8 {
    s.index() as u8
}

fn event(kind: EventKind) -> (&'static str, Option<u8>) {
    match kind {
        EventKind::Start => ("start", None),
        EventKind::Bid(None) => ("pass", None),
        EventKind::Bid(Some(c)) => ("bid", Some(c.index() as u8)),
        EventKind::Contract(c) => ("contract", Some(c.index() as u8)),
        EventKind::King(s) => ("king", Some(s.index())),
        EventKind::TalonShown(c) => ("talonShown", Some(c.index())),
        EventKind::TalonTaken(p) => ("talonTaken", Some(p.index() as u8)),
        EventKind::DiscardShown(c) => ("discardShown", Some(c.index())),
        EventKind::Announce(b) => ("announce", Some(b.index() as u8)),
        EventKind::Kontra(t) => ("kontra", Some(t.index() as u8)),
        EventKind::KlopTalon(c) => ("klopTalon", Some(c.index())),
        EventKind::BarvniValat => ("barvniValat", None),
        EventKind::HandShown => ("handShown", None),
        EventKind::Play(c) => ("play", Some(c.index())),
    }
}

impl UserView {
    /// The view of `user` in `game`. Reads only `game.public()` and
    /// `game.private(user)`.
    pub fn of(game: &Game, user: Seat) -> UserView {
        let public = game.public();
        let own = game.private(user);
        let (partner, alone) = match public.partner() {
            PublicPartner::NotKnown => (None, false),
            PublicPartner::Alone => (None, true),
            PublicPartner::With(s) => (Some(seat(s)), false),
        };
        let tricks = public
            .tricks()
            .iter()
            .enumerate()
            .map(|(i, t)| TrickView {
                leader: seat(t.leader),
                cards: t.cards.map(|c| c.index()),
                winner: seat(t.winner),
                gift: public.klop_gift(i + 1).map(|c| c.index()),
            })
            .collect::<Vec<_>>();
        let current = match public.leader() {
            Some(leader) => public
                .current_trick()
                .iter()
                .enumerate()
                .map(|(k, c)| PlayedView {
                    seat: seat(leader.plus(k)),
                    card: c.index(),
                })
                .collect(),
            None => Vec::new(),
        };
        let mut tricks_taken = [0u8; 4];
        for t in public.tricks() {
            tricks_taken[t.winner.index()] += 1;
        }
        UserView {
            phase: phase_name(public.phase()),
            to_act: public.to_act().map(seat),
            user_seat: seat(user),
            dealer: seat(public.dealer()),
            forehand: seat(public.forehand()),
            hand: cards(own.hand()),
            hand_sizes: Seat::ALL.map(|s| public.hand_size(s)),
            events: public
                .events()
                .iter()
                .map(|e| {
                    let (kind, value) = event(e.kind);
                    EventView {
                        kind,
                        seat: e.seat.map(seat),
                        trick: e.trick,
                        position: e.position,
                        value,
                    }
                })
                .collect(),
            declarer: public.declarer().map(seat),
            contract: public.contract().map(|c| c.index() as u8),
            called_king: public.called_king().map(|c| c.index()),
            talon: public
                .talon()
                .map(|t| t.iter().map(|c| c.index()).collect()),
            packet_size: public.packet_size().map(|n| n as u8),
            taken_packet: public.taken_packet().map(|p: Packet| p.index() as u8),
            shown_discards: cards(public.shown_discards()),
            own_discards: cards(own.discards()),
            discards_made: public.discards_made() as u8,
            partner,
            alone,
            sides: Seat::ALL.map(|s| public.side_of(s)),
            user_is_partner: own.is_called_partner(),
            announced: Bonus::ALL.map(|b| public.announced(b).map(seat)),
            kontra: Target::ALL.map(|t| public.kontra_level(t)),
            tricks,
            current,
            leader: public.leader().map(seat),
            tricks_taken,
            radelci: public.radelci(),
            shown_hand: public.shown_hand().map(cards),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a view serialises")
    }
}
