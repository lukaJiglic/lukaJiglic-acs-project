//! "Računalo" (spec 052): what each player writes after a deal at a real
//! table, from what the players count there. No card is entered.
//!
//! The engine scores tricks and piles, not such a summary, and it is not
//! changed for this (reading 2). So the rules of its `score.rs` are written
//! here a second time for a summary, with the engine's own amounts, and
//! `tests/calculator.rs` holds the two together over random whole deals.

use serde::{Deserialize, Serialize};
use tarok_engine::score::{self, ScoreParts};
use tarok_engine::{Contract, Rules};

use crate::table::DealResult;

const SEATS: usize = 4;
/// The points of a deal.
const ALL_POINTS: u8 = 70;
/// Without the talon: its six cards have two points at least.
const MOST_WITHOUT_TALON: u8 = 68;
/// What a pile with the trula and one with the four kings has at least: three
/// and four cards of 13 thirds.
const TRULA_POINTS: u8 = 13;
const KRALJI_POINTS: u8 = 17;
/// The kontra targets, in the order of `Target::ALL`.
const GAME: usize = 0;
const TRULA: usize = 1;
const KRALJI: usize = 2;
const KRALJ_ULTIMO: usize = 3;
const PAGAT_ULTIMO: usize = 4;
const VALAT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    /// The declarer and the partner.
    Declarers,
    Opponents,
}

/// A bonus: who announced it, and which side made it. For a side that
/// announced and did not make it, `side` is empty or the other side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Claim {
    #[serde(default)]
    pub by: Option<u8>,
    #[serde(default)]
    pub side: Option<Side>,
}

/// A deal as it is told at the table. Seats are 0 to 3.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Sheet {
    /// The text form; missing or empty is the Default.
    #[serde(default)]
    pub rules: Option<String>,
    pub radelci: [u8; SEATS],
    /// 0 (klop) to 11 (valat), the ladder.
    pub contract: u8,
    #[serde(default)]
    pub declarer: Option<u8>,
    /// None: the declarer played alone.
    #[serde(default)]
    pub partner: Option<u8>,
    /// Card points of the declarer's side: a normal contract or solo brez.
    /// Not needed after a valat; the result then says 0 for it, or 70.
    #[serde(default)]
    pub points: Option<u8>,
    /// Beside 35 points: a card was left over, so the deal is won (S24 b).
    #[serde(default)]
    pub on_a_card: bool,
    /// Berač and valat, also the open and the barvni one: the aim was met.
    #[serde(default)]
    pub won: Option<bool>,
    /// Klop: the card points of each seat. A seat with 0 took no trick: the
    /// four cards of a trick are a point at least.
    #[serde(default)]
    pub klop: Option<[u8; SEATS]>,
    #[serde(default)]
    pub trula: Claim,
    #[serde(default)]
    pub kralji: Claim,
    /// `side`: the side that took the last trick with the called king in it.
    #[serde(default)]
    pub kralj_ultimo: Claim,
    /// `side`: the side that took the last trick with the pagat in it,
    /// whoever played the pagat.
    #[serde(default)]
    pub pagat_ultimo: Claim,
    /// Who played the pagat to the last trick. Needed under S41 b when
    /// nobody announced it.
    #[serde(default)]
    pub pagat_player: Option<u8>,
    /// `side`: the side that took all twelve tricks.
    #[serde(default)]
    pub valat: Claim,
    /// The levels of game, trula, kralji, kralj ultimo, pagat ultimo, valat.
    #[serde(default)]
    pub kontra: [u8; 6],
    /// Who lost the mond.
    #[serde(default)]
    pub mond: Option<u8>,
}

impl Sheet {
    /// The five claims in the order of `Bonus::ALL`.
    fn claims(&self) -> [Claim; 5] {
        [
            self.trula,
            self.kralji,
            self.kralj_ultimo,
            self.pagat_ultimo,
            self.valat,
        ]
    }
}

/// What of a sheet cannot be (criterion 4). The page has a line for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Refused {
    Rules,
    Contract,
    Declarer,
    Partner,
    Points,
    /// All 70 for one side: that is a valat.
    AllTricks,
    /// More than a declarer can have without the talon.
    Talon,
    /// Fewer points than the bonus cards of that side hold.
    BonusPoints,
    KlopPoints,
    Won,
    KraljUltimo,
    LastTrick,
    /// The card of the last trick is also one of the trula or the kings.
    LastCard,
    PagatPlayer,
    Kontra,
    Mond,
    Announced,
}

/// A deal with a declarer, its seats checked.
struct Deal<'a> {
    sheet: &'a Sheet,
    rules: Rules,
    contract: Contract,
    declarer: usize,
    partner: Option<usize>,
}

impl Deal<'_> {
    fn side_of(&self, seat: u8) -> Side {
        let seat = usize::from(seat);
        if seat == self.declarer || Some(seat) == self.partner {
            Side::Declarers
        } else {
            Side::Opponents
        }
    }

    fn times(&self, target: usize) -> i32 {
        1 << self.sheet.kontra[target]
    }

    /// What the declarer's side writes for a bonus: `silent`, or `loud` times
    /// its kontra once it was announced.
    fn bonus(&self, claim: Claim, target: usize, silent: i32, loud: i32) -> i32 {
        let written = |side: Side, amount: i32| match side {
            Side::Declarers => amount,
            Side::Opponents => -amount,
        };
        match (claim.by, claim.side) {
            (Some(by), made) => {
                let owner = self.side_of(by);
                let amount = if made == Some(owner) { loud } else { -loud };
                written(owner, amount) * self.times(target)
            }
            (None, Some(side)) => written(side, silent),
            (None, None) => 0,
        }
    }
}

/// How a deal with a declarer ended.
struct End {
    won: bool,
    won_on_a_card: bool,
    points: u8,
    /// Every seat gets a radelc.
    gives: bool,
}

/// The result of a deal, as the engine gives it for a played one.
pub fn calculate(sheet: &Sheet) -> Result<DealResult, Refused> {
    let result = once(sheet)?;
    // As `result_on`: a seat whose entry differs without radelci was doubled.
    let plain = once(&Sheet {
        radelci: [0; SEATS],
        ..sheet.clone()
    })?;
    let doubled = std::array::from_fn(|s| result.entries[s] != plain.entries[s]);
    Ok(DealResult { doubled, ..result })
}

fn once(sheet: &Sheet) -> Result<DealResult, Refused> {
    let rules = Rules::parse(sheet.rules.as_deref().unwrap_or("")).map_err(|_| Refused::Rules)?;
    let contract = Contract::from_index(usize::from(sheet.contract))
        .filter(|c| c.is_played() || rules.extra_contracts)
        .ok_or(Refused::Contract)?;
    check(sheet, contract, rules)?;
    if contract == Contract::Klop {
        return klop(sheet, rules);
    }
    let seat = |s: u8| Some(usize::from(s)).filter(|&s| s < SEATS);
    let declarer = sheet.declarer.and_then(seat).ok_or(Refused::Declarer)?;
    let partner = match sheet.partner {
        None => None,
        Some(p) => Some(
            seat(p)
                .filter(|&p| p != declarer && contract.calls_king())
                .ok_or(Refused::Partner)?,
        ),
    };
    let deal = Deal {
        sheet,
        rules,
        contract,
        declarer,
        partner,
    };
    if contract.is_normal() {
        normal(&deal)
    } else {
        high(&deal)
    }
}

/// The seats, and what the contract does not have.
fn check(sheet: &Sheet, contract: Contract, rules: Rules) -> Result<(), Refused> {
    let claims = sheet.claims();
    let normal = contract.is_normal();
    for claim in claims {
        let known = claim.by.is_none_or(|by| usize::from(by) < SEATS);
        if !known || (!normal && claim != Claim::default()) {
            return Err(Refused::Announced);
        }
    }
    let most = rules.kontra_levels.max_level();
    for (target, &level) in sheet.kontra.iter().enumerate() {
        // Neither a klop nor a bonus that nobody announced has a kontra.
        let there = match target {
            GAME => contract != Contract::Klop,
            _ => claims[target - 1].by.is_some(),
        };
        if level > most || (level > 0 && !there) {
            return Err(Refused::Kontra);
        }
    }
    let costs = normal || contract == Contract::SoloBrez;
    if sheet
        .mond
        .is_some_and(|m| usize::from(m) >= SEATS || !costs)
    {
        return Err(Refused::Mond);
    }
    Ok(())
}

/// The points of the declarer's side, whole and in thirds. The thirds are
/// exact only as far as winning needs them.
fn points_of(sheet: &Sheet) -> Result<(u8, u16), Refused> {
    let points = sheet
        .points
        .filter(|&p| p <= ALL_POINTS)
        .ok_or(Refused::Points)?;
    let card = points == 35 && sheet.on_a_card;
    Ok((points, 3 * u16::from(points) + u16::from(card)))
}

fn normal(deal: &Deal<'_>) -> Result<DealResult, Refused> {
    let (sheet, rules) = (deal.sheet, deal.rules);
    let king = sheet.kralj_ultimo;
    if king != Claim::default() {
        // Only the holder of the called king may announce it.
        let ours = king.by.is_none_or(|by| deal.side_of(by) == Side::Declarers);
        if !deal.contract.calls_king() || !ours {
            return Err(Refused::KraljUltimo);
        }
    }
    let pagat = sheet.pagat_ultimo;
    if king.side.is_some() && pagat.side.is_some() && king.side != pagat.side {
        return Err(Refused::LastTrick);
    }
    // Such a card is in the pile of the side that took the trick with it.
    for (all, last) in [(sheet.trula, pagat), (sheet.kralji, king)] {
        if all.side.is_some() && last.side.is_some() && all.side != last.side {
            return Err(Refused::LastCard);
        }
    }
    // S41 b: only the pagat's player writes pagat ultimo. Who announced it
    // held the pagat.
    let by_player = rules.letter("S41") == Some('b');
    let player = pagat.by.or(sheet.pagat_player);
    let no_valat = sheet.valat == Claim::default();
    if player.is_some_and(|p| usize::from(p) >= SEATS)
        || sheet.pagat_player.is_some_and(|p| Some(p) != player)
        || (by_player && no_valat && pagat.side.is_some() && player.is_none())
    {
        return Err(Refused::PagatPlayer);
    }

    let mut side = ScoreParts::default();
    let end = if !no_valat {
        // A valat, made or only announced, takes the place of everything but
        // a lost mond.
        side.valat = deal.bonus(
            sheet.valat,
            VALAT,
            score::SILENT_VALAT,
            score::ANNOUNCED_VALAT,
        );
        End {
            won: side.valat > 0,
            won_on_a_card: false,
            points: match sheet.valat.side {
                Some(Side::Declarers) => ALL_POINTS,
                _ => sheet.points.unwrap_or(0).min(ALL_POINTS),
            },
            gives: rules.letter("S32") == Some('a'),
        }
    } else {
        let (points, thirds) = points_of(sheet)?;
        // Each side has a trick, and a trick has a point at least.
        if points == 0 || points == ALL_POINTS {
            return Err(Refused::AllTricks);
        }
        for (of, count) in [
            (Side::Declarers, points),
            (Side::Opponents, ALL_POINTS - points),
        ] {
            let has = |claim: Claim, points: u8| if claim.side == Some(of) { points } else { 0 };
            if count < has(sheet.trula, TRULA_POINTS) + has(sheet.kralji, KRALJI_POINTS) {
                return Err(Refused::BonusPoints);
            }
        }
        let (game, difference) =
            score::game_and_difference_under(deal.contract, thirds, rules.rounding)
                .expect("a normal contract");
        side.game = game * deal.times(GAME);
        side.difference = difference * deal.times(GAME);
        side.trula = deal.bonus(
            sheet.trula,
            TRULA,
            score::SILENT_TRULA,
            score::ANNOUNCED_TRULA,
        );
        side.kralji = deal.bonus(
            sheet.kralji,
            KRALJI,
            score::SILENT_KRALJI,
            score::ANNOUNCED_KRALJI,
        );
        // S15 b: more when the declarer held the called king, so when there
        // is no partner.
        let (silent, loud) = if rules.letter("S15") == Some('b') && deal.partner.is_none() {
            (
                score::SILENT_KRALJ_ULTIMO_DECLARER,
                score::ANNOUNCED_KRALJ_ULTIMO_DECLARER,
            )
        } else {
            (score::SILENT_KRALJ_ULTIMO, score::ANNOUNCED_KRALJ_ULTIMO)
        };
        side.kralj_ultimo = deal.bonus(king, KRALJ_ULTIMO, silent, loud);
        side.pagat_ultimo = deal.bonus(
            pagat,
            PAGAT_ULTIMO,
            score::SILENT_PAGAT_ULTIMO,
            score::ANNOUNCED_PAGAT_ULTIMO,
        );
        End {
            won: score::wins_on_card_points(thirds),
            won_on_a_card: thirds == score::THIRDS_TO_WIN,
            points,
            gives: false,
        }
    };

    let ultimo = side.pagat_ultimo;
    let alone = player.filter(|_| by_player && ultimo != 0);
    if alone.is_some() {
        side.pagat_ultimo = 0;
    }
    let mut parts = [ScoreParts::default(); SEATS];
    parts[deal.declarer] = side;
    if let Some(partner) = deal.partner {
        parts[partner] = side;
    }
    if let Some(player) = alone {
        parts[usize::from(player)].pagat_ultimo = match deal.side_of(player) {
            Side::Declarers => ultimo,
            Side::Opponents => -ultimo,
        };
    }
    Ok(finish(deal, parts, end))
}

/// Berač, solo brez, valat, and the two contracts of the switch S6.
fn high(deal: &Deal<'_>) -> Result<DealResult, Refused> {
    let (sheet, rules) = (deal.sheet, deal.rules);
    let mut declarer = ScoreParts::default();
    let mut end = End {
        won: false,
        won_on_a_card: false,
        points: 0,
        gives: rules.letter("S32") == Some('a'),
    };
    if deal.contract == Contract::SoloBrez {
        let (points, thirds) = points_of(sheet)?;
        if points > MOST_WITHOUT_TALON {
            return Err(Refused::Talon);
        }
        end.points = points;
        end.won = score::wins_on_card_points(thirds);
        end.won_on_a_card = thirds == score::THIRDS_TO_WIN;
        if rules.letter("S31") == Some('b') {
            declarer.difference =
                score::difference_under(points, rules.rounding) * deal.times(GAME);
        }
    } else {
        end.won = sheet.won.ok_or(Refused::Won)?;
    }
    let value = deal.contract.flat_value().expect("a high contract");
    declarer.game = if end.won { value } else { -value } * deal.times(GAME);
    let mut parts = [ScoreParts::default(); SEATS];
    parts[deal.declarer] = declarer;
    Ok(finish(deal, parts, end))
}

/// The lost mond, the declarer's radelc and the partner's half.
fn finish(deal: &Deal<'_>, mut parts: [ScoreParts; SEATS], end: End) -> DealResult {
    let (sheet, rules, declarer) = (deal.sheet, deal.rules, deal.declarer);
    if let Some(mond) = sheet.mond {
        parts[usize::from(mond)].mondfang = rules.mondfang.entry();
    }
    let mut radelci = sheet.radelci;
    if radelci[declarer] > 0 {
        for seat in [Some(declarer), deal.partner].into_iter().flatten() {
            for part in shared(&mut parts[seat]) {
                *part *= 2;
            }
        }
        if end.won || rules.letter("S33") == Some('b') {
            radelci[declarer] -= 1;
            parts[declarer].radelc = score::RADELC_CANCELLED;
        }
    }
    if let Some(partner) = deal.partner
        && rules.letter("S26") == Some('b')
    {
        halve(&mut parts, declarer, partner, rules);
    }
    if end.gives {
        radelci = radelci.map(|r| r.saturating_add(1));
    }
    DealResult {
        declarer_points: end.points,
        opponents_points: ALL_POINTS - end.points,
        declarer_won: end.won,
        won_on_a_card: end.won_on_a_card,
        ..written(sheet, parts, radelci)
    }
}

/// The parts that a radelc doubles and that the partner shares, in the order
/// of the result.
fn shared(p: &mut ScoreParts) -> [&mut i32; 7] {
    [
        &mut p.game,
        &mut p.difference,
        &mut p.trula,
        &mut p.kralji,
        &mut p.kralj_ultimo,
        &mut p.pagat_ultimo,
        &mut p.valat,
    ]
}

/// S26 b: the partner writes half of the declarer's entry without the mond,
/// a half rounded away from zero. Each part is halved toward zero, and what
/// is left goes to the first one that is not zero. Under S41 b each keeps its
/// own pagat ultimo.
fn halve(parts: &mut [ScoreParts; SEATS], declarer: usize, partner: usize, rules: Rules) {
    let mut whole = parts[declarer];
    let own_pagat = (rules.letter("S41") == Some('b')).then_some(parts[partner].pagat_ultimo);
    if own_pagat.is_some() {
        whole.pagat_ultimo = 0;
    }
    let from = shared(&mut whole).map(|p| *p);
    let sum: i32 = from.iter().sum();
    let target = sum.signum() * ((sum.abs() + 1) / 2);
    let mut half = from.map(|p| p / 2);
    if let Some(first) = from.iter().position(|&p| p != 0) {
        half[first] += target - half.iter().sum::<i32>();
    }
    for (part, value) in shared(&mut parts[partner]).into_iter().zip(half) {
        *part = value;
    }
    if let Some(own) = own_pagat {
        parts[partner].pagat_ultimo = own;
    }
}

fn klop(sheet: &Sheet, rules: Rules) -> Result<DealResult, Refused> {
    if sheet.declarer.is_some() || sheet.partner.is_some() {
        return Err(Refused::Declarer);
    }
    let points = sheet.klop.ok_or(Refused::KlopPoints)?;
    // Each pile is rounded on its own, by a third at most: three or four of
    // them sum to 70 or one off, two to 70.
    let sum: u16 = points.iter().map(|&p| u16::from(p)).sum();
    let off = u16::from(points.iter().filter(|&&p| p > 0).count() > 2);
    if sum.abs_diff(u16::from(ALL_POINTS)) > off {
        return Err(Refused::KlopPoints);
    }
    let full = points.map(|p| p >= rules.klop_full.from_points());
    let empty = points.map(|p| p == 0);
    let someone = full.into_iter().chain(empty).any(|x| x);
    let mut radelci = sheet.radelci;
    let mut parts = [ScoreParts::default(); SEATS];
    for s in 0..SEATS {
        parts[s].klop = if full[s] {
            score::KLOP_FULL
        } else if empty[s] {
            score::KLOP_EMPTY
        } else if someone {
            0
        } else {
            -rules.rounding.apply(i32::from(points[s]))
        };
        // A radelc doubles only the entry of a seat without a trick (D161).
        if empty[s] && radelci[s] > 0 {
            parts[s].klop *= 2;
            parts[s].radelc = score::RADELC_CANCELLED;
            radelci[s] -= 1;
        }
    }
    if rules.letter("S32") != Some('c') {
        radelci = radelci.map(|r| r.saturating_add(1));
    }
    Ok(written(sheet, parts, radelci))
}

/// The result with these parts: no points and nothing won.
fn written(sheet: &Sheet, parts: [ScoreParts; SEATS], radelci_after: [u8; SEATS]) -> DealResult {
    DealResult {
        entries: parts.map(|p| p.entry()),
        parts: parts.map(|p| {
            [
                p.game,
                p.difference,
                p.trula,
                p.kralji,
                p.kralj_ultimo,
                p.pagat_ultimo,
                p.valat,
                p.mondfang,
                p.klop,
                p.radelc,
            ]
        }),
        radelci_before: sheet.radelci,
        radelci_after,
        declarer_points: 0,
        opponents_points: 0,
        declarer_won: false,
        won_on_a_card: false,
        contract: Some(sheet.contract),
        declarer: sheet.declarer,
        partner: sheet.partner,
        announced: sheet.claims().map(|c| c.by),
        kontra: sheet.kontra,
        record: String::new(),
        doubled: [false; SEATS],
    }
}
