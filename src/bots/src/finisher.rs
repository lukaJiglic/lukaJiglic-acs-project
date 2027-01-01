//! How a drawn deal ends (spec 045). The search draws the hidden cards and
//! needs the end of each drawn deal. `rule-v0` plays it to the end. A model
//! with a [`Finisher`] asks a small network instead: it says how the playing
//! network would end the deal, which is far too slow to play in the search.
//!
//! The network reads the open position after a card, seats counted from the
//! declarer, and what `rule-v0` reaches. The hands are drawn ones, never the
//! true hands of the table. Klop and berač stay with `rule-v0`, and so do
//! the deals under other rules than the Default ones.

use tarok_engine::announce::{Bonus, Target};
use tarok_engine::encode::rewards;
use tarok_engine::net::{NetError, ops, weights};
use tarok_engine::{Card, Game, Phase, Rules, Seat};

use crate::one_decision::OneDecision;
use crate::rule_v0::RuleBot;
use crate::search::playout;
use crate::view::{Bot, BotView};

/// The format name in the file's metadata.
pub const FORMAT: &str = "tarok-open-value";

/// Card blocks: the four hands, the cards of this trick by seat, the piles
/// of the declarer's side and of the other side.
const HANDS: usize = 0;
const TABLE: usize = HANDS + 4 * 54;
const PILES: usize = TABLE + 4 * 54;
/// The first number after the card blocks.
pub const CARD_BLOCKS: usize = 10;
const LEADER: usize = PILES + 2 * 54;
const TRICK: usize = LEADER + 4;
const CONTRACT: usize = TRICK + 13;
const PARTNER: usize = CONTRACT + 12;
/// The called king's suit; the four numbers move with the suits.
pub const CALLED: usize = PARTNER + 4;
const ANNOUNCED: usize = CALLED + 4;
const LEVEL: usize = ANNOUNCED + 5 * 2;
/// The declarer's side's points so far, in fives.
const POINTS: usize = LEVEL + 6 * 4;
const TRICKS_WON: usize = POINTS + 15;
const MOND_LOST: usize = TRICKS_WON + 13;
/// How many numbers a position has, all 0 or 1.
pub const FEATURES: usize = MOND_LOST + 4;

/// The seats from the declarer on.
pub fn from_declarer(game: &Game, seat: Seat) -> Option<usize> {
    let declarer = game.public().declarer()?;
    Some((seat.index() + 4 - declarer.index()) % 4)
}

/// The numbers that are 1 in `game`, a position of the card play with a
/// declarer.
pub fn features(game: &Game, out: &mut Vec<u16>) {
    out.clear();
    let (public, full) = (game.public(), game.full());
    let declarer = public.declarer().expect("a declarer");
    let rel = |s: Seat| (s.index() + 4 - declarer.index()) % 4;
    let mut set = |at: usize| out.push(at as u16);
    for s in Seat::ALL {
        for c in full.hand(s) {
            set(HANDS + 54 * rel(s) + usize::from(c.index()));
        }
    }
    let leader = public.leader();
    if let Some(leader) = leader {
        for (i, c) in public.current_trick().iter().enumerate() {
            set(TABLE + 54 * rel(leader.plus(i)) + usize::from(c.index()));
        }
        set(LEADER + rel(leader));
    }
    let piles = [full.declarer_pile(), full.opponents_pile()];
    for (i, pile) in piles.into_iter().enumerate() {
        for c in pile {
            set(PILES + 54 * i + usize::from(c.index()));
        }
    }
    set(TRICK + public.tricks().len());
    set(CONTRACT + public.contract().expect("a contract") as usize);
    set(PARTNER + full.partner().map_or(0, rel));
    if let Some(suit) = public.called_suit() {
        set(CALLED + usize::from(suit.index()));
    }
    for bonus in Bonus::ALL {
        if let Some(s) = public.announced(bonus) {
            set(ANNOUNCED + 2 * bonus.index() + usize::from(!full.on_declarer_side(s)));
        }
    }
    for (i, target) in Target::ALL.into_iter().enumerate() {
        let level = usize::from(public.kontra_level(target));
        if level > 0 {
            set(LEVEL + 4 * i + level - 1);
        }
    }
    let thirds = usize::from(tarok_engine::points::thirds(piles[0]));
    set(POINTS + (thirds / 15).min(14));
    let won = (public.tricks().iter())
        .filter(|t| full.on_declarer_side(t.winner))
        .count();
    set(TRICKS_WON + won);
    for t in public.tricks() {
        if let Some(i) = t.cards.iter().position(|&c| c == Card::MOND)
            && t.cards.contains(&Card::SKIS)
        {
            set(MOND_LOST + rel(t.leader.plus(i)));
        }
    }
}

/// The relative points of the four seats, from the declarer on.
pub(crate) fn result(game: &Game) -> [f32; 4] {
    let score = game.score().expect("over");
    let paper = rewards(&score).paper_reward;
    let mut out = [0.0; 4];
    for s in Seat::ALL {
        out[from_declarer(game, s).expect("a declarer")] = 50.0 * paper[s.index()];
    }
    out
}

/// What `rule-v0` reaches from `game` on, from the declarer on.
pub fn rule_result(game: &Game) -> [f32; 4] {
    result(&rule_end(game))
}

fn rule_end(game: &Game) -> Game {
    let mut g = game.clone();
    let mut bot = RuleBot::new();
    while let Some(s) = g.to_act() {
        let view = BotView::new(g.public(), g.private(s), g.legal_actions());
        let action = bot.act(&view).action;
        g.apply(action).expect("rule-v0 plays legally");
    }
    g
}

/// The part of [`result`] that a lost mond makes. A radelc does not double
/// it.
fn mond_part(game: &Game) -> [f32; 4] {
    let score = game.score().expect("over");
    let lost = Seat::ALL.map(|s| score.parts(s).mondfang as f32);
    let total: f32 = lost.iter().sum();
    let mut out = [0.0; 4];
    for s in Seat::ALL {
        let own = lost[s.index()];
        out[from_declarer(game, s).expect("a declarer")] = own - (total - own) / 3.0;
    }
    out
}

/// One layer, the weights by rows.
#[derive(Clone, Debug)]
struct Layer {
    w: Vec<f32>,
    b: Vec<f32>,
}

#[derive(Clone, Debug)]
pub struct Finisher {
    /// The first layer by input: a row of its width per number.
    first: Vec<f32>,
    bias: Vec<f32>,
    /// The first layer for the four results of `rule-v0`, by rows.
    rule: Vec<f32>,
    layers: Vec<Layer>,
    share: f32,
    /// The numbers it saw often enough in training: 1, else 0.
    seen: Vec<f32>,
}

/// The network works on points over 50.
const SCALE: f32 = 50.0;

/// The value of a drawn deal after a card of `seat`: `rule-v0` plays it to
/// the end, or the light player ([`crate::light`]) if the model has one, unless
/// there is a network that ends such deals. Only the search
/// may ask, about hands it has drawn itself.
pub(crate) fn drawn_value(decision: &OneDecision, game: &Game, seat: Seat) -> f64 {
    decision
        .finisher()
        .and_then(|f| f.value(game, seat))
        .unwrap_or_else(|| playout(decision.light(), game, seat))
}

impl Finisher {
    /// Reads a file written by `src/train/tarok_train/open_value.py`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Finisher, NetError> {
        let file = weights::parse(bytes).map_err(|e| NetError::Format(e.0))?;
        if file.metadata.get("format").map(String::as_str) != Some(FORMAT) {
            return Err(NetError::Format(format!("not a {FORMAT} file")));
        }
        let get = |name: &str, shape: &[usize]| {
            let t = (file.tensors.get(name)).ok_or_else(|| NetError::Missing(name.into()))?;
            if t.shape() != shape {
                return Err(NetError::Shape {
                    name: name.into(),
                    expected: shape.to_vec(),
                    found: t.shape().to_vec(),
                });
            }
            Ok(t.to_f32())
        };
        let size = |name: &str| (file.tensors.get(name)).and_then(|t| t.shape().first().copied());
        let mut width = size("bias").ok_or_else(|| NetError::Missing("bias".into()))?;
        let first = get("first.weight", &[FEATURES, width])?;
        let bias = get("bias", &[width])?;
        let rule = get("rule.weight", &[width, 4])?;
        let mut layers = Vec::new();
        while let Some(rows) = size(&format!("layers.{}.bias", layers.len())) {
            let name = format!("layers.{}", layers.len());
            layers.push(Layer {
                w: get(&format!("{name}.weight"), &[rows, width])?,
                b: get(&format!("{name}.bias"), &[rows])?,
            });
            width = rows;
        }
        if width != 4 || layers.iter().any(|l| l.w.is_empty()) || layers.is_empty() {
            return Err(NetError::Format(format!("{width} outputs, not 4")));
        }
        Ok(Finisher {
            first,
            bias,
            rule,
            layers,
            share: get("share", &[1])?[0],
            seen: get("seen", &[FEATURES])?,
        })
    }

    /// The results of the four seats in points, from these numbers and
    /// these results of `rule-v0`.
    pub fn answer(&self, numbers: &[u16], rule: [f32; 4]) -> [f32; 4] {
        let rule = rule.map(|x| x / SCALE);
        let mut h = self.bias.clone();
        let n = h.len();
        for &i in numbers {
            let i = usize::from(i);
            for (o, w) in h.iter_mut().zip(&self.first[i * n..(i + 1) * n]) {
                *o += w;
            }
        }
        for (o, w) in h.iter_mut().zip(self.rule.chunks_exact(4)) {
            *o += w.iter().zip(&rule).map(|(w, x)| w * x).sum::<f32>();
        }
        for layer in &self.layers {
            h.iter_mut().for_each(|v| *v = ops::relu(*v));
            let mut out = vec![0f32; layer.b.len()];
            ops::linear(&layer.w, &layer.b, &h, &mut out);
            h = out;
        }
        std::array::from_fn(|i| SCALE * (h[i] + self.share * rule[i]))
    }

    /// The relative points of `seat` at the end of a drawn deal. `None`
    /// where the network has not learned the position: klop and berač, other
    /// rules, and a contract, an announcement or any other number that its
    /// training hardly had.
    pub fn value(&self, game: &Game, seat: Seat) -> Option<f64> {
        let public = game.public();
        let learned = game.phase() == Phase::Play
            && public.contract().is_some_and(|c| !c.is_negative())
            && public.rules() == Rules::DEFAULT;
        if !learned {
            return None;
        }
        let declarer = public.declarer()?;
        let mut numbers = Vec::with_capacity(80);
        features(game, &mut numbers);
        if numbers.iter().any(|&i| self.seen[usize::from(i)] == 0.0) {
            return None;
        }
        let end = rule_end(game);
        let (rule, at) = (result(&end), from_declarer(game, seat)?);
        if public.radelci()[declarer.index()] == 0 {
            return Some(f64::from(self.answer(&numbers, rule)[at]));
        }
        // A radelc of the declarer doubles all but a lost mond. The network
        // knows no radelc: it is asked for the deal without one.
        let mond = mond_part(&end);
        let plain = std::array::from_fn(|i| (rule[i] - mond[i]) / 2.0 + mond[i]);
        let answer = self.answer(&numbers, plain)[at];
        Some(f64::from(2.0 * (answer - mond[at]) + mond[at]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::rule_playout;
    use tarok_engine::Deal;

    /// A network that answers what `rule-v0` reaches.
    fn echo() -> Finisher {
        Finisher {
            first: vec![0.0; FEATURES],
            bias: vec![0.0],
            rule: vec![0.0; 4],
            layers: vec![Layer {
                w: vec![0.0; 4],
                b: vec![0.0; 4],
            }],
            share: 1.0,
            seen: vec![1.0; FEATURES],
        }
    }

    /// The positions of the card play with a declarer who has a radelc, of
    /// deals of `rule-v0`.
    fn with_radelci(mut each: impl FnMut(&Game, Seat)) {
        for d in 0..150 {
            let deal = Deal::from_seed(4_409_300 + d);
            let mut game = Game::with_rules(&deal, Seat::ALL[0], [1; 4], Rules::DEFAULT);
            let mut bot = RuleBot::new();
            while let Some(seat) = game.to_act() {
                let public = game.public();
                let fits = public.contract().is_some_and(|c| !c.is_negative());
                if fits && game.phase() == Phase::Play {
                    each(&game, seat);
                }
                let v = BotView::new(public, game.private(seat), game.legal_actions());
                let action = bot.act(&v).action;
                game.apply(action).unwrap();
            }
        }
    }

    #[test]
    fn a_radelc_doubles_all_but_a_lost_mond() {
        let net = echo();
        let mut monds = 0;
        with_radelci(|game, seat| {
            let value = net.value(game, seat).unwrap();
            assert!((value - rule_playout(game, seat)).abs() < 1e-3);
            monds += usize::from(mond_part(&rule_end(game)) != [0.0; 4]);
        });
        assert!(monds > 0);
    }

    #[test]
    fn a_number_it_hardly_saw_gets_no_answer() {
        let mut net = echo();
        net.seen[CONTRACT + tarok_engine::Contract::Ena as usize] = 0.0;
        let (mut with, mut without) = (0, 0);
        with_radelci(|game, seat| {
            let ena = game.public().contract() == Some(tarok_engine::Contract::Ena);
            assert_eq!(net.value(game, seat).is_none(), ena);
            *(if ena { &mut without } else { &mut with }) += 1;
        });
        assert!(with > 0 && without > 0, "{with} {without}");
    }
}
