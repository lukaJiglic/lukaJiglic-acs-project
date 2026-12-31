//! One deal at the table (spec 019, criteria 2, 3, 6, 9): the user at
//! engine seat 0, the bots of their level at the other three.

use std::fmt;
use std::sync::Arc;

use serde::Serialize;
use tarok_bots::net::ChoiceRule;
use tarok_bots::{Bot, BotKind, BotView, Key, Letter, Model, NetBot, SeatAgent};
use tarok_engine::{Action, Bonus, Deal, Game, Phase, Rules, Seat, Target, record::Record};

use crate::explain::{Explanation, USER_LEVEL, explain_game, warm_game};
use crate::judge::{Judgement, judge_game};
use crate::seeds::deal_seed;
use crate::view::UserView;
use crate::why::{Why, why_game};

/// The default temperature of the level "net" in card play, in hundredths:
/// the strongest step, T = 0 (spec 032, D219).
pub const DEFAULT_TEMPERATURE: u16 = 0;

/// The network of the level "net" and its temperature in card play, in
/// hundredths (spec 032 part 1b). Its bots take the most likely action
/// before the first card and draw at temperature T in card play:
/// `ChoiceRule::Tempered(temperature)`. At T = 0, the strongest step, the
/// network proposes the card and redrawn hands decide, by its own guess or
/// the belief network's (specs 040, 044, 046): `ChoiceRule::AGENT`.
#[derive(Clone)]
pub struct Net {
    pub model: Arc<Model>,
    pub temperature: u16,
}

impl Net {
    /// The choice rule of the level's bots.
    pub fn rule(&self) -> ChoiceRule {
        match self.temperature {
            0 => ChoiceRule::AGENT,
            t => ChoiceRule::Tempered(t),
        }
    }
}

/// The user's seat. On screen: the user at the bottom, then seat 1 left,
/// seat 2 top, seat 3 right: clockwise in order of play (D91).
pub const USER: Seat = Seat::ALL[0];

/// The level of a bot seat (D24; open point J).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    /// "Naključni": `silent-random` (D180, J a).
    Random,
    /// "Pravila": the rule bot v0.
    Rules,
    /// "Agent": the released network (spec 022). Needs a loaded model.
    Net,
}

impl Level {
    pub fn from_name(name: &str) -> Option<Level> {
        match name {
            "random" => Some(Level::Random),
            "rules" => Some(Level::Rules),
            "net" => Some(Level::Net),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Level::Random => "random",
            Level::Rules => "rules",
            Level::Net => "net",
        }
    }

    /// The fixed bot of the level; `None` for the network.
    pub const fn bot_kind(self) -> Option<BotKind> {
        match self {
            Level::Random => Some(BotKind::SilentRandom),
            Level::Rules => Some(BotKind::RuleV0),
            Level::Net => None,
        }
    }
}

/// Why the table refused something. Nothing changes when it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    /// The deal is over.
    Over,
    /// A bot is to act, not the user.
    NotYourTurn,
    /// The user is to act, not a bot.
    NotBotsTurn,
    /// The slot is not a legal action now.
    Illegal { slot: u16 },
    /// A bot chose an action the engine refuses (as in the arena, spec 011
    /// criterion 6).
    BotIllegal { seat: u8, slot: u16 },
    /// A replay: the bot of a seat did not take the recorded action.
    NotTheBotsAction {
        index: usize,
        recorded: u16,
        bot: u16,
    },
    /// A replay: a recorded action is not legal.
    ReplayIllegal { index: usize, slot: u16 },
    /// The user's seat must have no level, the others one each.
    Levels,
    /// The level "net" needs a loaded model (spec 022, criterion 10).
    NoModel,
    /// The network refused the observation (spec 025).
    Network(String),
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::Over => write!(f, "the deal is over"),
            TableError::NotYourTurn => write!(f, "a bot is to act, not the user"),
            TableError::NotBotsTurn => write!(f, "the user is to act, not a bot"),
            TableError::Illegal { slot } => write!(f, "illegal slot {slot}"),
            TableError::BotIllegal { seat, slot } => {
                write!(f, "the bot of seat {seat} chose illegal slot {slot}")
            }
            TableError::NotTheBotsAction {
                index,
                recorded,
                bot,
            } => {
                write!(
                    f,
                    "action {index}: recorded slot {recorded}, the bot takes {bot}"
                )
            }
            TableError::ReplayIllegal { index, slot } => {
                write!(f, "action {index}: slot {slot} is not legal")
            }
            TableError::Levels => write!(f, "the user's seat has no level; each bot seat has one"),
            TableError::NoModel => write!(f, "the level net needs a loaded model"),
            TableError::Network(why) => write!(f, "the network gave no answer: {why}"),
        }
    }
}

impl std::error::Error for TableError {}

/// A bot's action, for the page to show at its seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BotMove {
    pub seat: u8,
    pub slot: u16,
}

/// The result of a finished deal. Every number is the engine's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DealResult {
    /// The entry each seat writes.
    pub entries: [i32; 4],
    /// The ten score parts of each seat: game, difference, trula, kralji,
    /// kralj ultimo, pagat ultimo, valat, mondfang, klop, radelc.
    pub parts: [[i32; 10]; 4],
    pub radelci_before: [u8; 4],
    pub radelci_after: [u8; 4],
    pub declarer_points: u8,
    pub opponents_points: u8,
    pub declarer_won: bool,
    /// The declarer's side won on card points with 35 points plus a card,
    /// 106 thirds (D197, spec 031). The result sheet names it.
    pub won_on_a_card: bool,
    pub contract: Option<u8>,
    pub declarer: Option<u8>,
    /// The partner, from the whole deal: shown after the deal only.
    pub partner: Option<u8>,
    pub announced: [Option<u8>; 5],
    pub kontra: [u8; 6],
    /// The JSON game record of D59 (spec 006).
    pub record: String,
    /// The seats whose entry a radelc doubled. Read from the engine: the
    /// deal is played again without radelci, and a seat whose entry differs
    /// was doubled (the rule itself lives in the engine's score.rs).
    pub doubled: [bool; 4],
}

/// One deal.
pub struct Table {
    session_seed: u64,
    deal: u64,
    /// The seed of the cards: that of the deal in its session, or a single
    /// deal's own (spec 050).
    cards: u64,
    dealer: Seat,
    radelci: [u8; 4],
    levels: [Option<Level>; 4],
    net: Option<Net>,
    rules: Rules,
    game: Game,
    bots: [Option<Box<dyn Bot>>; 4],
    actions: Vec<u16>,
    /// The network's cache of the user's seat, once a hint was asked, with
    /// the model it belongs to (spec 025, reading 7).
    hints: Option<(Arc<Model>, SeatAgent)>,
}

impl Table {
    /// Deal `deal` (1, 2, …) of the session with seed `session_seed`.
    /// `levels[0]` is `None` (the user); the others name the bot of each
    /// seat. A random bot's key is (session seed, deal, seat, letter A).
    pub fn new(
        session_seed: u64,
        deal: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
    ) -> Table {
        Table::try_new(session_seed, deal, dealer, radelci, levels)
            .expect("levels: none for the user, one per bot")
    }

    pub fn try_new(
        session_seed: u64,
        deal: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
    ) -> Result<Table, TableError> {
        Table::try_new_with(session_seed, deal, dealer, radelci, levels, None)
    }

    /// [`Table::try_new`] with the model the level "net" plays with and its
    /// temperature. Its key is (session seed, deal, seat, letter A); the net
    /// bot draws on letter index 2 ("NA"), so its stream is apart from the
    /// random bots'.
    pub fn try_new_with(
        session_seed: u64,
        deal: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
        net: Option<Net>,
    ) -> Result<Table, TableError> {
        Table::try_new_under(
            session_seed,
            deal,
            dealer,
            radelci,
            levels,
            net,
            Rules::DEFAULT,
        )
    }

    /// [`Table::try_new_with`] under `rules` (spec 036, criterion 21).
    pub fn try_new_under(
        session_seed: u64,
        deal: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
        net: Option<Net>,
        rules: Rules,
    ) -> Result<Table, TableError> {
        let cards = deal_seed(session_seed, deal);
        Table::on_cards(
            session_seed,
            deal,
            cards,
            dealer,
            radelci,
            levels,
            net,
            rules,
        )
    }

    /// A single deal (spec 050, reading 1): its own cards, and moves that
    /// were already made. They are taken as they are, whoever made them;
    /// the bots go on from there. The bots' key is (cards, 1, seat, letter
    /// A), so a deal from a link has the same bots on every device.
    #[allow(clippy::too_many_arguments)]
    pub fn single(
        cards: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
        net: Option<Net>,
        rules: Rules,
        moves: &[u16],
    ) -> Result<Table, TableError> {
        let mut table = Table::on_cards(cards, 1, cards, dealer, radelci, levels, net, rules)?;
        for (index, &slot) in moves.iter().enumerate() {
            let refused = TableError::ReplayIllegal { index, slot };
            let action = match Action::from_slot(slot as usize) {
                Some(a) if table.game.legal_actions().contains(a) => a,
                _ => return Err(refused),
            };
            table.game.apply(action).map_err(|_| refused)?;
            table.actions.push(slot);
        }
        Ok(table)
    }

    #[allow(clippy::too_many_arguments)]
    fn on_cards(
        session_seed: u64,
        deal: u64,
        cards: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
        net: Option<Net>,
        rules: Rules,
    ) -> Result<Table, TableError> {
        if levels[USER.index()].is_some()
            || Seat::ALL
                .iter()
                .any(|s| *s != USER && levels[s.index()].is_none())
        {
            return Err(TableError::Levels);
        }
        let game = Game::with_rules(&Deal::from_seed(cards), dealer, radelci, rules);
        if levels.contains(&Some(Level::Net)) && net.is_none() {
            return Err(TableError::NoModel);
        }
        let bots = Seat::ALL.map(|s| {
            levels[s.index()].map(|level| {
                let key = Key {
                    seed: session_seed,
                    deal,
                    seat: s.index() as u8,
                    letter: Letter::A,
                };
                match (level.bot_kind(), &net) {
                    (Some(kind), _) => kind.make(key),
                    (None, Some(n)) => {
                        Box::new(NetBot::with_rule(Arc::clone(&n.model), key, n.rule()))
                            as Box<dyn Bot>
                    }
                    (None, None) => unreachable!("checked above"),
                }
            })
        });
        Ok(Table {
            session_seed,
            deal,
            cards,
            dealer,
            radelci,
            levels,
            net,
            rules,
            game,
            bots,
            actions: Vec::new(),
            hints: None,
        })
    }

    /// Builds the table again from its seed and plays `actions`: the user's
    /// as recorded, the bots' by asking the bots, which must take the
    /// recorded action. So the bots' own state is rebuilt too.
    pub fn replay(
        session_seed: u64,
        deal: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
        actions: &[u16],
    ) -> Result<Table, TableError> {
        Table::replay_with(session_seed, deal, dealer, radelci, levels, None, actions)
    }

    /// [`Table::replay`] with the model of the level "net" and its
    /// temperature.
    pub fn replay_with(
        session_seed: u64,
        deal: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
        net: Option<Net>,
        actions: &[u16],
    ) -> Result<Table, TableError> {
        Table::replay_under(
            session_seed,
            deal,
            dealer,
            radelci,
            levels,
            net,
            Rules::DEFAULT,
            actions,
        )
    }

    /// [`Table::replay_with`] under `rules`.
    #[allow(clippy::too_many_arguments)]
    pub fn replay_under(
        session_seed: u64,
        deal: u64,
        dealer: Seat,
        radelci: [u8; 4],
        levels: [Option<Level>; 4],
        net: Option<Net>,
        rules: Rules,
        actions: &[u16],
    ) -> Result<Table, TableError> {
        let mut table =
            Table::try_new_under(session_seed, deal, dealer, radelci, levels, net, rules)?;
        table.replay_on(actions)?;
        Ok(table)
    }

    /// Goes on with recorded actions: the user's as recorded, the bots' by
    /// asking the bots, which must take the recorded action.
    pub(crate) fn replay_on(&mut self, actions: &[u16]) -> Result<(), TableError> {
        let before = self.actions.len();
        for (k, &slot) in actions.iter().enumerate() {
            let index = before + k;
            match self.to_act() {
                None => return Err(TableError::ReplayIllegal { index, slot }),
                Some(USER) => self
                    .apply_user(slot)
                    .map_err(|_| TableError::ReplayIllegal { index, slot })?,
                Some(_) => {
                    let mv = self.bot_step()?;
                    if mv.slot != slot {
                        return Err(TableError::NotTheBotsAction {
                            index,
                            recorded: slot,
                            bot: mv.slot,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// The rules of the deal.
    pub fn rules(&self) -> Rules {
        self.rules
    }

    pub fn session_seed(&self) -> u64 {
        self.session_seed
    }

    pub fn deal(&self) -> u64 {
        self.deal
    }

    pub fn dealer(&self) -> Seat {
        self.dealer
    }

    /// The radelci at the start of this deal.
    pub fn radelci(&self) -> [u8; 4] {
        self.radelci
    }

    pub fn levels(&self) -> [Option<Level>; 4] {
        self.levels
    }

    /// The model of the level "net", if the table has one.
    pub fn model(&self) -> Option<&Arc<Model>> {
        self.net.as_ref().map(|n| &n.model)
    }

    /// The temperature of the level "net" in hundredths, if the table has
    /// the level (spec 032).
    pub fn temperature(&self) -> Option<u16> {
        self.net.as_ref().map(|n| n.temperature)
    }

    /// The engine's game. For the native tests; the page never gets it.
    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn to_act(&self) -> Option<Seat> {
        self.game.to_act()
    }

    pub fn is_over(&self) -> bool {
        self.game.phase() == Phase::Over
    }

    /// The user's legal slots, rising. Empty when the user is not to act.
    pub fn legal(&self) -> Vec<u16> {
        if self.to_act() != Some(USER) {
            return Vec::new();
        }
        self.game
            .legal_actions()
            .iter()
            .map(|a| a.slot() as u16)
            .collect()
    }

    pub fn view(&self) -> UserView {
        UserView::of(&self.game, USER)
    }

    /// What `model` says about the user's decision, and what the user knows
    /// there (spec 025, criteria 4 and 6). Refused when the user is not to
    /// act. The game does not change.
    pub fn explain(&mut self, model: &Arc<Model>) -> Result<Explanation, TableError> {
        self.with_seat(model, |agent, game, k| {
            explain_game(model, agent, game, k, Some(USER_LEVEL))
        })
    }

    /// `model` reads the deal up to the user's decision, so the next answer
    /// is quick. Refused as `explain` is.
    pub fn warm(&mut self, model: &Arc<Model>) -> Result<(), TableError> {
        self.with_seat(model, |agent, game, _| warm_game(model, agent, game))
    }

    /// What `model` says about `slots`, before the user makes them: one
    /// action, or a whole discard set (spec 026, criterion 4). Refused as
    /// `explain` is, and for an illegal action or set. The game does not
    /// change.
    pub fn judge(&mut self, model: &Arc<Model>, slots: &[u16]) -> Result<Judgement, TableError> {
        self.with_seat(model, |agent, game, k| {
            judge_game(model, agent, game, k, Some(USER_LEVEL), slots)
        })
    }

    /// What the user's choice depends on, and the counterfactual for
    /// `wanted` (spec 027). Refused as `explain` is, and for an illegal
    /// action.
    pub fn why(
        &mut self,
        model: &Arc<Model>,
        choice: u16,
        wanted: Option<u16>,
    ) -> Result<Why, TableError> {
        self.with_seat(model, |agent, game, k| {
            why_game(model, agent, game, k, choice, wanted)
        })
    }

    /// Asks the user's seat of `model`, whose cache the table keeps.
    fn with_seat<T>(
        &mut self,
        model: &Arc<Model>,
        ask: impl FnOnce(&mut SeatAgent, &Game, usize) -> Result<T, TableError>,
    ) -> Result<T, TableError> {
        match self.to_act() {
            None => return Err(TableError::Over),
            Some(USER) => {}
            Some(_) => return Err(TableError::NotYourTurn),
        }
        // Taken out, so an error drops the cache. Another model starts anew.
        let mut agent = match self.hints.take() {
            Some((of, agent)) if Arc::ptr_eq(&of, model) => agent,
            _ => model.new_seat(),
        };
        let answer = ask(&mut agent, &self.game, self.actions.len())?;
        self.hints = Some((Arc::clone(model), agent));
        Ok(answer)
    }

    /// Every action of the deal so far, as slots.
    pub fn actions(&self) -> Vec<u16> {
        self.actions.clone()
    }

    /// The user's action. An illegal slot is refused and changes nothing.
    pub fn apply_user(&mut self, slot: u16) -> Result<(), TableError> {
        match self.to_act() {
            None => return Err(TableError::Over),
            Some(USER) => {}
            Some(_) => return Err(TableError::NotYourTurn),
        }
        let action = Action::from_slot(slot as usize).ok_or(TableError::Illegal { slot })?;
        if !self.game.legal_actions().contains(action) {
            return Err(TableError::Illegal { slot });
        }
        self.game
            .apply(action)
            .map_err(|_| TableError::Illegal { slot })?;
        self.actions.push(slot);
        Ok(())
    }

    /// The next bot acts. Its view is built as the arena builds it.
    pub fn bot_step(&mut self) -> Result<BotMove, TableError> {
        let seat = match self.to_act() {
            None => return Err(TableError::Over),
            Some(USER) => return Err(TableError::NotBotsTurn),
            Some(s) => s,
        };
        let legal = self.game.legal_actions();
        let view = BotView::new(self.game.public(), self.game.private(seat), legal);
        let bot = self.bots[seat.index()].as_mut().ok_or(TableError::Levels)?;
        let choice = bot.act(&view);
        let slot = choice.action.slot() as u16;
        if !legal.contains(choice.action) || self.game.apply(choice.action).is_err() {
            return Err(TableError::BotIllegal {
                seat: seat.index() as u8,
                slot,
            });
        }
        self.actions.push(slot);
        Ok(BotMove {
            seat: seat.index() as u8,
            slot,
        })
    }

    /// Puts another bot at a seat. For the tests of the bots' refusals
    /// (criterion 6); the app never calls it.
    #[doc(hidden)]
    pub fn replace_bot(&mut self, seat: Seat, bot: Box<dyn Bot>) {
        if seat != USER {
            self.bots[seat.index()] = Some(bot);
        }
    }

    /// The result, once the deal is over.
    pub fn result(&self) -> Option<DealResult> {
        result_of(&self.game, self.cards)
    }
}

/// The result of a finished deal of the cards of `seed` (spec 023: also
/// for a deal rebuilt from its record). Every number is the engine's.
pub fn result_of(game: &Game, seed: u64) -> Option<DealResult> {
    if game.phase() != Phase::Over {
        return None;
    }
    let record = Record::of_game(seed, game).expect("a finished deal has a record");
    result_on(game, &Deal::from_seed(seed), record.to_json())
}

/// [`result_of`] for a game on the cards of `deal`, with its record (spec
/// 029: an entered deal has no seed).
pub fn result_on(game: &Game, deal: &Deal, record: String) -> Option<DealResult> {
    let score = game.score()?;
    let public = game.public();
    let parts = Seat::ALL.map(|s| {
        let p = score.parts(s);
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
    });
    // The same deal without radelci, under the same rules: a seat whose
    // entry differs was doubled.
    let mut plain = Game::with_rules(deal, public.dealer(), [0; 4], public.rules());
    for action in game.full().actions() {
        plain
            .apply(action)
            .expect("radelci do not change what is legal");
    }
    let plain = plain.score().expect("the same deal ends the same way");
    let doubled = Seat::ALL.map(|s| score.entry(s) != plain.entry(s));
    Some(DealResult {
        doubled,
        entries: score.entries(),
        parts,
        radelci_before: public.radelci(),
        radelci_after: score.radelci_after(),
        declarer_points: score.declarer_points(),
        opponents_points: score.opponents_points(),
        declarer_won: score.declarer_won(),
        won_on_a_card: score.won_on_a_card(),
        contract: public.contract().map(|c| c.index() as u8),
        declarer: public.declarer().map(|s| s.index() as u8),
        partner: game.full().partner().map(|s| s.index() as u8),
        announced: Bonus::ALL.map(|b| public.announced(b).map(|s| s.index() as u8)),
        kontra: Target::ALL.map(|t| public.kontra_level(t)),
        record,
    })
}
