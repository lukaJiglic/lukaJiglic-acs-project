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
//! the contract is set ([`Mode`]): in klop the three seats after
//! forehand pass and forehand names klop; in berač a seat dealt a berač
//! hand ([`SetContract`]) bids berač and the others pass. Klop has no sides:
//! there one seat ([`klop_seat`]) plays the style and the number is that
//! seat's entry.

use std::sync::Arc;

use tarok_engine::{Contract, Game, Phase, Rules, Seat};

use crate::Model;
use crate::arena::deal_of;
use crate::net::{ChoiceRule, NetBot};
use crate::random::{Key, Letter, RandomBot};
use crate::rule_v0::RuleBot;
use crate::set_contract::SetContract;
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

/// How deal `d` of the seed is dealt: its engine seed, the dealer and the
/// contract. In berač the declarer is seat `(d mod 4)` after the dealer.
pub fn set_deal(seed: u64, d: u64, mode: Mode) -> (u64, Seat, SetContract) {
    let (deal_seed, _, dealer) = deal_of(seed, d);
    let contract = match mode {
        Mode::Natural => SetContract::Natural,
        Mode::Klop => SetContract::Klop,
        Mode::Berac => SetContract::Berac(dealer.plus((d % 4) as usize)),
    };
    (deal_seed, dealer, contract)
}

/// One seat: the base network before the cards, a style per side in card
/// play, and the set contract.
struct SideBot {
    base: NetBot,
    /// Card play on the declarer's side, and in defence (or in klop).
    cards: [Box<dyn Bot>; 2],
    contract: SetContract,
}

impl Bot for SideBot {
    fn act(&mut self, view: &BotView<'_>) -> crate::view::Choice {
        if let Some(action) = self.contract.bid(view) {
            return crate::view::Choice { action, line: None };
        }
        if view.public().phase() != Phase::Play {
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
    let (deal_seed, dealer, contract) = set_deal(seed, d, mode);
    let mut game = Game::with_rules(&contract.deal(deal_seed), dealer, [0; 4], Rules::DEFAULT);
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
                contract,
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
