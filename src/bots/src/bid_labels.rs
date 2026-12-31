//! The labels of spec 043: what each bid of a decision is worth, from
//! whole deals.
//!
//! One network with home suits plays all four seats, its most likely
//! action before the first card and the search in card play ([`BID_DRAWS`]
//! draws). A decision counts if it is a bid or the contract choice and the
//! network gives at least two options [`MIN_SHARE`] or more
//! ([`open_options`]). One of them is picked at random per deal, and the
//! deal is played to the end once for each option. The result of an option
//! is the seat's entry minus the mean of the other three.
//!
//! Which options are tried comes from the seat's view only. The results
//! come from the true cards: they are what the network learns, and it
//! never reads them.
//!
//! The file form ([`write_part`]) is read by
//! `src/train/tarok_train/bid_learn.py`: little-endian, a header, the
//! deal records of [`crate::labels`] and one row record per deal.

use std::sync::Arc;

use tarok_engine::encode::rewards;
use tarok_engine::{Action, CardSet, Contract, Deal, Game, Phase, Rules, Seat};

use crate::labels::{MAX_DEAL_ACTIONS, NO_SLOT};
use crate::net::{ChoiceRule, Model, NetBot, uniform};
use crate::one_decision::OneDecision;
use crate::random::{Key, Letter, mix};
use crate::view::{Bot, BotView};

/// Draws per card decision while the labels are made.
pub const BID_DRAWS: u16 = 32;
/// How the cards are played while the labels are made: by the search on
/// [`BID_DRAWS`] even draws, or, with a belief network, just as the agent of
/// the app plays them (spec 048).
pub fn card_rule(model: &Model) -> ChoiceRule {
    if model.belief().is_some() {
        ChoiceRule::AGENT
    } else {
        ChoiceRule::SearchWith(BID_DRAWS)
    }
}

/// The least share of an option that is tried (reading 1).
pub const MIN_SHARE: f64 = 0.02;
/// The most options of a row: pass and the bids of the Default preset.
pub const MAX_OPTIONS: usize = 12;
/// The first bytes of a part file, and its version.
pub const MAGIC: &[u8; 4] = b"S043";
pub const VERSION: u32 = 1;
/// The bytes of the header and of a row record.
pub const HEADER_BYTES: usize = 4 + 4 + 4 + 4;
pub const ROW_BYTES: usize = 4 + 8 + MAX_OPTIONS + MAX_OPTIONS + 4 * MAX_OPTIONS + 4 * MAX_OPTIONS;

/// The options of a bid or a contract choice that the network gives
/// [`MIN_SHARE`] or more, with their shares; its most likely one first,
/// then by share. Empty if it is another decision or there are fewer than
/// two.
pub fn open_options(decision: &OneDecision, view: &BotView<'_>) -> Vec<(Action, f64)> {
    if !matches!(
        view.public().phase(),
        Phase::Bidding | Phase::ContractChoice
    ) {
        return Vec::new();
    }
    let first = decision.most_likely();
    let mut open: Vec<(Action, f64)> = decision
        .probabilities()
        .into_iter()
        .filter(|&(_, p)| p >= MIN_SHARE)
        .collect();
    open.sort_by(|a, b| {
        (b.0 == first)
            .cmp(&(a.0 == first))
            .then(b.1.total_cmp(&a.1))
            .then(a.0.slot().cmp(&b.0.slot()))
    });
    if open.len() < 2 {
        open.clear();
    }
    open
}

/// One option and the deal it led to.
#[derive(Clone, Debug, PartialEq)]
pub struct Tried {
    pub action: Action,
    /// The network's share of it.
    pub share: f64,
    /// The seat's entry minus the mean of the other three, in points.
    pub result: f64,
    /// The contract played, and whether the seat declared it.
    pub contract: Contract,
    pub declares: bool,
}

/// One deal with its decision.
#[derive(Clone, Debug, PartialEq)]
pub struct BidDeal {
    pub seed: u64,
    pub dealer: Seat,
    /// The index of the decision in the deal's actions.
    pub decision: usize,
    pub seat: Seat,
    pub phase: Phase,
    /// The decisions of the deal that could have been picked.
    pub open: usize,
    /// The taroks of the seat's hand.
    pub taroks: u32,
    /// The options, the network's most likely first.
    pub tried: Vec<Tried>,
    /// The deal as the network plays it itself: with the first option.
    pub actions: Vec<Action>,
    pub entries: [i32; 4],
}

fn view(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// The stream of a deal's pick, from the base seed and the deal's index.
pub fn pick_stream(base_seed: u64, index: u64) -> u64 {
    mix(mix(base_seed ^ 0x5EA2_C400_0000_0043) ^ index)
}

/// Plays the deal to its end from `game`, the network in all four seats
/// with the search. The actions are added to `actions`.
pub(crate) fn finish(model: &Arc<Model>, mut game: Game, actions: &mut Vec<Action>) -> Game {
    // The key is not used: this rule draws from the view.
    let mut seats: Vec<NetBot> = Seat::ALL
        .iter()
        .map(|&seat| {
            let key = Key {
                seed: 0,
                deal: 0,
                seat: seat.index() as u8,
                letter: Letter::A,
            };
            NetBot::with_rule(Arc::clone(model), key, card_rule(model))
        })
        .collect();
    while let Some(seat) = game.to_act() {
        let action = seats[seat.index()].act(&view(&game)).action;
        game.apply(action).expect("a legal action");
        actions.push(action);
    }
    game
}

/// Plays one deal and tries the options of one of its decisions. `None` if
/// no decision of the deal is open.
pub fn bid_deal(model: &Arc<Model>, seed: u64, dealer: Seat, stream: u64) -> Option<BidDeal> {
    let mut game = Game::with_rules(&Deal::from_seed(seed), dealer, [0; 4], Rules::DEFAULT);
    let mut seats: Vec<_> = Seat::ALL.iter().map(|_| model.new_seat()).collect();
    let mut before = Vec::new();
    // Every open decision: where it stands and what the network gives.
    let mut open = Vec::new();
    while matches!(game.phase(), Phase::Bidding | Phase::ContractChoice) {
        let seat = game.to_act().expect("a seat to act");
        let v = view(&game);
        let decision = OneDecision::cached(model, &mut seats[seat.index()], &v)
            .expect("the network reads the engine's own encoding");
        let options = open_options(&decision, &v);
        if !options.is_empty() {
            open.push((before.len(), game.clone(), options));
        }
        let action = decision.most_likely();
        game.apply(action).expect("a legal action");
        before.push(action);
    }
    if open.is_empty() {
        return None;
    }
    let count = open.len();
    let pick = ((uniform(stream, 0) * count as f64) as usize).min(count - 1);
    let (decision, at, options) = open.swap_remove(pick);
    let seat = at.to_act().expect("a seat to act");
    let (mut tried, mut own) = (Vec::new(), None);
    for (action, share) in options {
        let mut actions = before[..decision].to_vec();
        let mut g = at.clone();
        g.apply(action).expect("a legal action");
        actions.push(action);
        let g = finish(model, g, &mut actions);
        let score = g.score().expect("a finished deal");
        tried.push(Tried {
            action,
            share,
            result: f64::from(rewards(&score).paper_reward[seat.index()]) * 50.0,
            contract: g.public().contract().expect("a contract"),
            declares: g.public().declarer() == Some(seat),
        });
        own.get_or_insert((actions, score.entries()));
    }
    let (actions, entries) = own.expect("two options or more");
    Some(BidDeal {
        seed,
        dealer,
        decision,
        seat,
        phase: at.phase(),
        open: count,
        taroks: (at.private(seat).hand() & CardSet::TAROKS).len(),
        tried,
        actions,
        entries,
    })
}

/// What the bidding of a deal leads to (criterion 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declared {
    pub contract: Contract,
    /// The declarer and the taroks of its twelve cards; `None` in a klop.
    pub declarer: Option<(Seat, u32)>,
    /// How the auction went: the passes before the first bid (3 means
    /// forehand had to name a contract) and the number of bids.
    pub passes_first: u8,
    pub bids: u8,
}

/// The contract that the network declares when it bids for all four seats.
/// No card is played.
pub fn declared(model: &Arc<Model>, seed: u64, dealer: Seat) -> Declared {
    let deal = Deal::from_seed(seed);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
    let taroks = Seat::ALL.map(|s| (game.private(s).hand() & CardSet::TAROKS).len());
    let mut seats: Vec<_> = Seat::ALL.iter().map(|_| model.new_seat()).collect();
    while matches!(game.phase(), Phase::Bidding | Phase::ContractChoice) {
        let seat = game.to_act().expect("a seat to act");
        let action = OneDecision::cached(model, &mut seats[seat.index()], &view(&game))
            .expect("the network reads the engine's own encoding")
            .most_likely();
        game.apply(action).expect("a legal action");
    }
    let calls = game.public().bids();
    Declared {
        contract: game.public().contract().expect("a contract"),
        declarer: game.public().declarer().map(|s| (s, taroks[s.index()])),
        passes_first: calls.iter().take_while(|c| c.bid.is_none()).count() as u8,
        bids: calls.iter().filter(|c| c.bid.is_some()).count() as u8,
    }
}

/// Appends the part file of `deals` (each with its index) to `out`.
/// `looked_at` is the number of deals they came from.
///
/// - header: `MAGIC`, `VERSION` (u32), the deals looked at (u32), the
///   deals written (u32);
/// - per deal the record of [`crate::labels::write_part`], with one row
///   and the natural contract;
/// - per deal, [`ROW_BYTES`]: deal index u32, decision u8, seat u8,
///   options u8, phase u8 (0 a bid, 1 the contract choice), open decisions
///   u8, taroks u8, two zero bytes; per option, padded to [`MAX_OPTIONS`]:
///   the slot u8 ([`NO_SLOT`] past the end), the contract's index u8 plus
///   128 if the seat declares, the result f32, the share f32.
pub fn write_part(looked_at: u32, deals: &[(u32, BidDeal)], out: &mut Vec<u8>) {
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&looked_at.to_le_bytes());
    out.extend_from_slice(&(deals.len() as u32).to_le_bytes());
    for (index, d) in deals {
        assert!(d.actions.len() <= MAX_DEAL_ACTIONS);
        out.extend_from_slice(&index.to_le_bytes());
        out.extend_from_slice(&d.seed.to_le_bytes());
        out.extend_from_slice(&[d.dealer.index() as u8, d.actions.len() as u8, 1, 0]);
        for e in d.entries {
            out.extend_from_slice(&e.to_le_bytes());
        }
        let mut slots = [NO_SLOT; MAX_DEAL_ACTIONS];
        for (s, a) in slots.iter_mut().zip(&d.actions) {
            *s = a.slot() as u8;
        }
        out.extend_from_slice(&slots);
    }
    for (index, d) in deals {
        assert!(d.tried.len() <= MAX_OPTIONS);
        out.extend_from_slice(&index.to_le_bytes());
        out.extend_from_slice(&[
            d.decision as u8,
            d.seat.index() as u8,
            d.tried.len() as u8,
            u8::from(d.phase == Phase::ContractChoice),
            d.open as u8,
            d.taroks as u8,
            0,
            0,
        ]);
        let mut slots = [NO_SLOT; MAX_OPTIONS];
        let mut contracts = [NO_SLOT; MAX_OPTIONS];
        let mut results = [0f32; MAX_OPTIONS];
        let mut shares = [0f32; MAX_OPTIONS];
        for (i, t) in d.tried.iter().enumerate() {
            slots[i] = t.action.slot() as u8;
            contracts[i] = t.contract.index() as u8 + if t.declares { 128 } else { 0 };
            results[i] = t.result as f32;
            shares[i] = t.share as f32;
        }
        out.extend_from_slice(&slots);
        out.extend_from_slice(&contracts);
        for x in results.into_iter().chain(shares) {
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
}
