//! The redraw of hidden cards (spec 033, criteria 1 to 3; reading 1).
//!
//! From a game and a seat, a game at the same point in which the seat knows
//! exactly what it knows in the true game, with the cards hidden from it
//! dealt again at random. It is the base of the decision loss (E2), the
//! fixed test hands (E4), the user's games (E5) and the playout bot (D251).
//!
//! **The hidden cards** are the cards the seat has not seen, and the cards
//! of the packet the declarer took that are neither played nor shown as a
//! discard: the seat saw them turned up but does not know whether each is
//! still in the declarer's hand or among the hidden discards.
//!
//! **The places** of the hidden cards are where they lie now: each other
//! seat's hand, the hidden discards (for a seat that is not the declarer)
//! and the talon cards not yet turned up. Each place keeps its count.
//!
//! **What the play rules out**: a seat that did not follow a suit (or did
//! not trump) holds none of it ([`shown_voids`]); in klop and berač, a
//! seat that played under the winning card held no legal card that beats
//! it, and a seat that played the pagat held no other legal card
//! ([`negative_bans`]); a hidden discard is never
//! a tarok or a card that may not be put down; a taken packet card is in
//! the declarer's hand or among the discards; no other card is.
//!
//! **The draw is exact.** The hidden cards fall into classes by the places
//! they may take. The number of ways to fill the places is counted class by
//! class (a small recursion over the places' remaining room), and each
//! class's split over the places is drawn with its share of that count;
//! then the cards are shuffled within their class. That is a uniform draw
//! over every filling the rules above allow. The deal before the first bid
//! is then rebuilt and every action of the true game replayed on it (a
//! hidden discard renamed to a drawn one). A draw is kept only if every
//! action is legal and the public events are the same, so the kept draw is
//! uniform over the states that agree with what the seat saw: a deal and,
//! for an opponent of the declarer, which cards were put down. A deal with
//! more such choices weighs more, as it should.
//!
//! **Only the seat's view is read** (spec 033, criterion 16): the public
//! view and the seat's own private view, so the playout bot can redraw at
//! its own decisions ([`Redrawer::from_view`]). The actions are rebuilt
//! from the public events: a seat's turn in the round of announcements is
//! its announcements and kontras, then "done"; the hidden discards are the
//! seat's own (the declarer) or the drawn ones. The file names the game
//! only to build and replay the redrawn ones; it never reads another
//! seat's hand from a game it is given.

use std::collections::HashMap;

use tarok_engine::encode::inference::{shown_voids_views, suit_cards};
use tarok_engine::game::{PrivateView, PublicView};
use tarok_engine::talon::NEVER_DISCARDED;
use tarok_engine::trick::{legal_cards, winner_so_far_under};
use tarok_engine::{Action, Card, CardSet, Deal, EventKind, Game, Phase, Seat};

use crate::random::mix;

/// Draws before giving up. A draw fails only on a rule the classes do not
/// hold: what the round of announcements says about the called king and
/// the pagat. That costs a few tries at most.
pub const TRIES: u32 = 200;

/// A redrawn game.
#[derive(Clone, Debug)]
pub struct Redraw {
    /// The game at the same point, on the redrawn deal.
    pub game: Game,
    /// The redrawn deal, before the first bid.
    pub deal: Deal,
    /// Draws made, the kept one included.
    pub tries: u32,
}

/// No draw agreed with the public play within the tries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoDraw;

impl std::fmt::Display for NoDraw {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("no redraw agreed with the public play")
    }
}

impl std::error::Error for NoDraw {}

/// SplitMix64 on a stream number.
struct Stream(u64);

impl Stream {
    fn new(stream: u64) -> Stream {
        Stream(mix(stream ^ 0x2ED2_A3B0_0000_0033))
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    /// A number in `0..n`, by rejection (no bias).
    fn below(&mut self, n: u64) -> u64 {
        let zone = u64::MAX - u64::MAX % n;
        loop {
            let x = self.next();
            if x < zone {
                return x % n;
            }
        }
    }

    /// A float in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn shuffle(&mut self, cards: &mut [Card]) {
        for i in (1..cards.len()).rev() {
            let j = self.below(i as u64 + 1) as usize;
            cards.swap(i, j);
        }
    }
}

/// The places: seats 0 to 3, the hidden discards, the talon.
const DISCARDS: usize = 4;
const TALON: usize = 5;
const PLACES: usize = 6;

/// Every card publicly shown so far: played, turned up from the talon,
/// shown as a discard, and the open hand of odprti berač.
fn shown(public: PublicView<'_>) -> CardSet {
    let mut set = CardSet::EMPTY;
    for event in public.events() {
        match event.kind {
            EventKind::Play(card)
            | EventKind::TalonShown(card)
            | EventKind::DiscardShown(card)
            | EventKind::KlopTalon(card) => {
                set.insert(card);
            }
            _ => {}
        }
    }
    if let Some(open) = public.shown_hand() {
        set = set | open;
    }
    set
}

/// The cards hidden from `seat` (see the module text).
pub fn hidden(game: &Game, seat: Seat) -> CardSet {
    hidden_from_view(game.public(), game.private(seat))
}

/// The cards hidden from the seat of `private`.
pub fn hidden_from_view(public: PublicView<'_>, private: PrivateView<'_>) -> CardSet {
    let mut played = CardSet::EMPTY;
    let mut shown_discards = CardSet::EMPTY;
    for event in public.events() {
        match event.kind {
            EventKind::Play(card) => {
                played.insert(card);
            }
            EventKind::DiscardShown(card) => {
                shown_discards.insert(card);
            }
            _ => {}
        }
    }
    let own = private.hand() | private.discards();
    let open = public.shown_hand().unwrap_or(CardSet::EMPTY);
    let taken_unknown = public.taken_cards() - played - shown_discards - own - open;
    (CardSet::FULL - own - shown(public)) | taken_unknown
}

/// The cards each seat cannot hold now by the duty to beat and the pagat
/// rule of klop and berač (`trick::legal_cards_negative`). Empty in the
/// other contracts. A card is banned only if holding it would have made
/// the card the seat played illegal, so the bans are sound.
pub fn negative_bans(public: PublicView<'_>) -> [CardSet; 4] {
    let mut out = [CardSet::EMPTY; 4];
    if !public.contract().is_some_and(|c| c.is_negative()) {
        return out;
    }
    let mut tricks: Vec<(Seat, Vec<Card>)> = public
        .tricks()
        .iter()
        .map(|t| (t.leader, t.cards.to_vec()))
        .collect();
    if let Some(leader) = public.leader() {
        tricks.push((leader, public.current_trick().to_vec()));
    }
    // Who takes a trick follows the trula rule in force (S40).
    let trula = public.rules().trula_trick;
    for (leader, cards) in tricks {
        for (i, &played) in cards.iter().enumerate() {
            let seat = leader.plus(i).index();
            let table = &cards[..i];
            let led = table.first().copied();
            for x in Card::all() {
                if x == played || x == Card::PAGAT {
                    continue;
                }
                // The pagat rule: with x in hand as well, the pagat would
                // not have been the only legal card.
                let pagat_rule = played == Card::PAGAT
                    && legal_cards(CardSet::single(Card::PAGAT) | CardSet::single(x), led)
                        .contains(x);
                // The duty to beat: x would have been legal with the played
                // card and would have taken the trick, which the played card
                // did not.
                let duty = i > 0 && {
                    let mut with_played = table.to_vec();
                    with_played.push(played);
                    let mut with_x = table.to_vec();
                    with_x.push(x);
                    winner_so_far_under(&with_played, trula) != i
                        && winner_so_far_under(&with_x, trula) == i
                        && legal_cards(CardSet::single(played) | CardSet::single(x), led)
                            .contains(x)
                };
                if pagat_rule || duty {
                    out[seat].insert(x);
                }
            }
        }
    }
    out
}

/// A filling of the places: the drawn cards of each place.
type Filling = [Vec<Card>; PLACES];

/// The redraw of one position: the classes and the count of fillings are
/// worked out once, then any number of draws are made.
pub struct Redrawer<'a> {
    public: PublicView<'a>,
    /// The hidden discards the seat made itself (the declarer), in card
    /// order. Their order among the discards does not matter: the discards
    /// are a set, and only the shown taroks are events.
    own_hidden_discards: Vec<Card>,
    /// The hidden cards, grouped by the places they may take (a bit per
    /// place).
    classes: Vec<(u8, Vec<Card>)>,
    /// The room of each place.
    room: [u8; PLACES],
    /// The cards that stay where they are, by place now.
    fixed: [CardSet; PLACES],
    /// The talon: the cards the seat has seen in their places.
    talon: [Option<Card>; 6],
    /// Talon positions whose card is hidden.
    talon_slots: Vec<usize>,
    /// Count of fillings from class `i` on with room `r`, each class's own
    /// factorial left out (the same in every term).
    memo: HashMap<(usize, [u8; PLACES]), f64>,
}

impl<'a> Redrawer<'a> {
    /// The redraw of the cards hidden from `seat` in `game`. It reads the
    /// game through the seat's views only ([`Redrawer::from_view`]).
    pub fn new(game: &'a Game, seat: Seat) -> Redrawer<'a> {
        Redrawer::from_view(game.public(), game.private(seat))
    }

    /// The redraw from what the seat of `own` sees: the public view and its
    /// own private view. This is all a bot has at its decision.
    pub fn from_view(public: PublicView<'a>, own: PrivateView<'a>) -> Redrawer<'a> {
        let seat = own.seat();
        let hide = hidden_from_view(public, own);
        let declarer = public.declarer();
        let taken = public.taken_cards();
        let voids = shown_voids_views(public);
        let bans = negative_bans(public);
        // The cards each seat holds that the seat sees: its own hand, and
        // the open hand of odprti berač.
        let open = public.shown_hand();
        let mut fixed = [CardSet::EMPTY; PLACES];
        for s in Seat::ALL {
            fixed[s.index()] = if s == seat {
                own.hand()
            } else if declarer == Some(s) {
                open.unwrap_or(CardSet::EMPTY)
            } else {
                CardSet::EMPTY
            };
        }
        fixed[DISCARDS] = own.discards() | public.shown_discards();
        let mut talon = [None; 6];
        if let Some(cards) = public.talon() {
            talon = cards.map(Some);
        } else {
            for (i, slot) in talon.iter_mut().enumerate() {
                *slot = public.klop_gift(i + 1);
            }
        }
        let talon_slots: Vec<usize> = (0..6).filter(|&i| talon[i].is_none()).collect();
        let mut room = [0u8; PLACES];
        for s in Seat::ALL {
            room[s.index()] = (public.hand_size(s) - fixed[s.index()].len()) as u8;
        }
        room[DISCARDS] = (public.discards_made() - fixed[DISCARDS].len() as usize) as u8;
        room[TALON] = talon_slots.len() as u8;
        let own_hidden_discards: Vec<Card> =
            (own.discards() - public.shown_discards()).iter().collect();
        let mut by_mask: HashMap<u8, Vec<Card>> = HashMap::new();
        for card in hide {
            let mut mask = 0u8;
            for s in Seat::ALL {
                let i = s.index();
                let void = (0..5).any(|k| voids[i][k] && suit_cards(k).contains(card))
                    || bans[i].contains(card);
                let packet_ok = !taken.contains(card) || declarer == Some(s);
                if room[i] > 0 && !void && packet_ok {
                    mask |= 1 << i;
                }
            }
            let discardable = !card.is_tarok() && !NEVER_DISCARDED.contains(card);
            if room[DISCARDS] > 0 && discardable {
                mask |= 1 << DISCARDS;
            }
            if room[TALON] > 0 && !taken.contains(card) {
                mask |= 1 << TALON;
            }
            by_mask.entry(mask).or_default().push(card);
        }
        let mut classes: Vec<(u8, Vec<Card>)> = by_mask.into_iter().collect();
        // A fixed order, so a stream gives the same draw every time.
        classes.sort_by_key(|(mask, cards)| (*mask, cards[0].index()));
        Redrawer {
            public,
            own_hidden_discards,
            classes,
            room,
            fixed,
            talon,
            talon_slots,
            memo: HashMap::new(),
        }
    }

    /// The splits of `size` cards over the places of `mask` within `room`,
    /// each with its weight 1 / (n_1! n_2! ...).
    fn splits(mask: u8, size: u8, room: [u8; PLACES]) -> Vec<([u8; PLACES], f64)> {
        fn go(
            p: usize,
            left: u8,
            mask: u8,
            room: &[u8; PLACES],
            cur: &mut [u8; PLACES],
            w: f64,
            out: &mut Vec<([u8; PLACES], f64)>,
        ) {
            if p == PLACES {
                if left == 0 {
                    out.push((*cur, w));
                }
                return;
            }
            if mask & (1 << p) == 0 {
                go(p + 1, left, mask, room, cur, w, out);
                return;
            }
            let mut wn = w;
            for n in 0..=left.min(room[p]) {
                if n > 0 {
                    wn /= f64::from(n);
                }
                cur[p] = n;
                go(p + 1, left - n, mask, room, cur, wn, out);
            }
            cur[p] = 0;
        }
        let mut out = Vec::new();
        go(0, size, mask, &room, &mut [0; PLACES], 1.0, &mut out);
        out
    }

    fn count(&mut self, i: usize, room: [u8; PLACES]) -> f64 {
        if i == self.classes.len() {
            return if room == [0; PLACES] { 1.0 } else { 0.0 };
        }
        if let Some(&v) = self.memo.get(&(i, room)) {
            return v;
        }
        let (mask, size) = (self.classes[i].0, self.classes[i].1.len() as u8);
        let mut total = 0.0;
        for (split, w) in Self::splits(mask, size, room) {
            let rest = std::array::from_fn(|p| room[p] - split[p]);
            total += w * self.count(i + 1, rest);
        }
        self.memo.insert((i, room), total);
        total
    }

    /// One filling of the places, uniform over those the rules allow.
    /// `None` if there is none.
    fn fill(&mut self, rng: &mut Stream) -> Option<Filling> {
        if self.count(0, self.room) <= 0.0 {
            return None;
        }
        let mut room = self.room;
        let mut out: Filling = Default::default();
        for i in 0..self.classes.len() {
            let (mask, size) = (self.classes[i].0, self.classes[i].1.len() as u8);
            let options: Vec<([u8; PLACES], f64)> = Self::splits(mask, size, room)
                .into_iter()
                .map(|(split, w)| {
                    let rest = std::array::from_fn(|p| room[p] - split[p]);
                    (split, w * self.count(i + 1, rest))
                })
                .filter(|(_, w)| *w > 0.0)
                .collect();
            let total: f64 = options.iter().map(|o| o.1).sum();
            let mut x = rng.unit() * total;
            let mut chosen = options.last()?.0;
            for (split, w) in &options {
                if x < *w {
                    chosen = *split;
                    break;
                }
                x -= w;
            }
            let mut cards = self.classes[i].1.clone();
            rng.shuffle(&mut cards);
            let mut it = cards.into_iter();
            for p in 0..PLACES {
                for _ in 0..chosen[p] {
                    out[p].push(it.next()?);
                }
                room[p] -= chosen[p];
            }
        }
        Some(out)
    }

    /// One redraw. The same `stream` gives the same draw.
    pub fn draw(&mut self, stream: u64) -> Result<Redraw, NoDraw> {
        let mut rng = Stream::new(stream);
        for attempt in 0..TRIES {
            let Some(mut filling) = self.fill(&mut rng) else {
                return Err(NoDraw);
            };
            rng.shuffle(&mut filling[TALON]);
            if let Some((game, deal)) = self.rebuild(&filling) {
                return Ok(Redraw {
                    game,
                    deal,
                    tries: attempt + 1,
                });
            }
        }
        Err(NoDraw)
    }

    /// The deal before the first bid for a filling, and the game replayed
    /// on it, if every action is legal and the game reaches the same point
    /// with the same public events.
    fn rebuild(&self, filling: &Filling) -> Option<(Game, Deal)> {
        let public = self.public;
        let place = |p: usize| -> CardSet { self.fixed[p] | filling[p].iter().copied().collect() };
        let mut hands = [0, 1, 2, 3].map(place);
        for event in public.events() {
            if let (EventKind::Play(card), Some(seat)) = (event.kind, event.seat) {
                hands[seat.index()].insert(card);
            }
        }
        let discards = place(DISCARDS);
        if let Some(declarer) = public.declarer() {
            let d = declarer.index();
            hands[d] = (hands[d] | discards) - public.taken_cards();
        }
        let mut talon = [Card::PAGAT; 6];
        for (i, card) in self.talon.iter().enumerate() {
            if let Some(card) = card {
                talon[i] = *card;
            }
        }
        for (&slot, &card) in self.talon_slots.iter().zip(&filling[TALON]) {
            talon[slot] = card;
        }
        let deal = Deal::new(hands, talon).ok()?;
        let mut new = Game::with_rules(&deal, public.dealer(), public.radelci(), public.rules());
        // The hidden discards: the seat's own, or the drawn ones.
        let hidden_discards: &[Card] = if self.own_hidden_discards.is_empty() {
            &filling[DISCARDS]
        } else {
            &self.own_hidden_discards
        };
        replay(&mut new, public, hidden_discards)?;
        Some((new, deal))
    }
}

/// The action that makes the public event `event`, outside the round of
/// announcements and the discards. `None` for an event no action makes.
fn action_of(event: EventKind) -> Option<Action> {
    Some(match event {
        EventKind::Bid(None) => Action::Pass,
        EventKind::Bid(Some(contract)) | EventKind::Contract(contract) => Action::Bid(contract),
        EventKind::King(suit) => Action::CallKing(suit),
        EventKind::TalonTaken(packet) => Action::TakePacket(packet),
        EventKind::Play(card) => Action::Play(card),
        _ => return None,
    })
}

/// Replays the public play of `public` on `new`, a game on a redrawn deal
/// at its start. The actions are rebuilt from the events: events the
/// engine makes by itself (the start, the talon turned up, the klop talon,
/// the open hand) are skipped; in the round of announcements the seat to
/// speak says the next event if it is its own announcement, kontra or
/// raise, and "done" otherwise (a seat gets another turn only after
/// another seat has said something, so this is exact); in the discards
/// the hidden ones go first, then the shown taroks. `None` as soon as an
/// action is illegal or an event differs.
fn replay(new: &mut Game, public: PublicView<'_>, hidden_discards: &[Card]) -> Option<()> {
    let target = public.events();
    let mut hidden = hidden_discards.iter();
    let mut checked = 0;
    // Far more actions than a deal has.
    for _ in 0..4 * tarok_engine::game::MAX_EVENTS {
        let events = new.public().events();
        let at = events.len();
        if at > target.len() || events[checked..] != target[checked..at] {
            return None;
        }
        checked = at;
        if at == target.len()
            && new.phase() == public.phase()
            && new.to_act() == public.to_act()
            && new.public().discards_made() == public.discards_made()
        {
            return Some(());
        }
        let next = target.get(at);
        let action = match new.phase() {
            Phase::Announcements => match next {
                Some(e) if e.seat.is_some() && e.seat == new.to_act() => match e.kind {
                    EventKind::Announce(bonus) => Action::Announce(bonus),
                    EventKind::Kontra(target) => Action::Kontra(target),
                    EventKind::BarvniValat => Action::BarvniValat,
                    _ => Action::Done,
                },
                _ => Action::Done,
            },
            Phase::Discard => match hidden.next() {
                Some(&card) => Action::Discard(card),
                None => match next?.kind {
                    EventKind::DiscardShown(card) => Action::Discard(card),
                    _ => return None,
                },
            },
            Phase::Over => return None,
            _ => action_of(next?.kind)?,
        };
        new.apply(action).ok()?;
    }
    None
}

/// Redraws the cards hidden from `seat` (reading 1 of spec 033). The same
/// `stream` gives the same draw. For many draws of one position, make one
/// [`Redrawer`] and call [`Redrawer::draw`].
pub fn redraw(game: &Game, seat: Seat, stream: u64) -> Result<Redraw, NoDraw> {
    Redrawer::new(game, seat).draw(stream)
}

/// A slow reference for the tests: every hidden card shuffled over every
/// hidden slot with no rule applied, kept only if the engine replays the
/// game on it with the same public events. Exact by construction, as it
/// leans on the engine alone; far too slow late in a deal.
pub fn redraw_by_rejection(
    game: &Game,
    seat: Seat,
    stream: u64,
    tries: u32,
) -> Result<Redraw, NoDraw> {
    let r = Redrawer::new(game, seat);
    let mut rng = Stream::new(stream ^ 0x0EF0_0000_0000_0001);
    let cards: Vec<Card> = r.classes.iter().flat_map(|c| c.1.iter().copied()).collect();
    for attempt in 0..tries {
        let mut pool = cards.clone();
        rng.shuffle(&mut pool);
        let mut it = pool.into_iter();
        let filling: Filling =
            std::array::from_fn(|p| (0..r.room[p]).filter_map(|_| it.next()).collect());
        if let Some((game, deal)) = r.rebuild(&filling) {
            return Ok(Redraw {
                game,
                deal,
                tries: attempt + 1,
            });
        }
    }
    Err(NoDraw)
}
