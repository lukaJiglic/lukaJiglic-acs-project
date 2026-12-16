//! Scoring: the six normal contracts, klop, the high contracts, radelci.
//!
//! Rules source: spec 005 criteria 29-44 with the answers of D118, written
//! from pagat.com's four-player rules, and research/01 B3. Two points are
//! the rulings of the user's table (spec 013): a valat does not cancel a
//! lost mond (D125), and pagat ultimo follows the side that takes the last
//! trick (D126).
//!
//! Announced bonuses, the announced valat and kontra (spec 009, criteria
//! 18-29, with the answers of D141):
//!
//! - An announced bonus replaces the silent one of its kind. It is won or
//!   lost for the side of the seat that announced it; the declarer's side
//!   writes the amount with its sign, the opponents write 0 (S20 a).
//! - Trula and kralji 20, kralj ultimo 20, pagat ultimo 50, valat 500.
//! - A valat, announced or silent, removes every other score of the deal
//!   but a lost mond.
//! - A kontra multiplies its own target by 2, 4, 8 or 16: game and
//!   difference together, or one announced bonus. Silent bonuses, the
//!   silent valat and the mondfang are never multiplied (S21 a).
//!
//! Flow C (spec 010, with D160 to D166):
//!
//! - Klop ([`score_klop`]): a seat with 35 points or more writes -70
//!   (S28 b), a seat that won no trick +70. If any seat writes either,
//!   only those seats score. Otherwise each writes minus its points
//!   rounded to the nearest 5 (S25 a).
//! - Berač 70, solo brez 80, valat 500 ([`score_high`]): flat, for or
//!   against the declarer, times the kontra on the game (D162). Mondfang
//!   only in solo brez, and not for a mond in the talon.
//! - Radelci ([`apply_radelci`]): a declarer with a radelc has the hand
//!   doubled once, the partner's entry with it, but not the mondfang. A
//!   win cancels one of the declarer's radelci. A seat that wins a klop
//!   with a radelc writes +140 and cancels one (D161). After klop, a high
//!   contract or any valat every seat gets one (S32 a, D164).
//!
//! The score of a deal is one entry per seat. An entry is the sum of nine
//! parts, kept apart because the value head of the network predicts them
//! separately (D15, D121). A multiplied part holds the multiplied amount.
//! A tenth part, `radelc`, is not on paper: in training a cancelled radelc
//! adds 70 (D117 B).
//!
//! The failed-claim penalty (spec 032, D206, D210) is not on paper either.
//! In training the seat that announced a trula, kralji, kralj ultimo or
//! pagat ultimo and failed pays once more the value one seat of the
//! declarer's side writes for it, kontra and radelc included. It is kept by
//! bonus in [`FailedClaims`], so the reward can put it in the part of its
//! bonus.

use crate::announce::{self, Bonus, Round, Target};
use crate::card::Card;
use crate::cardset::CardSet;
use crate::contract::Contract;
use crate::deal::Seat;
use crate::play::Trick;
use crate::points;
use crate::rules::{
    KraljUltimo, MondInTrula, PagatUltimoWriter, PartnerShare, RadelcCancel, RadelcTriggers, Rules,
    SoloBrez,
};
use crate::talon::{KINGS, TRULA};

/// Silent trula and silent kralji.
pub const SILENT_TRULA: i32 = 10;
pub const SILENT_KRALJI: i32 = 10;
/// Silent kralj ultimo.
pub const SILENT_KRALJ_ULTIMO: i32 = 10;
/// Silent kralj ultimo under S15 b when the declarer held the king.
pub const SILENT_KRALJ_ULTIMO_DECLARER: i32 = 25;
/// Silent pagat ultimo.
pub const SILENT_PAGAT_ULTIMO: i32 = 25;
/// Silent valat: all twelve tricks.
pub const SILENT_VALAT: i32 = 250;
/// The penalty for losing the mond to the škis (S29 a).
pub const MONDFANG: i32 = -20;
/// Announced trula and announced kralji.
pub const ANNOUNCED_TRULA: i32 = 20;
pub const ANNOUNCED_KRALJI: i32 = 20;
/// Announced kralj ultimo.
pub const ANNOUNCED_KRALJ_ULTIMO: i32 = 20;
/// Announced kralj ultimo under S15 b when the declarer held the king.
pub const ANNOUNCED_KRALJ_ULTIMO_DECLARER: i32 = 50;
/// Announced pagat ultimo.
pub const ANNOUNCED_PAGAT_ULTIMO: i32 = 50;
/// Announced valat.
pub const ANNOUNCED_VALAT: i32 = 500;

/// What the declarer's side needs to win on card points, in thirds of a
/// point: 35 points plus a card (D197, S24 b). 106 thirds is 35 1/3, a
/// count of 35 with one card left over after counting in threes. 105
/// thirds (35, none left over) and 104 (34 2/3, two left over) lose; with
/// 104 the opponents hold 35 1/3. Normal contracts, the radelc's "won"
/// and solo brez all use it (spec 031). Klop keeps its own threshold.
pub const THIRDS_TO_WIN: u16 = 106;

/// True if a pile of `thirds` wins on card points (D197).
pub const fn wins_on_card_points(thirds: u16) -> bool {
    thirds >= THIRDS_TO_WIN
}

/// The parts of one seat's entry. All are 0 for an opponent, except the
/// mondfang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ScoreParts {
    /// Plus the game value for a win, minus it for a loss. Times 2, 4, 8
    /// or 16 under a kontra on the game.
    pub game: i32,
    /// Card points minus 35, rounded to the nearest 5 under S25 a, exact
    /// under S25 b. Negative in a loss.
    /// Multiplied with the game.
    pub difference: i32,
    /// The four bonuses: silent, or announced and then times its own
    /// kontra.
    pub trula: i32,
    pub kralji: i32,
    pub kralj_ultimo: i32,
    pub pagat_ultimo: i32,
    /// +250 or -250 when one side took all twelve tricks and no valat was
    /// announced. +500 or -500 for an announced valat, times its own
    /// kontra. Every other part is then 0, except the mondfang.
    pub valat: i32,
    /// -20 for the player who lost the mond. Each player's own. Written in
    /// every deal, also next to a valat (D125). A mond in a packet not
    /// taken is not lost when the declarer's side takes all twelve tricks
    /// (D133).
    pub mondfang: i32,
    /// Klop: the seat's own entry (-70, +70, +140 with a radelc, or minus
    /// its rounded points). Every other part is then 0.
    pub klop: i32,
    /// Training only: +70 when this deal cancels one of the seat's radelci
    /// (D117 B). Not part of the paper entry.
    pub radelc: i32,
    /// Training only: what the seat pays for its own failed claims (spec
    /// 032, D210). Zero or negative. Not part of the paper entry.
    pub failed_claims: FailedClaims,
}

/// The failed-claim penalty of one seat, by bonus (spec 032, D206, D210):
/// minus the value one seat of the declarer's side writes for a bonus this
/// seat announced and failed, kontra and radelc included. Training only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FailedClaims {
    pub trula: i32,
    pub kralji: i32,
    pub kralj_ultimo: i32,
    pub pagat_ultimo: i32,
}

impl FailedClaims {
    /// The whole penalty of the seat.
    pub const fn total(&self) -> i32 {
        self.trula + self.kralji + self.kralj_ultimo + self.pagat_ultimo
    }
}

impl ScoreParts {
    /// The entry written on paper: the sum of the parts but `radelc`.
    pub const fn entry(&self) -> i32 {
        self.game
            + self.difference
            + self.trula
            + self.kralji
            + self.kralj_ultimo
            + self.pagat_ultimo
            + self.valat
            + self.mondfang
            + self.klop
    }

    /// The entry the reward is made from: the paper entry plus the +70 of
    /// a cancelled radelc (D117 B) and minus the failed-claim penalty
    /// (D210).
    pub const fn training_entry(&self) -> i32 {
        self.entry() + self.radelc + self.failed_claims.total()
    }

    /// The parts a radelc doubles: all but the mondfang, klop and radelc.
    const fn doubled(self) -> ScoreParts {
        ScoreParts {
            game: 2 * self.game,
            difference: 2 * self.difference,
            trula: 2 * self.trula,
            kralji: 2 * self.kralji,
            kralj_ultimo: 2 * self.kralj_ultimo,
            pagat_ultimo: 2 * self.pagat_ultimo,
            valat: 2 * self.valat,
            ..self
        }
    }
}

/// The score of a finished deal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Score {
    parts: [ScoreParts; 4],
    declarer_points: u8,
    opponents_points: u8,
    /// The declarer won the contract. False in klop.
    won: bool,
    /// The declarer's side won on card points with exactly 106 thirds:
    /// 35 points plus a card (D197).
    won_on_a_card: bool,
    /// Each seat's radelci after the deal.
    radelci_after: [u8; 4],
}

impl Score {
    /// The parts of a seat's entry.
    pub fn parts(&self, seat: Seat) -> &ScoreParts {
        &self.parts[seat.index()]
    }

    /// The entry a seat writes.
    pub fn entry(&self, seat: Seat) -> i32 {
        self.parts[seat.index()].entry()
    }

    /// The four entries by seat index.
    pub fn entries(&self) -> [i32; 4] {
        self.parts.map(|parts| parts.entry())
    }

    /// The four training entries by seat index: the paper entries plus the
    /// +70 of a cancelled radelc (D117 B) and minus the failed-claim
    /// penalty (D210).
    pub fn training_entries(&self) -> [i32; 4] {
        self.parts.map(|parts| parts.training_entry())
    }

    /// Each seat's radelci after the deal, by seat index.
    pub fn radelci_after(&self) -> [u8; 4] {
        self.radelci_after
    }

    /// Card points of the declarer's side, counted as one pile.
    pub fn declarer_points(&self) -> u8 {
        self.declarer_points
    }

    /// Card points of the opponents, counted as one pile.
    pub fn opponents_points(&self) -> u8 {
        self.opponents_points
    }

    /// True if the declarer won the contract. A normal contract: 106
    /// thirds or more, 35 points plus a card (D197), or, when a valat is
    /// scored, a valat for the declarer's side (reading 9 of spec 010).
    /// Solo brez: 106 thirds or more. Another high contract: its aim.
    /// Klop: false.
    pub fn declarer_won(&self) -> bool {
        self.won
    }

    /// True if the declarer's side won on card points with exactly 35
    /// points plus a card, 106 thirds (D197). The result sheet names it.
    pub fn won_on_a_card(&self) -> bool {
        self.won_on_a_card
    }
}

/// Card points minus 35, rounded to the nearest 5 (S25 a). No count lies
/// half way between two multiples of 5, so there are no ties.
pub const fn rounded_difference(points: u8) -> i32 {
    let exact = points as i32 - 35;
    // Add 2 and round down to a multiple of 5: for -4 that is -5, for 3
    // it is 5, for 2 it is 0.
    (exact + 2).div_euclid(5) * 5
}

/// Card points minus 35 under a value of S25: rounded to 5 under a, exact
/// under b (spec 036, reading 6).
pub const fn difference_under(points: u8, rounding: crate::rules::Rounding) -> i32 {
    rounding.apply(points as i32 - 35)
}

/// The count of a pile in thirds, rounded once as `points::count` does.
const fn count_of_thirds(thirds: u16) -> u8 {
    debug_assert!(thirds <= 210, "a pile holds at most 210 thirds");
    ((thirds + 1) / 3) as u8
}

/// The game part and the difference part for a normal contract and the
/// pile of the declarer's side in thirds of a point (`points::thirds`).
///
/// - 106 thirds or more is a win (D197): plus the game value, plus the
///   rounded difference. At 106 thirds the count is 35 and the
///   difference 0.
/// - 105 thirds or fewer is a loss: minus the game value, and the rounded
///   difference, which is then 0 or negative.
///
/// The difference is taken from the count, rounded once from the thirds
/// as `points::count` does. `None` for a contract that is not normal.
pub const fn game_and_difference(contract: Contract, thirds: u16) -> Option<(i32, i32)> {
    game_and_difference_under(contract, thirds, crate::rules::Rounding::Nearest5)
}

/// [`game_and_difference`] under a value of S25.
pub const fn game_and_difference_under(
    contract: Contract,
    thirds: u16,
    rounding: crate::rules::Rounding,
) -> Option<(i32, i32)> {
    let Some(value) = contract.game_value() else {
        return None;
    };
    let game = if wins_on_card_points(thirds) {
        value
    } else {
        -value
    };
    Some((game, difference_under(count_of_thirds(thirds), rounding)))
}

/// What the scoring needs to know about a finished deal.
pub(crate) struct Outcome<'a> {
    pub contract: Contract,
    pub declarer: Seat,
    /// The partner, if the declarer has one.
    pub partner: Option<Seat>,
    /// The called king, if a king was called.
    pub called_king: Option<Card>,
    pub tricks: &'a [Trick],
    /// All cards that count for the declarer's side.
    pub declarer_pile: CardSet,
    /// The talon cards the declarer did not take, if they stayed with the
    /// opponents. Empty if the declarer won them: with the called king
    /// (spec 005 criterion 23) or by taking all twelve tricks (D133).
    pub talon_with_opponents: CardSet,
    /// What was said in the round of announcements.
    pub round: &'a Round,
    /// Each seat's radelci at the start of the deal.
    pub radelci: [u8; 4],
    /// The rules in force.
    pub rules: Rules,
}

/// The seat that played `card` in a trick it is in.
fn player_of(trick: &Trick, card: Card) -> Option<Seat> {
    let position = trick.cards.iter().position(|&c| c == card)?;
    Some(trick.leader.plus(position))
}

pub(crate) fn score(outcome: &Outcome<'_>) -> Score {
    let declarer = outcome.declarer;
    let on_declarer_side = |seat: Seat| seat == declarer || Some(seat) == outcome.partner;
    let declarer_pile = outcome.declarer_pile;
    let opponents_pile = declarer_pile.complement();
    let declarer_points = points::count(declarer_pile);
    let opponents_points = points::count(opponents_pile);
    let declarer_thirds = points::thirds(declarer_pile);

    // What the declarer's side writes. The partner writes the same (S26 a).
    let mut side = ScoreParts::default();
    let mut parts = [ScoreParts::default(); 4];

    let declarer_tricks = outcome
        .tricks
        .iter()
        .filter(|trick| on_declarer_side(trick.winner))
        .count();
    let all_tricks = declarer_tricks == outcome.tricks.len();
    let no_trick = declarer_tricks == 0;

    // The round of announcements. `owner(bonus)` is true if the declarer's
    // side announced the bonus, false if an opponent did, and nothing if
    // nobody did.
    let round = outcome.round;
    let owner = |bonus: Bonus| round.announced(bonus).map(on_declarer_side);
    // What the declarer's side writes for an announced bonus: `amount` for
    // the owner if the owner made it, `amount` against the owner if not,
    // times the kontra level of the bonus (criterion 27).
    let announced = |declarers_own_it: bool, made: bool, amount: i32, target: Target| {
        let for_the_owner = if made { amount } else { -amount };
        let for_the_declarers = if declarers_own_it {
            for_the_owner
        } else {
            -for_the_owner
        };
        for_the_declarers * announce::multiplier(round.level(target))
    };

    if let Some(declarers_own_it) = owner(Bonus::Valat) {
        // An announced valat (criterion 23; D141, B13-5 a): 500 for the
        // owner with all twelve tricks, 500 against it with fewer. In both
        // cases no game, no difference and no other bonus, announced or
        // silent. Only the kontra on the valat itself counts (criterion
        // 29). The mondfang is not cancelled: see below.
        let made = if declarers_own_it {
            all_tricks
        } else {
            no_trick
        };
        side.valat = announced(declarers_own_it, made, ANNOUNCED_VALAT, Target::Valat);
    } else if all_tricks || no_trick {
        // All twelve tricks to one side, not announced: 250 for or
        // against, and no game, no difference and no other bonus (spec 005
        // criterion 41, answer A of D118), the announced ones neither
        // (spec 009, criterion 24). Never multiplied (S21 a).
        side.valat = if all_tricks {
            SILENT_VALAT
        } else {
            -SILENT_VALAT
        };
    } else {
        // A kontra on the game multiplies the game value and the rounded
        // difference, and nothing else (criterion 26).
        if let Some((game, difference)) =
            game_and_difference_under(outcome.contract, declarer_thirds, outcome.rules.rounding)
        {
            let times = announce::multiplier(round.level(Target::Game));
            side.game = game * times;
            side.difference = difference * times;
        }

        // Trula and kralji: all cards in one side's pile. The talon the
        // declarer did not take is in the opponents' pile (answer B).
        // Silent: 10 for the side that has them. Announced (criteria 18 to
        // 20): 20 for the owner if its side has them, else 20 against the
        // owner; the silent bonus of that kind is not scored next to it.
        let in_piles = |cards: CardSet, bonus: Bonus, silent: i32, loud: i32| match owner(bonus) {
            Some(declarers_own_it) => {
                let pile = if declarers_own_it {
                    declarer_pile
                } else {
                    opponents_pile
                };
                announced(
                    declarers_own_it,
                    cards.is_subset(pile),
                    loud,
                    Target::of(bonus),
                )
            }
            None if cards.is_subset(declarer_pile) => silent,
            None if cards.is_subset(opponents_pile) => -silent,
            None => 0,
        };
        side.trula = in_piles(TRULA, Bonus::Trula, SILENT_TRULA, ANNOUNCED_TRULA);
        side.kralji = in_piles(KINGS, Bonus::Kralji, SILENT_KRALJI, ANNOUNCED_KRALJI);

        if let Some(last) = outcome.tricks.last() {
            let declarers_take_it = on_declarer_side(last.winner);
            // Kralj ultimo: the called king in the last trick. Plus if the
            // declarer's side wins that trick, minus if not. Only when a
            // king was called, so never in a solo (answer C: also when the
            // declarer holds the king).
            let king_in_it = outcome
                .called_king
                .is_some_and(|king| last.cards.contains(&king));
            // S15 b (spec 036, reading 3): 25 silent and 50 announced when
            // the declarer held the called king, its own or one taken
            // from the talon; 10 and 20 when the partner held it.
            let declarer_held_it = outcome.called_king.is_some_and(|king| {
                outcome
                    .tricks
                    .iter()
                    .find_map(|trick| player_of(trick, king))
                    == Some(declarer)
            });
            let (silent_ultimo, loud_ultimo) = match outcome.rules.kralj_ultimo {
                KraljUltimo::DeclarerHigher if declarer_held_it => (
                    SILENT_KRALJ_ULTIMO_DECLARER,
                    ANNOUNCED_KRALJ_ULTIMO_DECLARER,
                ),
                _ => (SILENT_KRALJ_ULTIMO, ANNOUNCED_KRALJ_ULTIMO),
            };
            side.kralj_ultimo = if owner(Bonus::KraljUltimo).is_some() {
                // Announced (criterion 21): +20 when the king is played to
                // the last trick and the declarer's side takes that trick,
                // -20 in every other case, also when the king was played
                // earlier (no duty to keep it: D141, B13-3 b). Only the
                // holder of the called king may announce it, so the bonus
                // is the declarer's side's.
                announced(
                    true,
                    king_in_it && declarers_take_it,
                    loud_ultimo,
                    Target::KraljUltimo,
                )
            } else if !king_in_it {
                0
            } else if declarers_take_it {
                silent_ultimo
            } else {
                -silent_ultimo
            };
            // Pagat ultimo: the pagat in the last trick. The bonus follows
            // the side, as kralj ultimo does (D126): the declarer's side
            // writes plus when it takes the trick, with the pagat or with
            // another card, and minus when the opponents take it. Who
            // played the pagat does not change the sign: the side of the
            // pagat's player wins the bonus exactly when it takes the
            // trick, and the bonus of one side is the loss of the other.
            let pagat_in_it = last.cards.contains(&Card::PAGAT);
            side.pagat_ultimo = if let Some(declarers_own_it) = owner(Bonus::PagatUltimo) {
                // Announced (criterion 22; D141, B13-4 a): 50 for the
                // owner when the pagat is played to the last trick and the
                // owner's side takes that trick, also with another card.
                // 50 against the owner in every other case.
                announced(
                    declarers_own_it,
                    pagat_in_it && declarers_take_it == declarers_own_it,
                    ANNOUNCED_PAGAT_ULTIMO,
                    Target::PagatUltimo,
                )
            } else if !pagat_in_it {
                0
            } else if declarers_take_it {
                SILENT_PAGAT_ULTIMO
            } else {
                -SILENT_PAGAT_ULTIMO
            };
        }
    }

    // Mondfang: škis and mond in one trick. The mond's player pays, whoever
    // wins the trick, also to the partner's škis and in a trick the pagat
    // wins (S22 a, S30 a). A valat does not cancel it (D125), and no kontra
    // multiplies it (spec 009, criterion 28). S22 b and S29: see
    // [`charge_mondfang`].
    charge_mondfang(&mut parts, outcome.tricks, outcome.rules);
    // The mond left in the talon and lost with it: the declarer pays. Not
    // in the declarer's valat, where the packets not taken are won
    // (D133); the set is then empty.
    if outcome.talon_with_opponents.contains(Card::MOND) {
        parts[declarer.index()].mondfang = outcome.rules.mondfang.entry();
    }

    // S41 b (spec 041): only the pagat's player writes pagat ultimo, plus
    // when its own side won the bonus. The player is the announcer (only
    // the holder of the pagat can be), or the seat that played the pagat
    // to the last trick. For an opponent the sign turns: `side` holds what
    // the declarer's side would write.
    let mut pagats_player = None;
    if outcome.rules.pagat_writer == PagatUltimoWriter::Player && side.pagat_ultimo != 0 {
        let player = round.announced(Bonus::PagatUltimo).or_else(|| {
            let last = outcome.tricks.last()?;
            player_of(last, Card::PAGAT)
        });
        let for_the_declarers = std::mem::take(&mut side.pagat_ultimo);
        pagats_player = player.map(|seat| {
            let own = if on_declarer_side(seat) {
                for_the_declarers
            } else {
                -for_the_declarers
            };
            (seat, own)
        });
    }
    for seat in Seat::ALL {
        if on_declarer_side(seat) {
            let mondfang = parts[seat.index()].mondfang;
            parts[seat.index()] = ScoreParts { mondfang, ..side };
        }
    }
    if let Some((seat, own)) = pagats_player {
        parts[seat.index()].pagat_ultimo = own;
    }
    let won = if side.valat != 0 {
        side.valat > 0
    } else {
        wins_on_card_points(declarer_thirds)
    };
    let won_on_a_card = side.valat == 0 && declarer_thirds == THIRDS_TO_WIN;
    // Any valat, announced or silent, gives radelci (D164), under S32 a.
    let gives = side.valat != 0 && outcome.rules.radelc_triggers == RadelcTriggers::KlopHighValat;
    let mut score = apply_radelci(
        Score {
            parts,
            declarer_points,
            opponents_points,
            won,
            won_on_a_card,
            radelci_after: outcome.radelci,
        },
        Some(declarer),
        outcome.partner,
        gives,
        outcome.rules,
    );
    if outcome.rules.partner_share == PartnerShare::Half
        && let Some(partner) = outcome.partner
        && partner != declarer
    {
        let declarers = score.parts[declarer.index()];
        score.parts[partner.index()] =
            halved(score.parts[partner.index()], declarers, outcome.rules);
    }
    charge_failed_claims(&mut score, round, declarer, on_declarer_side, outcome.rules);
    score
}

/// S26 b (spec 036, reading 7, open point E): the partner writes half the
/// declarer's entry, the mondfang left out, a half rounded away from zero.
/// The radelc doubling is in `declarers` already. Each part is halved
/// toward zero; what the rounding leaves goes into the first part that is
/// not zero, in the order game, difference, the bonuses, valat. The
/// partner keeps its own mondfang, radelc and failed claims. Under S41 b
/// pagat ultimo is left out too: each writes its own (spec 041, reading 8).
fn halved(own: ScoreParts, declarers: ScoreParts, rules: Rules) -> ScoreParts {
    let by_player = rules.pagat_writer == PagatUltimoWriter::Player;
    let declarers = ScoreParts {
        pagat_ultimo: if by_player { 0 } else { declarers.pagat_ultimo },
        ..declarers
    };
    let whole = declarers.entry() - declarers.mondfang;
    let target = if whole >= 0 {
        (whole + 1) / 2
    } else {
        -((-whole + 1) / 2)
    };
    let whole_parts = [
        declarers.game,
        declarers.difference,
        declarers.trula,
        declarers.kralji,
        declarers.kralj_ultimo,
        declarers.pagat_ultimo,
        declarers.valat,
    ];
    let mut half = whole_parts.map(|part| part / 2);
    let rest = target - half.iter().sum::<i32>();
    // All parts zero means a whole of zero and nothing left over.
    if let Some(first) = whole_parts.iter().position(|&part| part != 0) {
        half[first] += rest;
    }
    let [
        game,
        difference,
        trula,
        kralji,
        kralj_ultimo,
        pagat_ultimo,
        valat,
    ] = half;
    ScoreParts {
        game,
        difference,
        trula,
        kralji,
        kralj_ultimo,
        pagat_ultimo: if by_player {
            own.pagat_ultimo
        } else {
            pagat_ultimo
        },
        valat,
        ..own
    }
}

/// The mondfang of the tricks: the škis and the mond in one trick, the
/// mond's player pays the value of S29. Under S22 b not in a trick the
/// pagat takes as a trula trick (spec 036, reading 5).
fn charge_mondfang(parts: &mut [ScoreParts; 4], tricks: &[Trick], rules: Rules) {
    for trick in tricks {
        if trick.cards.contains(&Card::SKIS)
            && let Some(player) = player_of(trick, Card::MOND)
        {
            let pagat_takes_it = player_of(trick, Card::PAGAT) == Some(trick.winner);
            if rules.mond_in_trula == MondInTrula::NoMondfang && pagat_takes_it {
                continue;
            }
            parts[player.index()].mondfang = rules.mondfang.entry();
        }
    }
}

/// The failed-claim penalty (spec 032, D206, D210), after the radelci, so
/// a doubled bonus costs double. For each of the four bonuses an announcer
/// failed, the announcer alone pays what one seat of the declarer's side
/// writes for it. A failed claim is one the declarer's side writes against
/// its announcer: minus for its own, plus for an opponent's. Under S41 b
/// the announcer of pagat ultimo writes it alone, and the claim failed when
/// that entry is a minus (spec 041). A bonus a
/// valat cancels is written as 0 and costs nothing; the valat itself is
/// not one of the four (D141 5 a).
fn charge_failed_claims(
    score: &mut Score,
    round: &Round,
    declarer: Seat,
    on_declarer_side: impl Fn(Seat) -> bool,
    rules: Rules,
) {
    let side = score.parts[declarer.index()];
    let by_player = rules.pagat_writer == PagatUltimoWriter::Player;
    let claims = [
        (Bonus::Trula, side.trula),
        (Bonus::Kralji, side.kralji),
        (Bonus::KraljUltimo, side.kralj_ultimo),
        (Bonus::PagatUltimo, side.pagat_ultimo),
    ];
    for (bonus, written) in claims {
        let Some(announcer) = round.announced(bonus) else {
            continue;
        };
        let alone = bonus == Bonus::PagatUltimo && by_player;
        let written = if alone {
            score.parts[announcer.index()].pagat_ultimo
        } else {
            written
        };
        let against_the_announcer = if alone || on_declarer_side(announcer) {
            written < 0
        } else {
            written > 0
        };
        if !against_the_announcer {
            continue;
        }
        let paid = &mut score.parts[announcer.index()].failed_claims;
        let cost = -written.abs();
        match bonus {
            Bonus::Trula => paid.trula = cost,
            Bonus::Kralji => paid.kralji = cost,
            Bonus::KraljUltimo => paid.kralj_ultimo = cost,
            Bonus::PagatUltimo => paid.pagat_ultimo = cost,
            Bonus::Valat => {}
        }
    }
}

/// The radelci of a deal (spec 010, criteria 26 to 30). `score` holds the
/// entries before any doubling and the radelci at the start of the deal
/// in `radelci_after`. `gives` is true when every seat gets a new radelc.
///
/// - A declarer with a radelc: its entry and the partner's are doubled
///   once, but not the mondfang (criteria 27 and 28; reading 5).
/// - A declarer who won cancels one radelc and gets +70 in `radelc`
///   (criterion 29, D117 B).
/// - Klop (no declarer): a seat that writes +70 with a radelc writes +140
///   and cancels one (D161).
/// - New radelci are added last, so this deal is not doubled by them.
pub(crate) fn apply_radelci(
    mut score: Score,
    declarer: Option<Seat>,
    partner: Option<Seat>,
    gives: bool,
    rules: Rules,
) -> Score {
    let mut radelci = score.radelci_after;
    match declarer {
        Some(declarer) if radelci[declarer.index()] > 0 => {
            for seat in [Some(declarer), partner].into_iter().flatten() {
                score.parts[seat.index()] = score.parts[seat.index()].doubled();
            }
            // S33 b (spec 036, reading 11): the next game as declarer uses
            // a radelc, won or lost.
            if score.won || rules.radelc_cancel == RadelcCancel::NextGame {
                radelci[declarer.index()] -= 1;
                score.parts[declarer.index()].radelc = RADELC_CANCELLED;
            }
        }
        Some(_) => {}
        None => {
            for seat in Seat::ALL {
                let parts = &mut score.parts[seat.index()];
                if parts.klop == KLOP_EMPTY && radelci[seat.index()] > 0 {
                    parts.klop = 2 * KLOP_EMPTY;
                    parts.radelc = RADELC_CANCELLED;
                    radelci[seat.index()] -= 1;
                }
            }
        }
    }
    if gives {
        for count in &mut radelci {
            *count = count.saturating_add(1);
        }
    }
    score.radelci_after = radelci;
    score
}

/// What a cancelled radelc adds in training (D117 B): the 70 a leftover
/// radelc costs at the end of a session (D44, D88).
pub const RADELC_CANCELLED: i32 = 70;
/// Klop: a seat with 35 points or more (S28 b).
pub const KLOP_FULL: i32 = -70;
/// Klop: a seat that won no trick.
pub const KLOP_EMPTY: i32 = 70;
/// Klop: the points from which a seat is full (S28 b, 35 or more).
pub const KLOP_FULL_POINTS: u8 = 35;

/// Minus the points rounded to the nearest 5 (S25 a): 12 is -10, 13 is
/// -15. A count is a whole number, so there are no ties.
pub const fn klop_rounded(points: u8) -> i32 {
    -((points as i32 + 2).div_euclid(5) * 5)
}

/// The score of a klop (spec 010, criteria 11 to 14). `piles` are each
/// seat's cards at the end, talon cards included; `tricks_won` how many
/// tricks each seat took. Radelci as in [`apply_radelci`].
pub(crate) fn score_klop(
    piles: [CardSet; 4],
    tricks_won: [usize; 4],
    radelci: [u8; 4],
    rules: Rules,
) -> Score {
    let mut parts = [ScoreParts::default(); 4];
    let points = piles.map(points::count);
    // S28 (reading 8) and S25 (reading 6).
    let full = points.map(|p| p >= rules.klop_full.from_points());
    let empty = tricks_won.map(|t| t == 0);
    let someone = full.iter().chain(empty.iter()).any(|&x| x);
    for seat in 0..4 {
        parts[seat].klop = if full[seat] {
            KLOP_FULL
        } else if empty[seat] {
            KLOP_EMPTY
        } else if someone {
            0
        } else {
            -rules.rounding.apply(points[seat] as i32)
        };
    }
    apply_radelci(
        Score {
            parts,
            declarer_points: 0,
            opponents_points: 0,
            won: false,
            won_on_a_card: false,
            radelci_after: radelci,
        },
        None,
        None,
        rules.radelc_triggers != RadelcTriggers::Off,
        rules,
    )
}

/// What the scoring of a high contract needs to know.
pub(crate) struct HighOutcome<'a> {
    pub contract: Contract,
    pub declarer: Seat,
    /// The tricks played; fewer than twelve after an early end (D163).
    pub tricks: &'a [Trick],
    /// The declarer's tricks; in solo brez the talon is not in it.
    pub declarer_pile: CardSet,
    pub round: &'a Round,
    pub radelci: [u8; 4],
    pub rules: Rules,
}

/// The score of berač, solo brez, odprti berač, barvni valat or valat
/// (spec 010, criteria 18, 21, 22 and 24). The declarer alone writes the
/// flat value for a win, minus it for a loss, in the game part, times the
/// kontra on the game (D162). No bonus. No difference, but under S31 b
/// solo brez adds one, as a normal contract of value 80 (spec 036,
/// reading 9). A mond lost to the škis in play costs the S29 value (20 or
/// 21) in solo brez only; a mond in the talon costs nothing.
pub(crate) fn score_high(outcome: &HighOutcome<'_>) -> Score {
    let contract = outcome.contract;
    let declarer = outcome.declarer;
    let declarer_tricks = outcome
        .tricks
        .iter()
        .filter(|trick| trick.winner == declarer)
        .count();
    let declarer_points = points::count(outcome.declarer_pile);
    let opponents_points = points::count(outcome.declarer_pile.complement());
    let won = match contract {
        Contract::Berac | Contract::OdprtiBerac => {
            declarer_tricks == 0 && outcome.tricks.len() == crate::play::TRICKS
        }
        Contract::SoloBrez => wins_on_card_points(points::thirds(outcome.declarer_pile)),
        _ => declarer_tricks == crate::play::TRICKS,
    };
    let won_on_a_card =
        contract == Contract::SoloBrez && points::thirds(outcome.declarer_pile) == THIRDS_TO_WIN;
    let value = contract.flat_value().unwrap_or(0);
    let times = announce::multiplier(outcome.round.level(Target::Game));
    let mut parts = [ScoreParts::default(); 4];
    parts[declarer.index()].game = if won { value } else { -value } * times;
    if contract == Contract::SoloBrez {
        // S31 b (spec 036, reading 9): 80 and the difference, as a normal
        // contract of value 80, both times the kontra.
        if outcome.rules.solo_brez == SoloBrez::PlusDifference {
            let points = count_of_thirds(points::thirds(outcome.declarer_pile));
            parts[declarer.index()].difference =
                difference_under(points, outcome.rules.rounding) * times;
        }
        charge_mondfang(&mut parts, outcome.tricks, outcome.rules);
    }
    apply_radelci(
        Score {
            parts,
            declarer_points,
            opponents_points,
            won,
            won_on_a_card,
            radelci_after: outcome.radelci,
        },
        Some(declarer),
        None,
        outcome.rules.radelc_triggers == RadelcTriggers::KlopHighValat,
        outcome.rules,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_examples() {
        assert_eq!(rounded_difference(43), 10);
        assert_eq!(rounded_difference(37), 0);
        assert_eq!(rounded_difference(21), -15);
        assert_eq!(rounded_difference(35), 0);
        assert_eq!(rounded_difference(38), 5);
        assert_eq!(rounded_difference(32), -5);
    }
}
