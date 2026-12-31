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

use std::io::{Error, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tarok_engine::{Contract, Game, Phase, Rules, Seat};

use crate::Model;
use crate::arena::{deal_of, read_model};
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
    /// A network and how it picks its card.
    Net {
        model: Arc<Model>,
        rule: ChoiceRule,
    },
}

impl Style {
    /// `random`, `rule`, `net:FILE`, `search:FILE`, `likely-P-A:FILE` (spec
    /// 044), `exact-A-N-L:FILE` (spec 046) or `ahead-PHASES-N-L:FILE` (spec
    /// 047; only its cards count here); the network reads home suits. `FILE+BELIEF` adds a belief
    /// network ([`read_model`]).
    pub fn parse(text: &str) -> Result<Style, String> {
        let load = |path: &str| read_model(path).map(|m| Arc::new(m.with_home_suits()));
        match text.split_once(':') {
            None if text == "random" => Ok(Style::Random),
            None if text == "rule" => Ok(Style::Rule),
            Some(("net", path)) => Ok(Style::Net {
                model: load(path)?,
                rule: ChoiceRule::LikelyEverywhere,
            }),
            Some(("search", path)) => Ok(Style::Net {
                model: load(path)?,
                rule: ChoiceRule::Search,
            }),
            Some((name, path))
                if ["likely-", "exact-", "ahead-"]
                    .iter()
                    .any(|x| name.starts_with(x)) =>
            {
                Ok(Style::Net {
                    model: load(path)?,
                    rule: ChoiceRule::from_name(name)
                        .filter(|r| {
                            matches!(
                                r,
                                ChoiceRule::Likely(..)
                                    | ChoiceRule::Exact { .. }
                                    | ChoiceRule::Ahead { .. }
                            )
                        })
                        .ok_or(format!(
                            "unknown draws '{name}': likely-POOL-POWER or exact-POWER-HANDS-WEIGHT"
                        ))?,
                })
            }
            _ => Err(format!(
                "unknown style '{text}': random, rule, net:FILE, search:FILE, likely-P-A:FILE or exact-A-N-L:FILE"
            )),
        }
    }

    fn bot(&self, key: Key) -> Box<dyn Bot> {
        match self {
            Style::Random => Box::new(RandomBot::new(key)),
            Style::Rule => Box::new(RuleBot),
            Style::Net { model, rule } => {
                Box::new(NetBot::with_rule(Arc::clone(model), key, *rule))
            }
        }
    }
}

/// Who plays the declarer's side and who the defence, for each line of the
/// table. First the reference: `net` against `other`, on the side of the
/// first line. Then each line's style on its side against `other`. The
/// reference fits one side only, so `one_side` refuses lines of both. It is
/// needed when `other` is not `net`.
pub fn pairings(
    net: &Style,
    other: &Style,
    one_side: bool,
    lines: &[(&str, Style)],
) -> Result<Vec<(Style, Style)>, String> {
    let first = lines.first().ok_or("no line")?.0;
    std::iter::once(&(first, net.clone()))
        .chain(lines)
        .map(|(side, style)| match *side {
            _ if one_side && *side != first => Err("with other= all lines are of one side".into()),
            "defence" => Ok((other.clone(), style.clone())),
            "declarer" => Ok((style.clone(), other.clone())),
            _ => Err(format!("the side is defence or declarer, not {side}")),
        })
        .collect()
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

/// One deal of a line: the group, the number, won. None: not counted.
pub type Counted = Option<(usize, f64, bool)>;

/// The rows of a table that is played in blocks: one file, a line of JSON
/// per block, so a stopped run goes on after its last whole block.
pub struct Rows {
    path: PathBuf,
    /// By line of the table, then by deal.
    lines: Vec<Vec<Counted>>,
}

impl Rows {
    /// The rows of an earlier start of the command `head` names, or none. A
    /// last block cut off in the writing is dropped. An error if the file
    /// cannot be read, belongs to another command or misses a block.
    pub fn open(path: &Path, head: &str, lines: usize) -> Result<Rows, Error> {
        let bad = |text: &str| {
            Error::new(
                ErrorKind::InvalidData,
                format!("{}: {text}", path.display()),
            )
        };
        let text = match std::fs::read_to_string(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            read => read?,
        };
        let mut rows = Rows {
            path: path.to_path_buf(),
            lines: vec![Vec::new(); lines],
        };
        let mut keep = format!("{head}\n");
        if let Some((first, rest)) = text.split_once('\n') {
            if first != head {
                return Err(bad("the rows of another command"));
            }
            for line in rest.split_inclusive('\n').filter(|l| l.ends_with('\n')) {
                let (from, block): (u64, Vec<Vec<Counted>>) = serde_json::from_str(line)?;
                if from != rows.deals() || !rows.fits(&block) {
                    return Err(bad("a block twice or out of place"));
                }
                keep.push_str(line);
                rows.extend(block);
            }
        }
        if keep != text {
            std::fs::write(path, keep)?;
        }
        Ok(rows)
    }

    /// The deals that are played in every line.
    pub fn deals(&self) -> u64 {
        self.lines[0].len() as u64
    }

    /// Writes the next block and keeps it.
    pub fn add(&mut self, block: Vec<Vec<Counted>>) -> Result<(), Error> {
        assert!(self.fits(&block), "as many deals in every line");
        let text = serde_json::to_string(&(self.deals(), &block))?;
        let mut file = std::fs::OpenOptions::new().append(true).open(&self.path)?;
        file.write_all(format!("{text}\n").as_bytes())?;
        self.extend(block);
        Ok(())
    }

    pub fn into_lines(self) -> Vec<Vec<Counted>> {
        self.lines
    }

    fn fits(&self, block: &[Vec<Counted>]) -> bool {
        block.len() == self.lines.len() && block.iter().all(|l| l.len() == block[0].len())
    }

    fn extend(&mut self, block: Vec<Vec<Counted>>) {
        for (line, new) in self.lines.iter_mut().zip(block) {
            line.extend(new);
        }
    }
}
