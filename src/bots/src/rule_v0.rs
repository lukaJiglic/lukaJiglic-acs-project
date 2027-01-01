//! The rule bot v0 (spec 011, "Rule bot v0: the heuristics"). Each
//! function names the line of the spec it carries out. In each phase the
//! lines are tried in order; the first that applies decides, and the bot
//! reports its number. Ties left after a line's own rule go to the lowest
//! action slot.
//!
//! The heuristics are Claude's, from general trick-taking play, checked in
//! no source; the numbers are guesses (spec 011, "Source check").

use tarok_engine::game::{PrivateView, PublicView};
use tarok_engine::{
    Action, ActionSet, Bonus, Card, CardSet, Contract, Face, Phase, Rank, Seat, Suit, Target, trick,
};

use crate::view::{Bot, BotView, Choice};

/// The rule bot v0. Deterministic: it draws no random numbers.
#[derive(Clone, Copy, Debug, Default)]
pub struct RuleBot;

impl RuleBot {
    pub fn new() -> RuleBot {
        RuleBot
    }
}

// ---------------------------------------------------------------- terms

/// Points: the card's value (king 5, queen 4, cavalier 3, jack 2, each
/// trula card 5, every other card 1).
pub(crate) fn points(card: Card) -> u8 {
    card.value()
}

/// The order of "stronger": taroks by number, the škis highest, above
/// every suit card. Suit cards of one suit by their trick order, which is
/// their card index. Suit cards of two suits: fewer points is weaker, then
/// the lower card index.
pub(crate) fn strength_key(card: Card) -> (u8, u8, u8) {
    if card.is_tarok() {
        (1, card.index(), 0)
    } else {
        (0, points(card), card.index())
    }
}

fn weakest(cards: impl IntoIterator<Item = Card>) -> Option<Card> {
    cards
        .into_iter()
        .min_by_key(|&c| (strength_key(c), c.index()))
}

fn strongest(cards: impl IntoIterator<Item = Card>) -> Option<Card> {
    // Ties cannot happen: the key is unique per card.
    cards.into_iter().max_by_key(|&c| strength_key(c))
}

/// The card with the most points; ties: `then_stronger` picks the
/// stronger, else the lowest slot (the lowest card index).
fn most_points(cards: impl IntoIterator<Item = Card>, then_stronger: bool) -> Option<Card> {
    cards.into_iter().min_by_key(|&c| {
        let tie = if then_stronger {
            u32::MAX - pack(strength_key(c))
        } else {
            u32::from(c.index())
        };
        (u8::MAX - points(c), tie)
    })
}

/// The card with the fewest points; ties: the weaker (`then_weaker`) or
/// the stronger.
fn fewest_points(cards: impl IntoIterator<Item = Card>, then_weaker: bool) -> Option<Card> {
    cards.into_iter().min_by_key(|&c| {
        let tie = if then_weaker {
            pack(strength_key(c))
        } else {
            u32::MAX - pack(strength_key(c))
        };
        (points(c), tie)
    })
}

fn pack((a, b, c): (u8, u8, u8)) -> u32 {
    (u32::from(a) << 16) | (u32::from(b) << 8) | u32::from(c)
}

fn taroks(cards: CardSet) -> CardSet {
    cards.iter().filter(|c| c.is_tarok()).collect_set()
}

fn suit_cards(cards: CardSet) -> CardSet {
    cards.iter().filter(|c| !c.is_tarok()).collect_set()
}

trait CollectSet {
    fn collect_set(self) -> CardSet;
}

impl<I: Iterator<Item = Card>> CollectSet for I {
    fn collect_set(self) -> CardSet {
        let mut set = CardSet::EMPTY;
        for c in self {
            set.insert(c);
        }
        set
    }
}

fn is_king(card: Card) -> bool {
    matches!(card.face(), Face::Court(_, Rank::Kralj))
}

fn tarok_number(card: Card) -> Option<u8> {
    match card.face() {
        Face::Tarok(n) => Some(n),
        _ => None,
    }
}

// --------------------------------------------------------- hand measures

/// Line 1. Strength S of a hand: 1 per tarok; +1 per tarok from XV to XXI;
/// +3 for the škis; +3 per king; +1 per queen. With at least five taroks
/// also +2 per void suit and +1 per singleton suit.
pub fn strength(hand: CardSet) -> u32 {
    let mut s = 0;
    let mut n_taroks = 0;
    for card in hand.iter() {
        match card.face() {
            Face::Tarok(n) => {
                n_taroks += 1;
                s += 1;
                if (15..=21).contains(&n) {
                    s += 1;
                }
            }
            Face::Skis => {
                n_taroks += 1;
                s += 1 + 3;
            }
            Face::Court(_, Rank::Kralj) => s += 3,
            Face::Court(_, Rank::Dama) => s += 1,
            _ => {}
        }
    }
    if n_taroks >= 5 {
        for suit in Suit::ALL {
            match (hand & CardSet::suit(suit)).len() {
                0 => s += 2,
                1 => s += 1,
                _ => {}
            }
        }
    }
    s
}

/// Line 2. Berač hand: at most one tarok, and that one from II to V; no
/// king and no queen; at most one cavalier or jack.
pub fn is_berac_hand(hand: CardSet) -> bool {
    let t = taroks(hand);
    let tarok_ok = match t.len() {
        0 => true,
        1 => t
            .iter()
            .next()
            .and_then(tarok_number)
            .is_some_and(|n| (2..=5).contains(&n)),
        _ => false,
    };
    let courts = |rank: Rank| {
        hand.iter()
            .filter(|c| matches!(c.face(), Face::Court(_, r) if r == rank))
            .count()
    };
    tarok_ok
        && courts(Rank::Kralj) == 0
        && courts(Rank::Dama) == 0
        && courts(Rank::Kaval) + courts(Rank::Fant) <= 1
}

/// Line 3. The ceiling: the highest of these contracts whose threshold S
/// reaches: tri 13, dve 15, ena 17, solo tri 22, solo dve 24, solo ena 26,
/// solo brez 30. If none and the hand is a berač hand, berač. Otherwise
/// none.
pub fn ceiling(hand: CardSet) -> Option<Contract> {
    const THRESHOLDS: [(Contract, u32); 7] = [
        (Contract::SoloBrez, 30),
        (Contract::SoloEna, 26),
        (Contract::SoloDve, 24),
        (Contract::SoloTri, 22),
        (Contract::Ena, 17),
        (Contract::Dve, 15),
        (Contract::Tri, 13),
    ];
    let s = strength(hand);
    THRESHOLDS
        .iter()
        .find(|(_, t)| s >= *t)
        .map(|(c, _)| *c)
        .or_else(|| is_berac_hand(hand).then_some(Contract::Berac))
}

/// Line 35's test (spec 037, reading 3). A sure odprti berač hand: no
/// tarok, and in every suit it holds, the lowest cards of that suit with no
/// gap (black 7, 8, …; red 4, 3, …). Such a hand can never be made to beat.
pub fn is_sure_odprti_berac(hand: CardSet) -> bool {
    taroks(hand).is_empty()
        && Suit::ALL.into_iter().all(|suit| {
            let held = hand & CardSet::suit(suit);
            // The suit's cards in trick order: the lowest first.
            let lowest: CardSet = CardSet::suit(suit)
                .iter()
                .take(held.len() as usize)
                .collect_set();
            held == lowest
        })
}

/// Lines 39 and 40's test (spec 037, reading 3). `card` is a sure winner
/// when every card of its kind held elsewhere (`elsewhere`: the cards in
/// play in the other seats) is lower: a suit card by its suit, a tarok by
/// the taroks. The škis is sure only if the mond or the pagat is not
/// elsewhere (held, or out of play): otherwise the trula rule (S40) can
/// take it.
pub fn sure_winner(card: Card, elsewhere: CardSet) -> bool {
    if card == Card::SKIS {
        return !(elsewhere.contains(Card::MOND) && elsewhere.contains(Card::PAGAT));
    }
    let kind = match card.suit() {
        Some(suit) => CardSet::suit(suit),
        None => CardSet::TAROKS,
    };
    (elsewhere & kind)
        .iter()
        .all(|other| other.index() < card.index())
}

// ------------------------------------------------------------------ bot

fn choose(action: Action, line: u8) -> Choice {
    Choice {
        action,
        line: Some(line),
    }
}

fn play(card: Card, line: u8) -> Choice {
    choose(Action::Play(card), line)
}

/// The cards of the legal play or discard actions.
fn legal_cards(legal: ActionSet) -> CardSet {
    legal
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) | Action::Discard(c) => Some(c),
            _ => None,
        })
        .collect_set()
}

/// rule-v0's answer without the check that it is legal. The playout bot
/// (spec 033) asks again on a narrowed set of actions, where a line may
/// name an action outside the set; it checks the answer itself.
pub(crate) fn decide(view: &BotView<'_>) -> Choice {
    let decided = match view.public().phase() {
        Phase::Bidding => Some(bidding(view)),
        Phase::ContractChoice => contract_choice(view),
        Phase::KingCall => king_call(view),
        Phase::TalonPick => talon_pick(view),
        Phase::Discard => discard(view),
        Phase::Announcements => Some(announcements(view)),
        Phase::Play => card_play(view),
        Phase::Over => None,
    };
    decided.unwrap_or_else(|| fallback(view))
}

impl Bot for RuleBot {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let choice = decide(view);
        debug_assert!(view.legal().contains(choice.action), "{choice:?}");
        choice
    }
}

/// Line 34. No line applies: the lowest legal slot.
fn fallback(view: &BotView<'_>) -> Choice {
    choose(view.legal().iter().next().expect("a legal action"), 34)
}

// -------------------------------------------------------------- bidding

/// Lines 3 to 7.
fn bidding(view: &BotView<'_>) -> Choice {
    let legal = view.legal();
    // Line 35 (spec 037). Odprti berač on a sure hand, where it is legal
    // (the switch on). Before line 5: a forced forehand bids it too.
    let odprti = Action::Bid(Contract::OdprtiBerac);
    if legal.contains(odprti) && is_sure_odprti_berac(view.own().hand()) {
        return choose(odprti, 35);
    }
    let top = ceiling(view.own().hand());
    // Line 5. Forehand, forced to name a contract after three passes:
    // klop if there is no ceiling, else tri. Klop is never bid elsewhere.
    if !legal.contains(Action::Pass) {
        let named = if top.is_none() {
            Contract::Klop
        } else {
            Contract::Tri
        };
        return choose(Action::Bid(named), 5);
    }
    // Line 3 (reading 8): no ceiling, so nothing to bid.
    let Some(top) = top else {
        return choose(Action::Pass, 3);
    };
    let lowest = legal.iter().find_map(|a| match a {
        Action::Bid(c) if c != Contract::Klop => Some(c),
        _ => None,
    });
    match lowest {
        // Line 4. Valat as a contract is never bid.
        Some(Contract::Valat) => choose(Action::Pass, 4),
        // Line 6. The lowest legal bid at or below the ceiling.
        Some(c) if c <= top => choose(Action::Bid(c), 6),
        // Line 7.
        _ => choose(Action::Pass, 7),
    }
}

/// Line 35, then line 8. Name the ceiling if it is at or above the winning bid, else the
/// winning bid. Valat is never named (line 4): the ceiling is at most solo
/// brez.
fn contract_choice(view: &BotView<'_>) -> Option<Choice> {
    // Line 35 (spec 037) here too: a sure hand that won with a lower bid
    // names odprti berač.
    let odprti = Action::Bid(Contract::OdprtiBerac);
    if view.legal().contains(odprti) && is_sure_odprti_berac(view.own().hand()) {
        return Some(choose(odprti, 35));
    }
    let winning = view.public().winning_bid()?;
    let named = match ceiling(view.own().hand()) {
        Some(top) if top >= winning => top,
        _ => winning,
    };
    let action = Action::Bid(named);
    view.legal().contains(action).then(|| choose(action, 8))
}

// ------------------------------------------------------------ king call

/// Lines 9 and 10.
fn king_call(view: &BotView<'_>) -> Option<Choice> {
    let hand = view.own().hand();
    let held = |suit: Suit| hand.contains(Card::court(suit, Rank::Kralj));
    let in_suit = |suit: Suit| hand & CardSet::suit(suit);
    if Suit::ALL.into_iter().all(held) {
        // Line 9. All four kings: the suit with the fewest cards.
        let suit = Suit::ALL
            .into_iter()
            .min_by_key(|&s| (in_suit(s).len(), s.index()))?;
        return Some(choose(Action::CallKing(suit), 9));
    }
    // Line 10. Among the kings not held, the suit with the most cards; ties:
    // more points in it, then srce, karo, pik, kriz.
    let suit = Suit::ALL
        .into_iter()
        .filter(|&s| !held(s))
        .min_by_key(|&s| {
            let cards = in_suit(s);
            let pts: u32 = cards.iter().map(|c| u32::from(points(c))).sum();
            (u32::MAX - cards.len(), u32::MAX - pts, s.index())
        })?;
    Some(choose(Action::CallKing(suit), 10))
}

// ---------------------------------------------------------------- talon

/// Line 11. Value of a packet: its points + 2 per tarok + 3 if it holds
/// the called king. The packet of the highest value; ties: the lowest.
fn talon_pick(view: &BotView<'_>) -> Option<Choice> {
    let public = view.public();
    let king = public.called_king();
    let best = view
        .legal()
        .iter()
        .filter_map(|a| match a {
            Action::TakePacket(p) => Some(p),
            _ => None,
        })
        .max_by_key(|&p| {
            let cards = public.packet(p).unwrap_or(&[]);
            let value: u32 = cards
                .iter()
                .map(|&c| u32::from(points(c)) + if c.is_tarok() { 2 } else { 0 })
                .sum::<u32>()
                + if king.is_some_and(|k| cards.contains(&k)) {
                    3
                } else {
                    0
                };
            (value, usize::MAX - p.index())
        })?;
    Some(choose(Action::TakePacket(best), 11))
}

// ------------------------------------------------------------- discards

/// Lines 12 and 13, one card per action.
fn discard(view: &BotView<'_>) -> Option<Choice> {
    let may = legal_cards(view.legal());
    let suits = suit_cards(may);
    if !suits.is_empty() {
        // Line 12. The suit with the fewest discardable cards, but not the
        // called suit while another suit has one; ties: more points in the
        // suit. Its card with the most points first, then the stronger.
        let called = view.public().called_suit();
        let with_cards: Vec<Suit> = Suit::ALL
            .into_iter()
            .filter(|&s| !(suits & CardSet::suit(s)).is_empty())
            .collect();
        let allowed: Vec<Suit> = if with_cards.iter().any(|&s| Some(s) != called) {
            with_cards
                .into_iter()
                .filter(|&s| Some(s) != called)
                .collect()
        } else {
            with_cards
        };
        let suit = allowed.into_iter().min_by_key(|&s| {
            let cards = suits & CardSet::suit(s);
            let pts: u32 = cards.iter().map(|c| u32::from(points(c))).sum();
            (cards.len(), u32::MAX - pts, s.index())
        })?;
        let card = most_points((suits & CardSet::suit(suit)).iter(), true)?;
        return Some(choose(Action::Discard(card), 12));
    }
    // Line 13. Only taroks left to discard: the weakest.
    let card = weakest(taroks(may).iter())?;
    Some(choose(Action::Discard(card), 13))
}

// -------------------------------------------------------- announcements

/// The bot's own side, as it knows it: `Some(true)` on the declarer's.
fn own_side(own: PrivateView<'_>) -> Option<bool> {
    own.knows_side_of(own.seat())
}

/// Lines 14 to 18.
fn announcements(view: &BotView<'_>) -> Choice {
    let public = view.public();
    let own = view.own();
    let legal = view.legal();
    let hand = own.hand();
    let contract = public.contract();
    // Line 39 (spec 037). The raise to barvni valat when every card of the
    // hand is a sure winner. Out of play: the seat's discards and the talon
    // packets the opponents keep. Otherwise no raise, and the lines below.
    if legal.contains(Action::BarvniValat) {
        let talon: CardSet = public
            .talon()
            .map(|t| t.into_iter().collect_set())
            .unwrap_or_default();
        let elsewhere = CardSet::FULL - hand - own.discards() - talon;
        if hand.iter().all(|card| sure_winner(card, elsewhere)) {
            return choose(Action::BarvniValat, 39);
        }
    }
    if contract.is_some_and(Contract::is_normal) {
        // Line 14. Trula when the hand holds the pagat, the mond and the škis.
        let trula = Action::Announce(Bonus::Trula);
        if hand.contains(Card::PAGAT)
            && hand.contains(Card::MOND)
            && hand.contains(Card::SKIS)
            && legal.contains(trula)
        {
            return choose(trula, 14);
        }
        // Line 15. Kralji when the hand holds all four kings.
        let kralji = Action::Announce(Bonus::Kralji);
        if Suit::ALL
            .into_iter()
            .all(|s| hand.contains(Card::court(s, Rank::Kralj)))
            && legal.contains(kralji)
        {
            return choose(kralji, 15);
        }
        // Line 16. Kontra (or sub) on an announced valat whose owner the bot
        // knows is on the other side.
        let kontra = Action::Kontra(Target::Valat);
        if let (Some(owner), Some(side)) = (public.announced(Bonus::Valat), own_side(own))
            && own.knows_side_of(owner) == Some(!side)
            && legal.contains(kontra)
        {
            return choose(kontra, 16);
        }
        // Line 17. Nothing else: "done".
        return choose(Action::Done, 17);
    }
    // Line 18. Berač, solo brez, valat as a contract: kontra on the game of
    // a valat contract when the bot is not the declarer. Otherwise "done".
    let kontra = Action::Kontra(Target::Game);
    if contract == Some(Contract::Valat)
        && public.declarer() != Some(view.seat())
        && legal.contains(kontra)
    {
        return choose(kontra, 18);
    }
    choose(Action::Done, 18)
}

// ------------------------------------------------------------ card play

/// The position of the card that takes the trick so far, by the rules in
/// force: the trula rule (S40) and, in barvni valat, the suit rule.
pub fn trick_winner(public: PublicView<'_>, cards: &[Card]) -> usize {
    let trula = public.rules().trula_trick;
    if public.contract() == Some(Contract::BarvniValat) {
        trick::winner_colour_under(cards, trula)
    } else {
        trick::winner_so_far_under(cards, trula)
    }
}

/// Would `card` take the trick if the seat to act played it now, by the
/// rules in force? `None` outside the card play. The question the lines of
/// the card play ask (spec 036, criterion 17).
pub fn wins_now(view: &BotView<'_>, card: Card) -> Option<bool> {
    (view.public().phase() == Phase::Play)
        .then(|| Table::new(view))
        .flatten()
        .map(|t| t.wins_now(card))
}

/// What the bot knows about the trick and the cards when it plays.
pub(crate) struct Table<'a> {
    pub(crate) public: PublicView<'a>,
    pub(crate) own: PrivateView<'a>,
    pub(crate) seat: Seat,
    pub(crate) hand: CardSet,
    pub(crate) legal: CardSet,
    pub(crate) trick: &'a [Card],
    pub(crate) leader: Seat,
    pub(crate) unseen: CardSet,
}

impl<'a> Table<'a> {
    pub(crate) fn new(view: &BotView<'a>) -> Option<Table<'a>> {
        let public = view.public();
        let own = view.own();
        let hand = own.hand();
        let mut seen = hand | own.discards() | public.klop_talon();
        for t in public.tricks() {
            for c in t.cards {
                seen.insert(c);
            }
        }
        for &c in public.current_trick() {
            seen.insert(c);
        }
        if let Some(talon) = public.talon() {
            for c in talon {
                seen.insert(c);
            }
        }
        Some(Table {
            public,
            own,
            seat: view.seat(),
            hand,
            legal: legal_cards(view.legal()),
            trick: public.current_trick(),
            leader: public.leader()?,
            unseen: CardSet::FULL - seen,
        })
    }

    fn leading(&self) -> bool {
        self.trick.is_empty()
    }

    /// Plays last: three cards are in the trick.
    fn plays_last(&self) -> bool {
        self.trick.len() == 3
    }

    /// `card` would win the trick if played now, by the rules in force
    /// (S40 and barvni valat, spec 036 criterion 17).
    pub(crate) fn wins_now(&self, card: Card) -> bool {
        let mut cards = self.trick.to_vec();
        cards.push(card);
        trick_winner(self.public, &cards) == self.trick.len()
    }

    /// The seat that wins the trick now, and its card.
    pub(crate) fn winner(&self) -> (Seat, Card) {
        let at = trick_winner(self.public, self.trick);
        (self.leader.plus(at), self.trick[at])
    }

    /// A tarok stronger than every unseen tarok.
    fn above_every_unseen_tarok(&self, card: Card) -> bool {
        card.is_tarok()
            && taroks(self.unseen)
                .iter()
                .all(|u| strength_key(u) < strength_key(card))
    }

    /// A seat that the bot knows is on its side. In klop there are none.
    fn friend(&self, seat: Seat) -> bool {
        if seat == self.seat || self.public.contract() == Some(Contract::Klop) {
            return false;
        }
        match own_side(self.own) {
            Some(side) => self.own.knows_side_of(seat) == Some(side),
            None => false,
        }
    }

    /// The cards played to tricks so far in this deal.
    fn played(&self) -> CardSet {
        let mut set = CardSet::EMPTY;
        for t in self.public.tricks() {
            for c in t.cards {
                set.insert(c);
            }
        }
        for &c in self.trick {
            set.insert(c);
        }
        set
    }
}

fn card_play(view: &BotView<'_>) -> Option<Choice> {
    let table = Table::new(view)?;
    match table.public.contract()? {
        Contract::Klop => klop_play(&table, None),
        Contract::Berac => {
            if table.public.declarer() == Some(table.seat) {
                // Line 32. The declarer plays by lines 28 to 31.
                klop_play(&table, Some(32))
            } else {
                berac_opponent(&table)
            }
        }
        Contract::OdprtiBerac => {
            if table.public.declarer() == Some(table.seat) {
                // Line 36. The declarer plays by lines 28 to 31.
                klop_play(&table, Some(36))
            } else {
                odprti_berac_opponent(&table)
            }
        }
        Contract::BarvniValat => barvni_valat_play(&table),
        _ => normal_play(&table),
    }
}

/// Lines 37 and 38. A defender of odprti berač (spec 037, reading 3).
fn odprti_berac_opponent(t: &Table<'_>) -> Option<Choice> {
    if !t.leading() {
        // Line 38. Following: the lowest legal card. The duty to beat
        // applies through the legal set.
        return Some(play(weakest(t.legal.iter())?, 38));
    }
    // Line 37. Leading, with the declarer fourth in this trick: the lowest
    // card of a suit in which the shown hand holds a higher card.
    let declarer = t.public.declarer()?;
    if t.leader.plus(3) == declarer
        && let Some(shown) = t.public.shown_hand()
    {
        let under: CardSet = suit_cards(t.legal)
            .iter()
            .filter(|c| {
                (shown & CardSet::suit(c.suit().expect("a suit card")))
                    .iter()
                    .any(|s| s.index() > c.index())
            })
            .collect_set();
        if let Some(card) = weakest(under.iter()) {
            return Some(play(card, 37));
        }
    }
    // Otherwise as in berač (line 33).
    berac_opponent(t)
}

/// Line 40. Barvni valat (spec 037, reading 3). The declarer leads a sure
/// winner, the highest first. A seat that follows, and a defender that
/// leads, plays the lowest card that beats the trick so far, if any; else
/// the lowest legal card by points.
fn barvni_valat_play(t: &Table<'_>) -> Option<Choice> {
    if t.leading() && t.public.declarer() == Some(t.seat) {
        let sure: CardSet = t
            .legal
            .iter()
            .filter(|&c| sure_winner(c, t.unseen))
            .collect_set();
        let pool = if sure.is_empty() { t.legal } else { sure };
        return Some(play(strongest(pool.iter())?, 40));
    }
    if !t.leading() {
        let winners: CardSet = t.legal.iter().filter(|&c| t.wins_now(c)).collect_set();
        if let Some(card) = weakest(winners.iter()) {
            return Some(play(card, 40));
        }
    }
    Some(play(fewest_points(t.legal.iter(), false)?, 40))
}

/// Lines 19 to 27: the normal contracts, solo brez and valat.
pub(crate) fn normal_play(t: &Table<'_>) -> Option<Choice> {
    if t.leading() {
        // Line 19.
        if own_side(t.own) == Some(true)
            && taroks(t.hand).len() >= 5
            && !taroks(t.unseen).is_empty()
        {
            let top = strongest(taroks(t.hand).iter())?;
            if t.above_every_unseen_tarok(top) {
                return Some(play(top, 19));
            }
        }
        // Line 20. A king of a suit in which no card has been played.
        let played = t.played();
        if let Some(king) = t
            .legal
            .iter()
            .filter(|&c| is_king(c))
            .find(|c| (played & CardSet::suit(c.suit().unwrap())).is_empty())
        {
            return Some(play(king, 20));
        }
        // Line 21. The declarer looks for the called king.
        if t.public.declarer() == Some(t.seat)
            && let Some(king) = t.public.called_king()
            && !t.public.called_king_played()
            && !t.hand.contains(king)
            && let Some(card) = weakest((t.legal & CardSet::suit(king.suit().unwrap())).iter())
        {
            return Some(play(card, 21));
        }
        // Line 22.
        let suits = suit_cards(t.legal);
        if !suits.is_empty() {
            let longest = Suit::ALL
                .into_iter()
                .map(|s| (suits & CardSet::suit(s)).len())
                .max()
                .unwrap_or(0);
            let pool = Suit::ALL
                .into_iter()
                .filter(|&s| (suits & CardSet::suit(s)).len() == longest)
                .fold(CardSet::EMPTY, |acc, s| acc | (suits & CardSet::suit(s)));
            return Some(play(fewest_points(pool.iter(), true)?, 22));
        }
        let mut pool = taroks(t.legal);
        let without = pool - CardSet::single(Card::PAGAT) - CardSet::single(Card::MOND);
        if !without.is_empty() {
            pool = without;
        }
        return Some(play(weakest(pool.iter())?, 22));
    }

    let (winner, winning_card) = t.winner();
    // Line 23.
    if t.friend(winner) && t.plays_last() {
        return Some(play(most_points(t.legal.iter(), false)?, 23));
    }
    // Line 24.
    if t.friend(winner)
        && !t.plays_last()
        && t.above_every_unseen_tarok(winning_card)
        && let Some(card) = most_points((t.legal - CardSet::single(Card::MOND)).iter(), false)
    {
        return Some(play(card, 24));
    }
    let winners: CardSet = t.legal.iter().filter(|&c| t.wins_now(c)).collect_set();
    // Line 25.
    if t.plays_last() && !winners.is_empty() {
        return Some(play(weakest(winners.iter())?, 25));
    }
    // Line 26.
    if !t.plays_last() && !winners.is_empty() {
        let sure: CardSet = winners
            .iter()
            .filter(|&c| t.above_every_unseen_tarok(c))
            .collect_set();
        if let Some(card) = weakest(sure.iter()) {
            return Some(play(card, 26));
        }
        let mut counted = winners;
        if t.unseen.contains(Card::SKIS) {
            counted.remove(Card::MOND);
        }
        if let Some(card) = strongest(counted.iter()) {
            return Some(play(card, 26));
        }
    }
    // Line 27. The fewest points, then the weaker; the pagat, a king and
    // the mond only when nothing else is legal.
    let kept: CardSet = t
        .legal
        .iter()
        .filter(|&c| c != Card::PAGAT && c != Card::MOND && !is_king(c))
        .collect_set();
    let pool = if kept.is_empty() { t.legal } else { kept };
    Some(play(fewest_points(pool.iter(), true)?, 27))
}

/// Lines 28 to 31 (klop), reported as `as_line` when the berač declarer
/// plays by them (line 32).
fn klop_play(t: &Table<'_>, as_line: Option<u8>) -> Option<Choice> {
    let line = |n: u8| as_line.unwrap_or(n);
    if t.leading() {
        // Line 28. The weakest suit card; only taroks: the weakest tarok.
        let suits = suit_cards(t.legal);
        let card = if suits.is_empty() {
            weakest(t.legal.iter())?
        } else {
            weakest(suits.iter())?
        };
        return Some(play(card, line(28)));
    }
    let losers: CardSet = t.legal.iter().filter(|&c| !t.wins_now(c)).collect_set();
    // Line 29. A legal card does not win now: of those, the most points,
    // then the stronger.
    if !losers.is_empty() {
        return Some(play(most_points(losers.iter(), true)?, line(29)));
    }
    // Line 30. Every legal card wins now and the bot plays last: the fewest
    // points, then the stronger.
    if t.plays_last() {
        return Some(play(fewest_points(t.legal.iter(), false)?, line(30)));
    }
    // Line 31. Every legal card wins now, not last: the weakest.
    Some(play(weakest(t.legal.iter())?, line(31)))
}

/// Line 33. An opponent in berač.
fn berac_opponent(t: &Table<'_>) -> Option<Choice> {
    if t.leading() {
        let suits = suit_cards(t.legal);
        let card = if suits.is_empty() {
            weakest(t.legal.iter())?
        } else {
            weakest(suits.iter())?
        };
        return Some(play(card, 33));
    }
    let declarer = t.public.declarer()?;
    let declarer_played = (0..t.trick.len()).any(|i| t.leader.plus(i) == declarer);
    if !declarer_played {
        // Before the declarer has played: the weakest legal card.
        return Some(play(weakest(t.legal.iter())?, 33));
    }
    if t.winner().0 == declarer {
        // The declarer wins now: the strongest legal card that does not win
        // now, else the weakest.
        let losers: CardSet = t.legal.iter().filter(|&c| !t.wins_now(c)).collect_set();
        let card = strongest(losers.iter()).or_else(|| weakest(t.legal.iter()))?;
        return Some(play(card, 33));
    }
    // Reading 9: the declarer has played and does not win now, so it takes
    // no card of this trick whatever the bot plays. The strongest legal
    // card goes, and the low cards stay for later tricks.
    Some(play(strongest(t.legal.iter())?, 33))
}
