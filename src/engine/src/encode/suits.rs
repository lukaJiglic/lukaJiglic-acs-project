//! The canonical suit order of encoding version 2 (spec 034, D238).
//!
//! The rules treat the four suits alike: within each suit a higher card
//! index is a stronger card, red and black alike, and every suit has the
//! same card points. So a seat's view of a deal can name its suits in an
//! order that depends only on its own dealt hand. The network then never
//! sees which real suit is which, and what it learns for one suit holds for
//! all four. `tarok-c1` called the king of pik in 86.5% of its king calls
//! (spec 034, Results); in version 2 a fixed real suit cannot be preferred.
//!
//! The order of a seat is fixed for the whole deal: it comes from the
//! twelve cards the seat was dealt. Every observation of version 1 is
//! written as before and then mapped by [`canonicalize`]: every card id
//! moves to the card of the same strength in the suit's canonical place,
//! and every block indexed by suit is permuted. A chosen slot is mapped
//! back with [`SuitOrder::real_slot`].
//!
//! The key of a suit, highest first: the number of its cards in the hand,
//! then the bit pattern of those cards from the strongest down, then a hash
//! of the whole hand and the suit. Two suits share the first two parts only
//! when the seat holds exactly the same cards in both (two voids, say);
//! then they are exchangeable from the seat's view, and the hash decides
//! without a preference for any real suit.

use crate::action::Action;
use crate::card::{Card, Suit};
use crate::cardset::CardSet;
use crate::game::{PrivateView, PublicView};

use super::{CRITIC_EXTRA, N_ACTIONS, STATE_FEATURES, TOKEN_FIELDS};

/// The encoding version with the canonical suit order.
pub const CANONICAL_VERSION: u32 = 2;

/// The first card index of the suits.
const FIRST_SUIT_CARD: u8 = 22;

/// A seat's suit order: the canonical place (0 to 3) of each real suit,
/// indexed by [`Suit::index`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SuitOrder {
    to: [u8; 4],
}

impl SuitOrder {
    /// The order that changes nothing: version 1.
    pub const IDENTITY: SuitOrder = SuitOrder { to: [0, 1, 2, 3] };

    /// The order of a seat dealt `hand` (twelve cards, any taroks).
    pub fn from_hand(hand: CardSet) -> SuitOrder {
        let bits = hand_bits(hand);
        let mut keys: Vec<(u32, u32, u64, usize)> = Suit::ALL
            .iter()
            .map(|&suit| {
                let cards = hand & CardSet::suit(suit);
                let pattern = cards
                    .iter()
                    .map(|c| 1u32 << (c.index() - first_card(suit)))
                    .sum::<u32>();
                let s = suit.index() as usize;
                (
                    cards.len(),
                    pattern,
                    mix(bits ^ (s as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)),
                    s,
                )
            })
            .collect();
        // Highest key first: the canonical place 0 is the longest suit.
        keys.sort_by(|a, b| (b.0, b.1, b.2).cmp(&(a.0, a.1, a.2)));
        let mut to = [0u8; 4];
        for (place, key) in keys.iter().enumerate() {
            to[key.3] = place as u8;
        }
        SuitOrder { to }
    }

    /// The order of a permutation given as the target place of each suit.
    /// `None` unless `to` holds 0 to 3 once each.
    pub fn from_places(to: [u8; 4]) -> Option<SuitOrder> {
        let mut seen = [false; 4];
        for &p in &to {
            if p > 3 || std::mem::replace(&mut seen[p as usize], true) {
                return None;
            }
        }
        Some(SuitOrder { to })
    }

    /// The canonical place of each real suit.
    pub const fn places(self) -> [u8; 4] {
        self.to
    }

    /// The canonical suit of a real suit.
    pub fn suit(self, suit: Suit) -> Suit {
        Suit::ALL[self.to[suit.index() as usize] as usize]
    }

    /// The real suit of a canonical suit.
    pub fn real_suit(self, canonical: Suit) -> Suit {
        let place = canonical.index();
        let real = self
            .to
            .iter()
            .position(|&p| p == place)
            .expect("a permutation");
        Suit::ALL[real]
    }

    /// The canonical card of a real card: the same strength in the
    /// canonical suit. Taroks stay.
    pub fn card(self, card: Card) -> Card {
        match card.suit() {
            None => card,
            Some(suit) => move_card(card, suit, self.suit(suit)),
        }
    }

    /// The real card of a canonical card.
    pub fn real_card(self, card: Card) -> Card {
        match card.suit() {
            None => card,
            Some(suit) => move_card(card, suit, self.real_suit(suit)),
        }
    }

    /// The canonical form of a set of real cards.
    pub fn cards(self, set: CardSet) -> CardSet {
        set.iter().map(|c| self.card(c)).collect()
    }

    /// The real action of a canonical one.
    pub fn real_action(self, action: Action) -> Action {
        match action {
            Action::CallKing(suit) => Action::CallKing(self.real_suit(suit)),
            Action::Discard(card) => Action::Discard(self.real_card(card)),
            Action::Play(card) => Action::Play(self.real_card(card)),
            other => other,
        }
    }

    /// The canonical action of a real one.
    pub fn action(self, action: Action) -> Action {
        match action {
            Action::CallKing(suit) => Action::CallKing(self.suit(suit)),
            Action::Discard(card) => Action::Discard(self.card(card)),
            Action::Play(card) => Action::Play(self.card(card)),
            other => other,
        }
    }

    /// The real slot of a canonical slot. A slot that is no action stays.
    pub fn real_slot(self, slot: usize) -> usize {
        Action::from_slot(slot).map_or(slot, |a| self.real_action(a).slot())
    }

    /// The canonical slot of a real slot. A slot that is no action stays.
    pub fn slot(self, slot: usize) -> usize {
        Action::from_slot(slot).map_or(slot, |a| self.action(a).slot())
    }
}

fn first_card(suit: Suit) -> u8 {
    FIRST_SUIT_CARD + 8 * suit.index()
}

fn move_card(card: Card, from: Suit, to: Suit) -> Card {
    let offset = card.index() - first_card(from);
    Card::from_index(first_card(to) + offset).expect("a suit card")
}

fn hand_bits(hand: CardSet) -> u64 {
    hand.bits()
}

/// SplitMix64's finaliser: a fixed, well-mixed hash.
const fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The twelve cards a seat was dealt, from what it sees: its hand, its
/// discards and the cards it has played, less the talon cards it took.
pub fn dealt_hand(public: PublicView<'_>, private: PrivateView<'_>) -> CardSet {
    let seat = private.seat();
    let mut cards = private.hand() | private.discards();
    for trick in public.tricks() {
        for (i, &card) in trick.cards.iter().enumerate() {
            if trick.leader.plus(i) == seat {
                cards = cards | CardSet::single(card);
            }
        }
    }
    if let Some(leader) = public.leader() {
        for (i, &card) in public.current_trick().iter().enumerate() {
            if leader.plus(i) == seat {
                cards = cards | CardSet::single(card);
            }
        }
    }
    if public.declarer() == Some(seat) {
        cards = cards - public.taken_cards();
    }
    cards
}

// ---- the layout of the version 1 arrays (`docs/encoding.md`) ----

/// Token event ids that name a card: first id of each 54-card group.
const CARD_EVENTS: [usize; 4] = [32, 92, 159, 213]; // TALON_SHOWN, DISCARD_SHOWN, PLAY, KLOP_TALON
/// Token event ids of the king call: 28 + suit.
const KING_EVENT: usize = 28;

/// State blocks indexed by card: offset and number of 54-card rows.
const STATE_CARD_BLOCKS: [(usize, usize); 12] = [
    (0, 1),    // A1 own hand
    (54, 4),   // A2 cards played per seat
    (270, 3),  // A3 current trick by play order
    (432, 1),  // A4 talon shown
    (486, 1),  // A5 talon taken
    (540, 1),  // A6 own discards
    (594, 1),  // A7 discards shown
    (648, 1),  // A8 klop talon cards
    (898, 3),  // F2 other seat cannot hold the card
    (1060, 3), // F3 other seat certainly holds the card
    (1222, 1), // F4 card is unseen
    (1276, 1), // F5 own card is the highest unseen of its suit
];

/// State blocks indexed by suit: offset of the first of four suits.
const STATE_SUIT_BLOCKS: [usize; 6] = [
    731,  // B5 called suit
    883,  // F1 voids of the next seat (srce, karo, pik, križ; taroks after)
    888,  // F1 the seat across
    893,  // F1 the previous seat
    1331, // F6 unseen per suit
    1335, // F6 king unseen
];

/// Critic blocks indexed by card, after the state: offset and rows.
const CRITIC_CARD_BLOCKS: [(usize, usize); 3] = [
    (0, 3),   // other hands
    (162, 1), // talon not public
    (216, 1), // hidden discards
];

fn permute_cards(order: SuitOrder, block: &mut [f32]) {
    let old: [f32; 54] = block[..54].try_into().expect("54 values");
    for (index, value) in old.into_iter().enumerate() {
        let card = Card::from_index(index as u8).expect("a card");
        block[usize::from(order.card(card).index())] = value;
    }
}

fn permute_suits(order: SuitOrder, block: &mut [f32]) {
    let old: [f32; 4] = block[..4].try_into().expect("4 values");
    for (s, value) in old.into_iter().enumerate() {
        block[order.to[s] as usize] = value;
    }
}

/// Maps a version 1 state (the 1,382 features) to the canonical order.
pub fn canonical_state(order: SuitOrder, state: &mut [f32]) {
    for (offset, rows) in STATE_CARD_BLOCKS {
        for row in 0..rows {
            permute_cards(order, &mut state[offset + 54 * row..]);
        }
    }
    for offset in STATE_SUIT_BLOCKS {
        permute_suits(order, &mut state[offset..]);
    }
}

/// Maps the critic's 274 hidden features to the canonical order.
pub fn canonical_critic_extra(order: SuitOrder, extra: &mut [f32]) {
    debug_assert!(extra.len() >= CRITIC_EXTRA);
    for (offset, rows) in CRITIC_CARD_BLOCKS {
        for row in 0..rows {
            permute_cards(order, &mut extra[offset + 54 * row..]);
        }
    }
}

/// Maps the first `count` token rows to the canonical order.
pub fn canonical_tokens(order: SuitOrder, tokens: &mut [i16], count: usize) {
    for row in tokens.chunks_exact_mut(TOKEN_FIELDS).take(count) {
        let event = row[0] as usize;
        if (KING_EVENT..KING_EVENT + 4).contains(&event) {
            row[0] = (KING_EVENT + order.to[event - KING_EVENT] as usize) as i16;
            continue;
        }
        for first in CARD_EVENTS {
            if (first..first + 54).contains(&event) {
                let card = Card::from_index((event - first) as u8).expect("a card");
                row[0] = (first + usize::from(order.card(card).index())) as i16;
                break;
            }
        }
    }
}

/// Maps the 160 mask bits to the canonical order.
pub fn canonical_mask(order: SuitOrder, mask: &mut [bool]) {
    let old: Vec<bool> = mask[..N_ACTIONS].to_vec();
    mask[..N_ACTIONS].fill(false);
    for (slot, bit) in old.into_iter().enumerate() {
        if bit {
            mask[order.slot(slot)] = true;
        }
    }
}

/// Maps the per-card targets to the canonical order.
pub fn canonical_card_targets<T: Copy>(order: SuitOrder, targets: &mut [T]) {
    let old: Vec<T> = targets[..54].to_vec();
    for (index, value) in old.into_iter().enumerate() {
        let card = Card::from_index(index as u8).expect("a card");
        targets[usize::from(order.card(card).index())] = value;
    }
}

/// Maps the critic row (state then hidden features) to the canonical order.
pub fn canonical_critic(order: SuitOrder, critic: &mut [f32]) {
    let (state, extra) = critic.split_at_mut(STATE_FEATURES);
    canonical_state(order, state);
    canonical_critic_extra(order, extra);
}

// ---- the 24 orders, and the tables that map version 1 arrays ----

/// The number of suit orders.
pub const N_ORDERS: usize = 24;

/// The 24 orders in rising order of their places: index 0 is
/// [`SuitOrder::IDENTITY`].
pub fn all_orders() -> Vec<SuitOrder> {
    let mut out = Vec::with_capacity(N_ORDERS);
    for a in 0..4u8 {
        for b in 0..4u8 {
            for c in 0..4u8 {
                for d in 0..4u8 {
                    if let Some(order) = SuitOrder::from_places([a, b, c, d]) {
                        out.push(order);
                    }
                }
            }
        }
    }
    out
}

impl SuitOrder {
    /// The order's index in [`all_orders`].
    pub fn index(self) -> usize {
        // The rank of the permutation in rising order: no list is built.
        const WEIGHTS: [usize; 4] = [6, 2, 1, 0];
        (0..4)
            .map(|i| {
                let smaller = self.to[i + 1..].iter().filter(|&&p| p < self.to[i]).count();
                smaller * WEIGHTS[i]
            })
            .sum()
    }

    /// The order of an index of [`all_orders`].
    pub fn from_index(index: usize) -> Option<SuitOrder> {
        all_orders().get(index).copied()
    }

    /// The order that maps canonical suits back to real ones.
    pub fn inverse(self) -> SuitOrder {
        let mut to = [0u8; 4];
        for (real, &place) in self.to.iter().enumerate() {
            to[place as usize] = real as u8;
        }
        SuitOrder { to }
    }
}

/// The tables that turn version 1 arrays into version 2 arrays, one row per
/// order of [`all_orders`] (spec 034). The training code in Python applies
/// them; [`canonical_state`] and the other functions above are the same
/// mapping, and a test holds the two equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatherTables {
    /// 24 × 1,382: the version 1 feature at each canonical feature.
    pub state: Vec<i64>,
    /// 24 × 1,656: the same for the critic's row.
    pub critic: Vec<i64>,
    /// 24 × 54: the real card at each canonical card.
    pub cards: Vec<i64>,
    /// 24 × 160: the real slot of each canonical slot. It gathers the mask
    /// and maps a chosen slot back.
    pub slots: Vec<i64>,
    /// 24 × 288: the canonical event id of each version 1 event id.
    pub events: Vec<i64>,
}

/// The tables of every order.
pub fn gather_tables() -> GatherTables {
    use super::{CRITIC_FEATURES, N_EVENTS};
    let mut t = GatherTables {
        state: Vec::with_capacity(N_ORDERS * STATE_FEATURES),
        critic: Vec::with_capacity(N_ORDERS * CRITIC_FEATURES),
        cards: Vec::with_capacity(N_ORDERS * 54),
        slots: Vec::with_capacity(N_ORDERS * N_ACTIONS),
        events: Vec::with_capacity(N_ORDERS * N_EVENTS),
    };
    for order in all_orders() {
        // Every index below 2^24 is exact in an f32.
        let mut state: Vec<f32> = (0..STATE_FEATURES).map(|i| i as f32).collect();
        canonical_state(order, &mut state);
        t.state.extend(state.iter().map(|&v| v as i64));
        let mut critic: Vec<f32> = (0..CRITIC_FEATURES).map(|i| i as f32).collect();
        canonical_critic(order, &mut critic);
        t.critic.extend(critic.iter().map(|&v| v as i64));
        for index in 0..54u8 {
            let card = Card::from_index(index).expect("a card");
            t.cards.push(i64::from(order.real_card(card).index()));
        }
        for slot in 0..N_ACTIONS {
            t.slots.push(order.real_slot(slot) as i64);
        }
        for event in 0..N_EVENTS {
            let mut row = [event as i16, 0, 0, 0, 0];
            canonical_tokens(order, &mut row, 1);
            t.events.push(i64::from(row[0]));
        }
    }
    t
}

// ---- mapping a network's outputs back ----

/// Values by canonical slot (160) put back by real slot.
pub fn real_slot_values(order: SuitOrder, values: &mut [f32]) {
    let canonical: Vec<f32> = values[..N_ACTIONS].to_vec();
    for (slot, value) in canonical.into_iter().enumerate() {
        values[order.real_slot(slot)] = value;
    }
}

/// Rows of `width` values by canonical card (54 rows, card-major) put back
/// by real card.
pub fn real_card_rows(order: SuitOrder, values: &mut [f32], width: usize) {
    let canonical: Vec<f32> = values[..54 * width].to_vec();
    for (index, row) in canonical.chunks_exact(width).enumerate() {
        let card = Card::from_index(index as u8).expect("a card");
        let real = usize::from(order.real_card(card).index());
        values[real * width..(real + 1) * width].copy_from_slice(row);
    }
}
