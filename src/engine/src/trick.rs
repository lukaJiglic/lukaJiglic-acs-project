//! Trick winner and legal cards.
//!
//! Rules source: research/01 B3 "Play" and the baseline in rule-switches.md.
//! Klop and berač add the duty to beat and the pagat rule (spec 010,
//! criteria 7 and 8): see [`legal_cards_negative`]. Barvni valat has its
//! own trick winner, [`winner_colour`]: taroks do not beat the led suit
//! (spec 010, criteria 54 and 55; pinned off by default, D165).

use crate::card::Card;
use crate::cardset::CardSet;
use crate::rules::TrulaTrick;

/// The position (0-3) of the card that wins the trick. The cards are in the
/// order of play; position 0 is the led card.
///
/// - Škis, mond and pagat all in the trick: the pagat wins if it falls
///   last (spec 013, D131; toggle S40, of which this is the Default).
///   Otherwise the škis wins, as the highest tarok.
/// - Otherwise the highest tarok wins. The škis is the highest tarok.
/// - With no tarok, the highest card of the led suit wins.
pub fn winner(cards: &[Card; 4]) -> usize {
    winner_so_far(cards)
}

/// [`winner`] under a value of S40.
pub fn winner_under(cards: &[Card; 4], trula: TrulaTrick) -> usize {
    winner_so_far_under(cards, trula)
}

/// The position of the card that takes a trick that may not be complete
/// yet: one to four cards in the order of play. The rules of [`winner`].
/// Panics on an empty slice.
pub fn winner_so_far(cards: &[Card]) -> usize {
    winner_so_far_under(cards, TrulaTrick::PagatLast)
}

/// [`winner_so_far`] under a value of S40. Under b the pagat takes a
/// trick that holds the škis and the mond in any order (spec 036,
/// reading 12).
pub fn winner_so_far_under(cards: &[Card], trula: TrulaTrick) -> usize {
    let position = |wanted: Card| cards.iter().position(|&c| c == wanted);
    if let (Some(skis), Some(mond), Some(pagat)) = (
        position(Card::SKIS),
        position(Card::MOND),
        position(Card::PAGAT),
    ) && (trula == TrulaTrick::AnyOrder || pagat_falls_last(skis, mond, pagat))
    {
        return pagat;
    }

    let mut best = 0;
    for (position, &card) in cards.iter().enumerate().skip(1) {
        if beats(card, cards[best]) {
            best = position;
        }
    }
    best
}

/// Škis, mond and pagat are in one trick, at these positions (0-3) in the
/// order of play. True if the pagat "falls last".
///
/// Reading C12 (decided, D132): the pagat was played after both the škis
/// and the mond; a fourth card may still follow it. The reading that was
/// not chosen, "only as the fourth card of the trick", is `pagat == 3`.
const fn pagat_falls_last(skis: usize, mond: usize, pagat: usize) -> bool {
    pagat > skis && pagat > mond
}

/// The position of the card that takes a trick of barvni valat (spec 010,
/// criteria 54 and 55): one to four cards in the order of play. Panics on
/// an empty slice.
///
/// - A suit is led: the highest card of that suit wins. A tarok played on
///   it does not win, so škis, mond and pagat on a led suit leave it to the
///   led card (criterion 55).
/// - A tarok is led: as in normal play ([`winner_so_far`]), with S40 a.
pub fn winner_colour(cards: &[Card]) -> usize {
    winner_colour_under(cards, TrulaTrick::PagatLast)
}

/// [`winner_colour`] under a value of S40: it matters only when a tarok is
/// led.
pub fn winner_colour_under(cards: &[Card], trula: TrulaTrick) -> usize {
    let led = cards[0];
    let Some(suit) = led.suit() else {
        return winner_so_far_under(cards, trula);
    };
    let mut best = 0;
    for (position, &card) in cards.iter().enumerate().skip(1) {
        if card.suit() == Some(suit) && card.index() > cards[best].index() {
            best = position;
        }
    }
    best
}

/// True if `card`, played later, takes the trick from `best`. `best` is the
/// led card or a card that already beat it, so it is a tarok or a card of
/// the led suit.
fn beats(card: Card, best: Card) -> bool {
    match (card.is_tarok(), best.is_tarok()) {
        // Two taroks: a higher index is a higher tarok.
        (true, true) => card.index() > best.index(),
        // A tarok beats any suit card.
        (true, false) => true,
        // A suit card never beats a tarok.
        (false, true) => false,
        // Two suit cards: `best` is of the led suit. A card of another suit
        // never wins. Within a suit a higher index is a stronger card.
        (false, false) => card.suit() == best.suit() && card.index() > best.index(),
    }
}

/// The cards of `hand` that may be played. `led` is the first card of the
/// trick, or `None` when the player is on the lead.
///
/// - On the lead: any card.
/// - A suit is led: a card of that suit. If void: a tarok. If void and
///   without taroks: any card.
/// - A tarok is led: a tarok. Without taroks: any card.
///
/// There is no duty to overtake in normal contracts.
pub fn legal_cards(hand: CardSet, led: Option<Card>) -> CardSet {
    let Some(led) = led else {
        return hand;
    };
    if let Some(suit) = led.suit() {
        let following = hand & CardSet::suit(suit);
        if !following.is_empty() {
            return following;
        }
    }
    let taroks = hand & CardSet::TAROKS;
    if taroks.is_empty() { hand } else { taroks }
}

/// The cards of `hand` that may be played in klop and berač (spec 010,
/// criteria 7 and 8). `table` is the cards of the trick so far, in the
/// order of play.
///
/// - Start from the cards of [`legal_cards`].
/// - The pagat rule first: the pagat is legal only when it is the only one
///   of them (reading 1 of spec 010).
/// - Then the duty to beat: if one of the rest would take the trick when
///   played now, only those that would are legal.
pub fn legal_cards_negative(hand: CardSet, table: &[Card]) -> CardSet {
    legal_cards_negative_under(hand, table, TrulaTrick::PagatLast)
}

/// [`legal_cards_negative`] under a value of S40: the duty to beat asks
/// which card takes the trick by that value.
pub fn legal_cards_negative_under(hand: CardSet, table: &[Card], trula: TrulaTrick) -> CardSet {
    let mut legal = legal_cards(hand, table.first().copied());
    if legal.len() > 1 {
        legal.remove(Card::PAGAT);
    }
    if table.is_empty() {
        return legal;
    }
    let mut beating = CardSet::EMPTY;
    let mut trick = [Card::PAGAT; 4];
    trick[..table.len()].copy_from_slice(table);
    for card in legal.iter() {
        trick[table.len()] = card;
        if winner_so_far_under(&trick[..=table.len()], trula) == table.len() {
            beating.insert(card);
        }
    }
    if beating.is_empty() { legal } else { beating }
}
