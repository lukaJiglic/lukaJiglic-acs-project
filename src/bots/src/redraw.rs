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

use std::collections::HashMap;

use tarok_engine::encode::inference::{shown_voids, suit_cards};
use tarok_engine::talon::NEVER_DISCARDED;
use tarok_engine::trick::{legal_cards, winner_so_far};
use tarok_engine::{Action, Card, CardSet, Deal, EventKind, Game, Seat};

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
fn shown(game: &Game) -> CardSet {
    let mut set = CardSet::EMPTY;
    for event in game.public().events() {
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
    if let Some(open) = game.public().shown_hand() {
        set = set | open;
    }
    set
}

/// The cards hidden from `seat` (see the module text).
pub fn hidden(game: &Game, seat: Seat) -> CardSet {
    let public = game.public();
    let private = game.private(seat);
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
    (CardSet::FULL - own - shown(game)) | taken_unknown
}

/// The cards each seat cannot hold now by the duty to beat and the pagat
/// rule of klop and berač (`trick::legal_cards_negative`). Empty in the
/// other contracts. A card is banned only if holding it would have made
/// the card the seat played illegal, so the bans are sound.
pub fn negative_bans(game: &Game) -> [CardSet; 4] {
    let public = game.public();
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
                    winner_so_far(&with_played) != i
                        && winner_so_far(&with_x) == i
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
    game: &'a Game,
    /// The hidden cards, grouped by the places they may take (a bit per
    /// place).
    classes: Vec<(u8, Vec<Card>)>,
    /// The room of each place.
    room: [u8; PLACES],
    /// The cards that stay where they are, by place now.
    fixed: [CardSet; PLACES],
    /// Talon positions whose card is hidden.
    talon_slots: Vec<usize>,
    /// Count of fillings from class `i` on with room `r`, each class's own
    /// factorial left out (the same in every term).
    memo: HashMap<(usize, [u8; PLACES]), f64>,
}

impl<'a> Redrawer<'a> {
    pub fn new(game: &'a Game, seat: Seat) -> Redrawer<'a> {
        let public = game.public();
        let full = game.full();
        let hide = hidden(game, seat);
        let declarer = public.declarer();
        let taken = public.taken_cards();
        let voids = shown_voids(game);
        let bans = negative_bans(game);
        // Where each hidden card lies now.
        let mut now = [CardSet::EMPTY; PLACES];
        for s in Seat::ALL {
            now[s.index()] = full.hand(s) & hide;
        }
        now[DISCARDS] = full.discards() & hide;
        let talon = full.talon();
        let talon_slots: Vec<usize> = (0..talon.len())
            .filter(|&i| hide.contains(talon[i]) && !taken.contains(talon[i]))
            .collect();
        now[TALON] = talon_slots.iter().map(|&i| talon[i]).collect();
        let room = now.map(|set| set.len() as u8);
        let fixed = [
            full.hand(Seat::ALL[0]) - hide,
            full.hand(Seat::ALL[1]) - hide,
            full.hand(Seat::ALL[2]) - hide,
            full.hand(Seat::ALL[3]) - hide,
            full.discards() - hide,
            CardSet::EMPTY,
        ];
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
            game,
            classes,
            room,
            fixed,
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
    /// on it, if every action is legal and the public events agree.
    fn rebuild(&self, filling: &Filling) -> Option<(Game, Deal)> {
        let game = self.game;
        let public = game.public();
        let full = game.full();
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
        let mut talon = full.talon();
        for (&slot, &card) in self.talon_slots.iter().zip(&filling[TALON]) {
            talon[slot] = card;
        }
        let deal = Deal::new(hands, talon).ok()?;
        let mut new = Game::with_rules(&deal, public.dealer(), public.radelci(), public.rules());
        // The hidden discards in the order they were put down, renamed one
        // to one to the drawn ones.
        let mut drawn = filling[DISCARDS].iter();
        for action in full.actions() {
            let action = match action {
                Action::Discard(card) if !self.fixed[DISCARDS].contains(card) => {
                    Action::Discard(*drawn.next()?)
                }
                other => other,
            };
            new.apply(action).ok()?;
        }
        (new.public().events() == public.events()).then_some((new, deal))
    }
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
