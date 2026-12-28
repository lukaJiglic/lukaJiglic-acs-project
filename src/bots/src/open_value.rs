//! The labels the network of [`crate::finisher`] learns from (spec 045):
//! open positions after a card, how `rule-v0` ends them and how the playing
//! network ends them. Klop and berač have none.

use tarok_engine::announce::Bonus;
use tarok_engine::encode::SuitOrder;
use tarok_engine::{Action, ActionSet, Contract, Game, Phase, Rules, Seat};

use crate::arena::deal_of;
use crate::finisher::{features, from_declarer, result, rule_result};
use crate::net::{Asked, Model, Observation, SeatAgent, draw, likeliest_many, uniform};
use crate::one_decision::{OneDecision, observation, reading_order};
use crate::random::mix;
use crate::redraw::Redrawer;
use crate::view::BotView;

type Seats = [SeatAgent; 4];

/// The likeliest action of the seat to act. A forced one is not asked for:
/// the seat reads what it missed at its next question.
fn likeliest(model: &Model, seats: &mut Seats, game: &Game) -> Action {
    let legal = game.legal_actions();
    if legal.len() == 1 {
        return legal.iter().next().expect("one action");
    }
    let s = game.to_act().expect("a seat to act");
    let view = BotView::new(game.public(), game.private(s), legal);
    OneDecision::cached(model, &mut seats[s.index()], &view)
        .expect("the network answers")
        .most_likely()
}

/// One card of one decision. `net` is what the network reaches: filled in
/// once the deal is finished from `game`.
#[derive(Clone, Debug)]
pub struct Ending {
    pub game: Game,
    pub features: Vec<u16>,
    pub rule: [f32; 4],
    pub net: [f32; 4],
}

impl Ending {
    /// Plays the forced cards. The seat with a choice, or `None` at the end
    /// of the deal, with `net` filled in.
    pub fn next_choice(&mut self) -> Option<Seat> {
        while let Some(seat) = self.game.to_act() {
            let legal = self.game.legal_actions();
            if legal.len() > 1 {
                return Some(seat);
            }
            let action = legal.iter().next().expect("one action");
            self.game.apply(action).expect("legal");
        }
        self.net = result(&self.game);
        None
    }
}

/// The legal cards of one decision, on the true hands or on drawn ones.
#[derive(Clone, Debug)]
pub struct Endings {
    pub deal: u32,
    /// The seat that chooses, from the declarer on.
    pub seat: u8,
    pub trick: u8,
    /// The number of the action in the deal.
    pub turn: u8,
    pub drawn: bool,
    /// Of a deal with wild bids and announcements.
    pub varied: bool,
    /// The deal before the card.
    pub before: Game,
    pub cards: Vec<Ending>,
}

/// The share of the card decisions that is labelled, and of these the share
/// on drawn hands; the share of the played cards that is the network's draw.
const LABELLED: f64 = 0.25;
const DRAWN: f64 = 0.5;
const OWN_SHARE: f64 = 0.25;

/// The network alone plays only ena and solo tri, but people declare the
/// other contracts too. So one deal in [`VARIED`] gets a contract from
/// [`CONTRACTS`], as often as it stands there, for one seat. Of its king
/// calls, packets and announcements a share [`WILD`] is any legal one, the
/// rest is drawn from the network's policy. Valat is left out, and a kontra
/// on a kontra: they are rare, and their points are so many that the
/// training would look at nothing else. There `rule-v0` goes on ending the
/// drawn deals.
const VARIED: u64 = 4;
const WILD: f64 = 0.2;
const CONTRACTS: [Contract; 15] = {
    use Contract::*;
    [
        Tri, Tri, Tri, Dve, Dve, Dve, Ena, Ena, SoloTri, SoloTri, SoloDve, SoloDve, SoloEna,
        SoloEna, SoloBrez,
    ]
};

/// The bid of the seat to act where `declarer` is to play `contract`: the
/// others pass. Tri goes to the one seat that may bid it.
fn bid_for(game: &Game, contract: Contract, declarer: Seat) -> Option<Action> {
    let legal = game.legal_actions();
    let bid = Action::Bid(contract);
    match game.phase() {
        Phase::ContractChoice => legal.contains(bid).then_some(bid),
        // Only one seat may bid tri.
        Phase::Bidding
            if legal.contains(bid)
                && (contract == Contract::Tri || game.to_act() == Some(declarer)) =>
        {
            Some(bid)
        }
        Phase::Bidding => legal.contains(Action::Pass).then_some(Action::Pass),
        _ => None,
    }
}

/// What a seat with a choice asks the network.
struct Question {
    seat: Seat,
    order: SuitOrder,
    legal: ActionSet,
    seen: Observation,
}

fn question(model: &Model, game: &Game, seat: Seat) -> Question {
    let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
    let order = reading_order(model, &view).expect("a card is not a king call");
    Question {
        seat,
        order,
        legal: (view.legal().iter()).map(|a| order.action(a)).collect(),
        seen: observation(model, &view, order),
    }
}

fn answers<'a>(
    model: &Model,
    asked: impl Iterator<Item = (&'a mut Seats, &'a Question)>,
) -> Vec<Action> {
    let mut asked: Vec<Asked<'_>> = asked
        .map(|(seats, q)| Asked {
            seat: &mut seats[q.seat.index()],
            seen: &q.seen,
            order: q.order,
            legal: q.legal,
        })
        .collect();
    likeliest_many(model, &mut asked).expect("the network answers")
}

/// Finishes the cards of some rows with the network, all deals side by side.
/// The same numbers for any split of the rows.
pub fn finish(model: &Model, rows: &mut [Endings]) {
    // The four seats read each deal up to the decision once; every card goes
    // on from there.
    let mut read: Vec<Seats> = (rows.iter())
        .map(|_| Seat::ALL.map(|_| model.new_seat()))
        .collect();
    for seat in Seat::ALL {
        let asked: Vec<Question> = (rows.iter())
            .map(|r| question(model, &r.before, seat))
            .collect();
        answers(model, read.iter_mut().zip(&asked));
    }
    let mut open: Vec<(&mut Ending, Seats)> = (rows.iter_mut().zip(&read))
        .flat_map(|(r, seats)| r.cards.iter_mut().map(move |c| (c, seats.clone())))
        .collect();
    drop(read);
    loop {
        let mut asked = Vec::with_capacity(open.len());
        open.retain_mut(|(card, _)| match card.next_choice() {
            Some(seat) => {
                asked.push(question(model, &card.game, seat));
                true
            }
            None => false,
        });
        if open.is_empty() {
            return;
        }
        let actions = answers(model, open.iter_mut().map(|(_, s)| s).zip(&asked));
        for ((card, _), action) in open.iter_mut().zip(actions) {
            card.game.apply(action).expect("a legal card");
        }
    }
}

/// The rows of deal `index` of `base_seed`, before [`finish`]. The same for
/// any number of threads. No row if nobody declares or the contract is a
/// negative one.
pub fn rows_of(model: &Model, base_seed: u64, index: u64) -> Vec<Endings> {
    let (_, deal, dealer) = deal_of(base_seed, index);
    let stream = mix(mix(base_seed ^ 0x0FE4_0000_0000_0045) ^ index);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
    let mut seats: Seats = Seat::ALL.map(|_| model.new_seat());
    let mut rows = Vec::new();
    let mut n = 0;
    // Of a varied deal: the contract and its declarer, half the time the seat
    // with the most taroks.
    let given = index.is_multiple_of(VARIED).then(|| {
        let u = |k: u64| uniform(mix(stream), k);
        let contract = CONTRACTS[(u(0) * CONTRACTS.len() as f64) as usize];
        let taroks = |s: &Seat| {
            (game.private(*s).hand().iter())
                .filter(|c| c.is_tarok())
                .count()
        };
        let strong = Seat::ALL.into_iter().max_by_key(taroks).expect("a seat");
        let any = Seat::ALL[(u(1) * 4.0) as usize];
        (contract, if u(2) < 0.5 { strong } else { any })
    });
    let varied = given.is_some();
    while let Some(seat) = game.to_act() {
        n += 1;
        let u = |k: u64| uniform(mix(stream ^ n), k);
        let play = game.phase() == Phase::Play;
        if play && game.public().contract().is_none_or(|c| c.is_negative()) {
            return Vec::new();
        }
        let legal = game.legal_actions();
        if play && legal.len() > 1 && u(0) < LABELLED {
            let other = (u(1) < DRAWN)
                .then(|| {
                    Redrawer::from_view(game.public(), game.private(seat)).draw(mix(stream ^ n))
                })
                .and_then(Result::ok);
            let base = other.as_ref().map_or(&game, |r| &r.game);
            let cards = (legal.iter())
                .map(|a| {
                    let mut g = base.clone();
                    g.apply(a).expect("legal");
                    let mut f = Vec::new();
                    features(&g, &mut f);
                    Ending {
                        features: f,
                        rule: rule_result(&g),
                        net: [0.0; 4],
                        game: g,
                    }
                })
                .collect();
            rows.push(Endings {
                deal: index as u32,
                seat: from_declarer(&game, seat).expect("a declarer") as u8,
                trick: game.public().tricks().len() as u8,
                turn: n as u8,
                drawn: other.is_some(),
                varied,
                before: base.clone(),
                cards,
            });
        }
        let own = if play { u(2) < OWN_SHARE } else { varied };
        let wild = !play && varied && game.phase() != Phase::Discard && u(4) < WILD;
        let bid = given.and_then(|(contract, declarer)| bid_for(&game, contract, declarer));
        let action = if let Some(bid) = bid {
            bid
        } else if wild {
            let modest: Vec<Action> = (legal.iter())
                .filter(|&a| match a {
                    Action::Announce(bonus) => bonus != Bonus::Valat,
                    Action::Kontra(target) => game.public().kontra_level(target) == 0,
                    _ => true,
                })
                .collect();
            modest[(u(5) * modest.len() as f64) as usize]
        } else if own && legal.len() > 1 {
            let view = BotView::new(game.public(), game.private(seat), legal);
            OneDecision::cached(model, &mut seats[seat.index()], &view)
                .expect("the network answers")
                .pick(|logits, legal| draw(logits, legal, u(3)))
        } else {
            likeliest(model, &mut seats, &game)
        };
        game.apply(action).expect("legal");
    }
    rows
}

/// The start of a label file: who answered for the network, the processor or
/// the graphics card in half precision, and what it was made from. A file
/// with another start belongs to another set.
pub const MAGIC: [&[u8; 8]; 2] = [b"TAROKOV2", b"TAROKOG2"];
pub const HEADER: usize = 40;

pub fn header(card: bool, model: u64, base_seed: u64, first: u64, count: u64) -> [u8; HEADER] {
    let mut out = [0; HEADER];
    out[..8].copy_from_slice(MAGIC[usize::from(card)]);
    for (i, x) in [model, base_seed, first, count].into_iter().enumerate() {
        out[8 + 8 * i..16 + 8 * i].copy_from_slice(&x.to_le_bytes());
    }
    out
}

/// Appends the rows, little-endian: per decision deal u32, seat u8, trick
/// u8, flags u8 (1 drawn hands, 2 a varied deal), cards u8; per card the count of the numbers u8, the numbers
/// u16, the four results of `rule-v0` and the four of the network, f32.
pub fn write(rows: &[Endings], out: &mut Vec<u8>) {
    for r in rows {
        out.extend_from_slice(&r.deal.to_le_bytes());
        let flags = u8::from(r.drawn) + 2 * u8::from(r.varied);
        out.extend_from_slice(&[r.seat, r.trick, flags, r.cards.len() as u8]);
        for c in &r.cards {
            out.push(c.features.len() as u8);
            c.features
                .iter()
                .for_each(|f| out.extend_from_slice(&f.to_le_bytes()));
            (c.rule.iter().chain(&c.net)).for_each(|x| out.extend_from_slice(&x.to_le_bytes()));
        }
    }
}
