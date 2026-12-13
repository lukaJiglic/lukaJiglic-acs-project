//! E7 of spec 033 (criteria 13 and 14): team play. Teams are the true
//! teams (reading 3), in every contract with a declarer (D262): the
//! declarer and the partner, the two seats not called, and the three
//! opponents of a declarer alone. Three groups: with a partner (tri, dve,
//! ena), declarer alone (solo, valat, the called king in the talon or the
//! declarer's hand) and berač. Klop has no teams.
//!
//! A *spot* is a card play where a teammate of the seat to act wins the
//! trick so far and the seat has more than one legal card. Berač has no
//! spots: each seat must beat the trick if it can, so there is no choice to
//! leave it with a teammate, and card points do not count. Its deals enter
//! criterion 14 with the declarer's result only.
//! At each spot three choices are measured: the card the game played (the
//! model's, in the model's self-play), `rule-v0`'s card in the same view,
//! and random legal play (the mean over the legal cards). Measures:
//! - the card points played; and, where the legal cards differ in value,
//!   whether the card is a highest-point legal card ("smearing");
//! - where some legal card would take the trick and some would leave it
//!   with the teammate: whether the choice takes it from the teammate.
//!
//! Both shares leave out the spots where every choice is the same (the
//! review pass found half the spots tied in value and four in five with no
//! choice about the trick).
//!
//! Each is split by side and by whether the partner is public.
//! Criterion 14: who leads the called suit and in which trick.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use tarok_engine::rules::TrulaTrick;
use tarok_engine::trick::{winner_colour_under, winner_so_far_under};
use tarok_engine::{Action, Card, Contract, Deal, EventKind, Game, Phase, PublicPartner, Seat};

use crate::rule_v0::RuleBot;
use crate::view::{Bot, BotView};

/// The groups of contracts with teams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Tri, dve or ena with a partner.
    Partner = 0,
    /// A positive contract with the declarer alone.
    Alone = 1,
    /// Berač and odprti berač.
    Berac = 2,
}

impl Group {
    pub const ALL: [Group; 3] = [Group::Partner, Group::Alone, Group::Berac];

    pub const fn name(self) -> &'static str {
        match self {
            Group::Partner => "with a partner",
            Group::Alone => "declarer alone",
            Group::Berac => "berac",
        }
    }
}

/// The group of a game, `None` in klop (and before the contract).
pub fn group(game: &Game) -> Option<Group> {
    let public = game.public();
    let contract = public.contract()?;
    if contract == Contract::Klop || public.declarer().is_none() {
        return None;
    }
    Some(if contract.is_negative() {
        Group::Berac
    } else if game.full().partner().is_some() {
        Group::Partner
    } else {
        Group::Alone
    })
}

/// One spot.
#[derive(Clone, Debug)]
pub struct Spot {
    pub seat: Seat,
    pub group: Group,
    /// The seat is on the declarer's side.
    pub declarer_side: bool,
    /// All know who the partner is (or that there is none).
    pub partner_public: bool,
    pub legal: Vec<Card>,
    /// The cards of the trick so far.
    pub trick: Vec<Card>,
    /// The position in `trick` of the teammate's winning card.
    pub teammate_position: usize,
    /// The trula rule in force (S40): who takes a trick.
    pub trula: TrulaTrick,
    /// Barvni valat: a tarok does not take a led suit.
    pub colour: bool,
}

/// The spot of a position, if it is one.
pub fn spot(game: &Game) -> Option<Spot> {
    if game.phase() != Phase::Play {
        return None;
    }
    let group = group(game)?;
    if group == Group::Berac {
        return None;
    }
    let public = game.public();
    let seat = game.to_act()?;
    let trick = public.current_trick();
    if trick.is_empty() {
        return None;
    }
    let position = crate::rule_v0::trick_winner(public, trick);
    let winner = public.leader()?.plus(position);
    let full = game.full();
    if full.on_declarer_side(winner) != full.on_declarer_side(seat) {
        return None;
    }
    let legal: Vec<Card> = game
        .legal_actions()
        .iter()
        .filter_map(|a| match a {
            Action::Play(card) => Some(card),
            _ => None,
        })
        .collect();
    if legal.len() < 2 {
        return None;
    }
    Some(Spot {
        seat,
        group,
        declarer_side: full.on_declarer_side(seat),
        partner_public: public.partner() != PublicPartner::NotKnown,
        legal,
        trick: trick.to_vec(),
        teammate_position: position,
        trula: public.rules().trula_trick,
        colour: public.contract() == Some(Contract::BarvniValat),
    })
}

/// The measures of one choice at a spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub points: f64,
    /// The legal cards differ in value.
    pub values_differ: bool,
    /// 1 if the card is a highest-point legal card.
    pub highest: f64,
    /// Some legal card takes the trick and some leaves it with the teammate.
    pub take_or_keep: bool,
    /// 1 if the card takes the trick from the teammate.
    pub overtake: f64,
}

fn takes(spot: &Spot, card: Card) -> bool {
    let mut cards = spot.trick.clone();
    cards.push(card);
    let at = if spot.colour {
        winner_colour_under(&cards, spot.trula)
    } else {
        winner_so_far_under(&cards, spot.trula)
    };
    at == spot.trick.len()
}

fn take_or_keep(spot: &Spot) -> bool {
    spot.legal.iter().any(|&c| !takes(spot, c)) && spot.legal.iter().any(|&c| takes(spot, c))
}

fn values_differ(spot: &Spot) -> bool {
    spot.legal
        .iter()
        .any(|c| c.value() != spot.legal[0].value())
}

pub fn choice(spot: &Spot, card: Card) -> Measure {
    let top = spot.legal.iter().map(|c| c.value()).max().unwrap_or(0);
    Measure {
        points: f64::from(card.value()),
        values_differ: values_differ(spot),
        highest: f64::from(u8::from(card.value() == top)),
        take_or_keep: take_or_keep(spot),
        overtake: f64::from(u8::from(takes(spot, card))),
    }
}

pub fn random_choice(spot: &Spot) -> Measure {
    let n = spot.legal.len() as f64;
    let each: Vec<Measure> = spot.legal.iter().map(|&c| choice(spot, c)).collect();
    Measure {
        points: each.iter().map(|m| m.points).sum::<f64>() / n,
        values_differ: values_differ(spot),
        highest: each.iter().map(|m| m.highest).sum::<f64>() / n,
        take_or_keep: take_or_keep(spot),
        overtake: each.iter().map(|m| m.overtake).sum::<f64>() / n,
    }
}

/// Sums over spots.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub positions: u64,
    pub points: f64,
    /// Spots where the legal cards differ in value.
    pub value_positions: u64,
    /// Of those, the highest-point plays.
    pub highest: f64,
    /// Spots where some legal card takes the trick and some does not.
    pub keep_positions: u64,
    /// Of those, the takes from the teammate.
    pub overtakes: f64,
}

impl Cell {
    fn add(&mut self, m: Measure) {
        self.positions += 1;
        self.points += m.points;
        if m.values_differ {
            self.value_positions += 1;
            self.highest += m.highest;
        }
        if m.take_or_keep {
            self.keep_positions += 1;
            self.overtakes += m.overtake;
        }
    }
}

pub const CHOOSERS: [&str; 3] = ["model", "rule-v0", "random"];

#[derive(Clone, Debug, Default)]
pub struct TeamTable {
    /// By chooser (model, rule-v0, random), group, side (0 declarer's, 1
    /// opponents) and partner public (0 no, 1 yes).
    pub cells: [[[[Cell; 2]; 2]; 3]; 3],
    /// Leads of the called suit by the leader's role and the trick number,
    /// in deals with a partner.
    pub called_leads: BTreeMap<(&'static str, u8), u64>,
    /// Deals by group.
    pub deals: [u64; 3],
}

/// Tri, dve or ena with a partner: the declarer is not alone.
pub fn has_partner(game: &Game) -> bool {
    group(game) == Some(Group::Partner)
}

/// A finished game against the same game played out by `rule-v0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub group: Group,
    /// The declarer side's card points: the game's, then `rule-v0`'s.
    /// `None` where card points do not decide the game: valat, barvni valat
    /// and berač, which stop at the first trick that settles them.
    pub points: Option<(u8, u8)>,
    /// Whether the declarer won: the game, then `rule-v0`'s.
    pub won: (bool, bool),
}

/// Criterion 14: a finished game, and the same game from its first card on
/// played by `rule-v0` in all seats (same contract, talon, discards and
/// announcements). `None` in klop.
pub fn against_rule(game: &Game) -> Option<Outcome> {
    let group = group(game)?;
    let public = game.public();
    let mut g = Game::with_rules(
        &start_deal(game),
        public.dealer(),
        public.radelci(),
        public.rules(),
    );
    for action in game.full().actions() {
        if g.phase() == Phase::Play {
            break;
        }
        g.apply(action).expect("the game's own action");
    }
    let mut rule = RuleBot::new();
    while g.phase() != Phase::Over {
        let seat = g.to_act().expect("a seat to act");
        let view = BotView::new(g.public(), g.private(seat), g.legal_actions());
        g.apply(rule.act(&view).action)
            .expect("rule-v0 plays legally");
    }
    let (a, b) = (game.score().expect("over"), g.score().expect("over"));
    let contract = public.contract().expect("a contract");
    let counted =
        !contract.is_negative() && !matches!(contract, Contract::Valat | Contract::BarvniValat);
    Some(Outcome {
        group,
        points: counted.then(|| (a.declarer_points(), b.declarer_points())),
        won: (a.declarer_won(), b.declarer_won()),
    })
}

/// The deal before the first bid of a game.
pub fn start_deal(game: &Game) -> Deal {
    let full = game.full();
    let public = game.public();
    let mut hands = full.hands();
    for e in public.events() {
        if let (EventKind::Play(c), Some(s)) = (e.kind, e.seat) {
            hands[s.index()].insert(c);
        }
    }
    if let Some(d) = public.declarer() {
        hands[d.index()] = (hands[d.index()] | full.discards()) - public.taken_cards();
    }
    Deal::new(hands, full.talon()).expect("a game's own deal")
}

impl TeamTable {
    /// Adds a finished game: its spots, with the card the game played as
    /// the model's choice, and its leads of the called suit.
    pub fn add_game(&mut self, game: &Game) {
        let public = game.public();
        let Some(group) = group(game) else {
            return;
        };
        self.deals[group as usize] += 1;
        let mut g = Game::with_rules(
            &start_deal(game),
            public.dealer(),
            public.radelci(),
            public.rules(),
        );
        let mut rule = RuleBot::new();
        for action in game.full().actions() {
            if let (Some(s), Action::Play(played)) = (spot(&g), action) {
                let (k, side) = (s.group as usize, usize::from(!s.declarer_side));
                let open = usize::from(s.partner_public);
                self.cells[0][k][side][open].add(choice(&s, played));
                let view = BotView::new(g.public(), g.private(s.seat), g.legal_actions());
                let Action::Play(card) = rule.act(&view).action else {
                    unreachable!("rule-v0 plays a card in the card play")
                };
                self.cells[1][k][side][open].add(choice(&s, card));
                self.cells[2][k][side][open].add(random_choice(&s));
            }
            g.apply(action).expect("the game's own action");
        }
        if let (Group::Partner, Some(suit)) = (group, public.called_suit()) {
            let full = game.full();
            let declarer = public.declarer();
            for (i, trick) in public.tricks().iter().enumerate() {
                if trick.cards[0].suit() != Some(suit) {
                    continue;
                }
                let role = if Some(trick.leader) == declarer {
                    "declarer"
                } else if full.on_declarer_side(trick.leader) {
                    "partner"
                } else {
                    "opponent"
                };
                *self.called_leads.entry((role, i as u8 + 1)).or_default() += 1;
            }
        }
    }

    pub fn to_json(&self, model: &str, seed: u64) -> Value {
        let ratio = |a: f64, b: u64| {
            if b == 0 {
                Value::Null
            } else {
                json!(a / b as f64)
            }
        };
        let mut rows = Vec::new();
        for (who, name) in CHOOSERS.iter().enumerate() {
            for group in [Group::Partner, Group::Alone] {
                // Alone and in berač the declarer has no teammate.
                let sides = if group == Group::Partner { 0..2 } else { 1..2 };
                for side in sides {
                    for open in 0..2 {
                        let c = self.cells[who][group as usize][side][open];
                        rows.push(json!({
                        "chooser": name,
                        "group": group.name(),
                        "side": if side == 0 { "declarer's side" } else { "opponents" },
                        "partner_public": open == 1,
                        "spots": c.positions,
                        "mean_points": ratio(c.points, c.positions),
                        "value_spots": c.value_positions,
                        "highest_share": ratio(c.highest, c.value_positions),
                        "take_or_keep_spots": c.keep_positions,
                        "overtake_share": ratio(c.overtakes, c.keep_positions),
                        }));
                    }
                }
            }
        }
        let leads: Vec<Value> = self
            .called_leads
            .iter()
            .map(|((role, trick), n)| json!({"leader": role, "trick": trick, "count": n}))
            .collect();
        json!({
            "model": model,
            "seed": seed,
            "deals": Group::ALL.iter().map(|g| json!({"group": g.name(), "deals": self.deals[*g as usize]})).collect::<Vec<_>>(),
            "berac_note": "berac has no spots: each seat must beat if it can; its deals count in the comparison with rule-v0 by the declarer's result",
            "engine_version": tarok_engine::VERSION,
            "smearing": rows,
            "called_leads": leads,
        })
    }
}
