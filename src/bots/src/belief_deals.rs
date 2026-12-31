//! The deals the belief network learns from (spec 044, criterion 7).
//!
//! Half of the deals are played by the agent, with the search on even draws
//! that the app used before D384, in all four seats.
//! In the other half one to three seats are played by others: older
//! networks, the present one that draws its actions, and `rule-v0`. The
//! third set has only `rule-v0` that plays a random legal card in one trick
//! out of four, a player no training deal has ([`Set::Stranger`]). One card
//! in four of an agent is the network's own draw, as in spec 042, so the
//! deals also cover positions after a worse card.
//!
//! [`Set::Wide`] is the second lot: the agent of the app, `tarok-c6` with the
//! search on likely hands, among many more kinds of players ([`WIDE`]). The
//! first larger network gained less beside a player it had not seen, and was
//! too sure of itself there (spec 044, "More kinds of players").
//!
//! A deal is kept as its actions and the place of every card when the first
//! card is led. An unseen card lies there until it is played, so that is the
//! true answer at every card decision. The file ([`write_part`]) is read by
//! `src/train/tarok_train/belief_data.py`.

use std::sync::Arc;

use tarok_engine::{Action, Card, Game, Phase, Rules, Seat};

use crate::arena::deal_of;
use crate::labels::{MAX_DEAL_ACTIONS, NO_SLOT, OWN_SHARE};
use crate::net::{ChoiceRule, Model, NetBot, draw, uniform};
use crate::one_decision::OneDecision;
use crate::play_choice::{LIKELY, REDRAWS, choose_card, choose_card_likely};
use crate::random::{Key, Letter, mix};
use crate::rule_v0::RuleBot;
use crate::view::{Bot, BotView};

/// The first bytes of a part file, and its version.
pub const MAGIC: &[u8; 4] = b"S044";
pub const VERSION: u32 = 1;
/// The bytes of one deal.
pub const DEAL_BYTES: usize = 4 + 8 + 4 + 4 + 54 + MAX_DEAL_ACTIONS;
/// The place of a card that no seat holds: the rest of the talon, a discard.
pub const OUT: u8 = 4;

/// Who plays a seat. The number is the code in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Who {
    /// The agent with the search on even draws, as in the app before D384.
    Agent = 0,
    /// The agent's network, every action drawn at T = 1.
    Drawn = 1,
    C1 = 2,
    C2 = 3,
    C3 = 4,
    C4 = 5,
    Rule = 6,
    /// `rule-v0` with a random legal card in one trick out of four.
    RandomTricks = 7,
    /// The agent of the app since D384: `tarok-c6` with the search on likely
    /// hands, without a belief network.
    Latest = 8,
    /// The network of `tarok-c6`, every action drawn at T = 1.
    LatestDrawn = 9,
    /// The same with its cards drawn at T = 2, its bids the most likely ones:
    /// a player that is often unsure.
    LatestLoose = 10,
    /// `tarok-c5`, its most likely action, with no search.
    C5 = 11,
    /// The older networks, every action drawn at T = 1.
    C1Drawn = 12,
    C2Drawn = 13,
    C3Drawn = 14,
    C4Drawn = 15,
}

/// The others of the mixed half, each with the same chance.
pub const OTHERS: [Who; 6] = [Who::Drawn, Who::C1, Who::C2, Who::C3, Who::C4, Who::Rule];

/// The others of the wide set, each with the same chance; `rule-v0` stands
/// there three times, because nothing else plays by rules. The player of
/// [`Set::Stranger`] is not in it, so those deals stay a fair test.
pub const WIDE: [Who; 16] = [
    Who::Agent,
    Who::Drawn,
    Who::LatestDrawn,
    Who::LatestLoose,
    Who::C1,
    Who::C2,
    Who::C3,
    Who::C4,
    Who::C5,
    Who::C1Drawn,
    Who::C2Drawn,
    Who::C3Drawn,
    Who::C4Drawn,
    Who::Rule,
    Who::Rule,
    Who::Rule,
];

/// Is the seat played by an agent with a search, the one whose guess counts.
pub fn is_agent(who: u8) -> bool {
    who == Who::Agent as u8 || who == Who::Latest as u8
}

/// Which deals are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    /// Even deals: four agents. Odd deals: one to three of [`OTHERS`].
    Mixed,
    /// One to three seats are [`Who::RandomTricks`].
    Stranger,
    /// Every third deal: four times [`Who::Latest`]. The others: one to
    /// three of [`WIDE`] beside it. In every second deal of both kinds the
    /// agents play their own cards only, with no card drawn from the network.
    Wide,
}

impl Set {
    pub fn parse(text: &str) -> Option<Set> {
        match text {
            "mixed" => Some(Set::Mixed),
            "stranger" => Some(Set::Stranger),
            "wide" => Some(Set::Wide),
            _ => None,
        }
    }
}

/// The networks at the table.
pub struct Players {
    pub agent: Arc<Model>,
    /// `tarok-c1` to `tarok-c4`.
    pub older: [Arc<Model>; 4],
    /// `tarok-c6`, for [`Set::Wide`].
    pub latest: Arc<Model>,
}

/// One deal, from its first bid to its last card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeliefDeal {
    pub seed: u64,
    pub dealer: Seat,
    pub who: [Who; 4],
    /// Klop or berač: there the search does not use the guess.
    pub negative: bool,
    /// By card: the seat that holds it when the first card is led, or
    /// [`OUT`].
    pub places: [u8; 54],
    pub actions: Vec<Action>,
}

fn stream_of(base_seed: u64, index: u64) -> u64 {
    mix(mix(base_seed ^ 0xBE11_EF00_0000_0044) ^ index)
}

/// Who plays the four seats of deal `index`.
pub fn seats_of(set: Set, base_seed: u64, index: u64) -> [Who; 4] {
    let (agent, alone) = match set {
        Set::Mixed => (Who::Agent, index.is_multiple_of(2)),
        Set::Stranger => (Who::Agent, false),
        Set::Wide => (Who::Latest, index.is_multiple_of(3)),
    };
    let mut who = [agent; 4];
    if alone {
        return who;
    }
    let stream = mix(stream_of(base_seed, index) ^ 0x5EA7);
    let below = |n: usize, k: u64| ((uniform(stream, k) * n as f64) as usize).min(n - 1);
    let mut free: Vec<usize> = (0..4).collect();
    for k in 0..=below(3, 0) as u64 {
        let seat = free.remove(below(free.len(), 1 + 2 * k));
        who[seat] = match set {
            Set::Mixed => OTHERS[below(OTHERS.len(), 2 + 2 * k)],
            Set::Stranger => Who::RandomTricks,
            Set::Wide => WIDE[below(WIDE.len(), 2 + 2 * k)],
        };
    }
    who
}

/// Plays deal `index` of `base_seed`. The same for any number of threads.
pub fn play_deal(players: &Players, set: Set, base_seed: u64, index: u64) -> BeliefDeal {
    let (seed, deal, dealer) = deal_of(base_seed, index);
    let who = seats_of(set, base_seed, index);
    let stream = stream_of(base_seed, index);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
    let own_share = if set == Set::Wide && index.is_multiple_of(2) {
        0.0
    } else {
        OWN_SHARE
    };
    // The network of an agent's seat.
    let model_of = |who: Who| match who {
        Who::Latest => &players.latest,
        _ => &players.agent,
    };
    let mut caches: Vec<_> = who.iter().map(|&w| model_of(w).new_seat()).collect();
    let mut bots: Vec<Box<dyn Bot>> = Seat::ALL
        .iter()
        .map(|&s| {
            let key = Key {
                seed: base_seed,
                deal: index,
                seat: s.index() as u8,
                letter: Letter::A,
            };
            let net = |model: &Arc<Model>, rule| -> Box<dyn Bot> {
                Box::new(NetBot::with_rule(Arc::clone(model), key, rule))
            };
            let older = |i: usize| net(&players.older[i], ChoiceRule::LikelyEverywhere);
            let drawn = |i: usize| net(&players.older[i], ChoiceRule::Draw);
            match who[s.index()] {
                Who::Drawn => net(&players.agent, ChoiceRule::Draw),
                Who::C1 => older(0),
                Who::C2 => older(1),
                Who::C3 => older(2),
                Who::C4 => older(3),
                Who::LatestDrawn => net(&players.latest, ChoiceRule::Draw),
                Who::LatestLoose => net(&players.latest, ChoiceRule::Tempered(200)),
                Who::C5 => net(&players.agent, ChoiceRule::LikelyEverywhere),
                Who::C1Drawn => drawn(0),
                Who::C2Drawn => drawn(1),
                Who::C3Drawn => drawn(2),
                Who::C4Drawn => drawn(3),
                Who::Agent | Who::Latest | Who::Rule | Who::RandomTricks => {
                    Box::new(RuleBot::new())
                }
            }
        })
        .collect();
    let mut actions = Vec::new();
    let mut places = None;
    while let Some(seat) = game.to_act() {
        let n = actions.len() as u64;
        let play = game.phase() == Phase::Play;
        if play && places.is_none() {
            let mut at = [OUT; 54];
            for s in Seat::ALL {
                for card in game.private(s).hand() {
                    at[usize::from(card.index())] = s.index() as u8;
                }
            }
            places = Some(at);
        }
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let trick = view.public().tricks().len() as u64;
        let action = match who[seat.index()] {
            kind @ (Who::Agent | Who::Latest) => {
                let cache = &mut caches[seat.index()];
                let decision = OneDecision::cached(model_of(kind), cache, &view)
                    .expect("the network reads the engine's own encoding");
                if play && uniform(stream, n) < own_share {
                    let u = uniform(stream ^ 0x0D2A_0000_0000_0044, n);
                    decision.pick(|logits, legal| draw(logits, legal, u))
                } else {
                    let choice = match kind {
                        Who::Latest => choose_card_likely(&decision, &view, REDRAWS, LIKELY),
                        _ => choose_card(&decision, &view),
                    };
                    choice.map_or(decision.most_likely(), |c| c.action)
                }
            }
            Who::RandomTricks if play && uniform(stream ^ 0x2A2D, trick) < 0.25 => {
                let legal: Vec<Action> = view.legal().iter().collect();
                let u = uniform(stream ^ 0xCA2D, n);
                legal[((u * legal.len() as f64) as usize).min(legal.len() - 1)]
            }
            _ => bots[seat.index()].act(&view).action,
        };
        game.apply(action).expect("a legal action");
        actions.push(action);
    }
    BeliefDeal {
        seed,
        dealer,
        who,
        negative: game.public().contract().is_none_or(|c| c.is_negative()),
        places: places.expect("every deal is played"),
        actions,
    }
}

/// Appends the part file of `deals` (each with its index) to `out`:
/// `MAGIC`, `VERSION` (u32), the number of deals (u32); then per deal
/// [`DEAL_BYTES`]: index u32, seed u64, dealer u8, actions u8, negative u8,
/// 0 u8, the four codes of [`Who`], the 54 places, the slots of the actions
/// padded with [`NO_SLOT`] to [`MAX_DEAL_ACTIONS`].
pub fn write_part(deals: &[(u32, BeliefDeal)], out: &mut Vec<u8>) {
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(deals.len() as u32).to_le_bytes());
    for (index, d) in deals {
        assert!(d.actions.len() <= MAX_DEAL_ACTIONS);
        out.extend_from_slice(&index.to_le_bytes());
        out.extend_from_slice(&d.seed.to_le_bytes());
        out.extend_from_slice(&[
            d.dealer.index() as u8,
            d.actions.len() as u8,
            u8::from(d.negative),
            0,
        ]);
        out.extend(d.who.map(|w| w as u8));
        out.extend_from_slice(&d.places);
        let mut slots = [NO_SLOT; MAX_DEAL_ACTIONS];
        for (s, a) in slots.iter_mut().zip(&d.actions) {
            *s = a.slot() as u8;
        }
        out.extend_from_slice(&slots);
    }
}

/// Where `card` lies for `seat` in the numbers of the card output: 0 out of
/// play, 1 to 3 the seats after it.
pub fn place_for(places: &[u8; 54], seat: Seat, card: Card) -> usize {
    match places[usize::from(card.index())] {
        OUT => 0,
        holder => (usize::from(holder) + 4 - seat.index()) % 4,
    }
}
