//! The table "one side's cards" (spec 040, finding 5; spec 042, reading 6
//! and criterion 7).
//!
//! Before the first card every seat is the base network (its most likely
//! action, home suits), so the contracts are the same in every line of the
//! table. In card play one side's cards change: the declarer's side, or
//! the defence. The other side plays as the base network. The number of a
//! line is the declarer's mean entry on the score sheet, and its
//! difference from the base network on both sides, on the same deals.
//!
//! Klop and berač do not come up in the network's own bidding, so there
//! the contract is set ([`Contract`] mode): in klop the three seats after
//! forehand pass and forehand names klop; in berač a seat dealt a berač
//! hand ([`berac_deal`]) bids berač and the others pass. Klop has no sides:
//! there one seat ([`klop_seat`]) plays the style and the number is that
//! seat's entry.

use std::sync::Arc;

use tarok_engine::vecenv::{deal_seed, first_dealer};
use tarok_engine::{
    Action, Card, CardSet, Contract, Deal, Game, Phase, Rules, Seat, shuffled_deck,
};

use crate::Model;
use crate::arena::deal_of;
use crate::net::{ChoiceRule, NetBot};
use crate::random::{Key, Letter, RandomBot};
use crate::rule_v0::{RuleBot, is_berac_hand};
use crate::view::{Bot, BotView};

/// How one side plays its cards.
#[derive(Clone)]
pub enum Style {
    Random,
    Rule,
    /// A network, its most likely card, or with the search of spec 040.
    Net {
        model: Arc<Model>,
        search: bool,
    },
}

impl Style {
    /// `random`, `rule`, `net:FILE` or `search:FILE`; the network reads
    /// home suits.
    pub fn parse(text: &str) -> Result<Style, String> {
        let load = |path: &str| -> Result<Arc<Model>, String> {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            Ok(Arc::new(
                Model::from_bytes(&bytes)
                    .map_err(|e| format!("{path}: {e}"))?
                    .with_home_suits(),
            ))
        };
        match text.split_once(':') {
            None if text == "random" => Ok(Style::Random),
            None if text == "rule" => Ok(Style::Rule),
            Some(("net", path)) => Ok(Style::Net {
                model: load(path)?,
                search: false,
            }),
            Some(("search", path)) => Ok(Style::Net {
                model: load(path)?,
                search: true,
            }),
            _ => Err(format!(
                "unknown style '{text}': random, rule, net:FILE or search:FILE"
            )),
        }
    }

    fn bot(&self, key: Key) -> Box<dyn Bot> {
        match self {
            Style::Random => Box::new(RandomBot::new(key)),
            Style::Rule => Box::new(RuleBot),
            Style::Net { model, search } => Box::new(NetBot::with_rule(
                Arc::clone(model),
                key,
                if *search {
                    ChoiceRule::Search
                } else {
                    ChoiceRule::LikelyEverywhere
                },
            )),
        }
    }
}

/// How the contract comes about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The base network bids.
    Natural,
    Klop,
    Berac,
}

impl Mode {
    pub fn parse(text: &str) -> Result<Mode, String> {
        match text {
            "natural" => Ok(Mode::Natural),
            "klop" => Ok(Mode::Klop),
            "berac" => Ok(Mode::Berac),
            _ => Err(format!(
                "unknown contract mode '{text}': natural, klop or berac"
            )),
        }
    }
}

/// Does the seat of `view` defend: an opponent of the declarer in card
/// play, as the seat itself knows it (the own role of the encoding, B4).
pub fn defends(view: &BotView<'_>) -> bool {
    let public = view.public();
    public.phase() == Phase::Play
        && public.contract() != Some(Contract::Klop)
        && public.declarer().is_some_and(|d| d != view.seat())
        && !view.own().is_called_partner()
}

/// A berač deal of the table: the deal `d` of the seed, dealt so that
/// seat `(d mod 4)` after the dealer gets a berač hand by `rule-v0`'s line
/// 2 ([`is_berac_hand`]): the first twelve cards of the shuffled deck that
/// fit it. The rest go to the other seats and the talon in deck order.
/// Such a hand comes to about one deal in ten thousand, so it is made, not
/// waited for.
pub fn berac_deal(seed: u64, d: u64) -> (Deal, Seat, Seat) {
    let deck = shuffled_deck(deal_seed(seed, d, 0, 0));
    let dealer = first_dealer(d, 0);
    let declarer = dealer.plus((d % 4) as usize);
    let mut own = CardSet::EMPTY;
    let mut rest = Vec::with_capacity(42);
    for card in deck {
        let with = own.union(CardSet::single(card));
        if own.len() < 12 && is_berac_hand_so_far(with) {
            own = with;
        } else {
            rest.push(card);
        }
    }
    let mut hands = [CardSet::EMPTY; 4];
    hands[declarer.index()] = own;
    let mut cards = rest.into_iter();
    for seat in Seat::ALL.into_iter().filter(|&s| s != declarer) {
        for card in cards.by_ref().take(12) {
            hands[seat.index()].insert(card);
        }
    }
    let talon: Vec<Card> = cards.collect();
    let talon = [talon[0], talon[1], talon[2], talon[3], talon[4], talon[5]];
    (
        Deal::new(hands, talon).expect("a whole deal"),
        dealer,
        declarer,
    )
}

/// Can `hand` still grow into a berač hand? The rule of [`is_berac_hand`]
/// is closed under taking cards away, so a hand that fits it so far is one
/// that does.
fn is_berac_hand_so_far(hand: CardSet) -> bool {
    is_berac_hand(hand)
}

/// One seat: the base network before the cards, a style per side in card
/// play, and the set contract.
struct SideBot {
    base: NetBot,
    /// Card play on the declarer's side, and in defence (or in klop).
    cards: [Box<dyn Bot>; 2],
    mode: Mode,
    /// The berač declarer.
    berac: Option<Seat>,
}

impl Bot for SideBot {
    fn act(&mut self, view: &BotView<'_>) -> crate::view::Choice {
        let phase = view.public().phase();
        let set = |action| crate::view::Choice { action, line: None };
        match (self.mode, phase) {
            (Mode::Klop, Phase::Bidding | Phase::ContractChoice) => {
                let klop = Action::Bid(Contract::Klop);
                return set(if view.legal().contains(klop) {
                    klop
                } else {
                    Action::Pass
                });
            }
            (Mode::Berac, Phase::Bidding | Phase::ContractChoice) => {
                let berac = Action::Bid(Contract::Berac);
                let mine = self.berac == Some(view.seat());
                return set(if mine && view.legal().contains(berac) {
                    berac
                } else if view.legal().contains(Action::Pass) {
                    Action::Pass
                } else {
                    view.legal().iter().next().expect("a legal action")
                });
            }
            _ => {}
        }
        if phase != Phase::Play {
            return self.base.act(view);
        }
        let side = usize::from(defends(view) || view.public().contract() == Some(Contract::Klop));
        self.cards[side].act(view)
    }
}

/// The seat that plays the style in klop deal `d`: the dealer's seat moves
/// with `d mod 4`, so this one moves with `d / 4`, and every four deals in
/// a row it stands in another place from the dealer. Forehand, who names
/// klop, is one of them.
pub fn klop_seat(dealer: Seat, d: u64) -> Seat {
    dealer.plus(((d / 4) % 4) as usize)
}

/// One deal of the table: the cards of the declarer's side by `declarer`,
/// those of the defence by `defence` (in klop: [`klop_seat`] by
/// `defence`, the others by `declarer`).
pub fn play(
    base: &Arc<Model>,
    seed: u64,
    d: u64,
    mode: Mode,
    declarer: &Style,
    defence: &Style,
) -> Game {
    let (deal, dealer, berac) = match mode {
        Mode::Berac => {
            let (deal, dealer, declarer) = berac_deal(seed, d);
            (deal, dealer, Some(declarer))
        }
        _ => {
            let (_, deal, dealer) = deal_of(seed, d);
            (deal, dealer, None)
        }
    };
    let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
    let mut bots: Vec<SideBot> = Seat::ALL
        .iter()
        .map(|&seat| {
            let key = Key {
                seed,
                deal: d,
                seat: seat.index() as u8,
                letter: Letter::A,
            };
            let cards = if mode == Mode::Klop {
                let s = if seat == klop_seat(dealer, d) {
                    defence
                } else {
                    declarer
                };
                [s.bot(key), s.bot(key)]
            } else {
                [declarer.bot(key), defence.bot(key)]
            };
            SideBot {
                base: NetBot::with_rule(Arc::clone(base), key, ChoiceRule::LikelyEverywhere),
                cards,
                mode,
                berac,
            }
        })
        .collect();
    while let Some(seat) = game.to_act() {
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let action = bots[seat.index()].act(&view).action;
        game.apply(action).expect("a legal action");
    }
    game
}

/// What a line of the table counts per deal: the group (0 with a partner,
/// 1 alone, 2 berač, 3 klop), the number (the declarer's entry, in klop
/// the style seat's) and whether the declarer won.
pub fn measure(game: &Game, d: u64) -> Option<(usize, f64, bool)> {
    let public = game.public();
    let score = game.score()?;
    if public.contract() == Some(Contract::Klop) {
        let seat = klop_seat(public.dealer(), d);
        return Some((3, f64::from(score.entry(seat)), false));
    }
    let declarer = public.declarer()?;
    let group = match crate::team_play::group(game)? {
        crate::team_play::Group::Partner => 0,
        crate::team_play::Group::Alone => 1,
        crate::team_play::Group::Berac => 2,
    };
    Some((
        group,
        f64::from(score.entry(declarer)),
        score.declarer_won(),
    ))
}
