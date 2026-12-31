//! What the network says about one decision, and what the seat knows there
//! (spec 025, criteria 4 to 7): the JSON of the explanation panel. No text:
//! the panel's templates are in the app (`src/explain/`).
//!
//! The information rule (D94): everything here is read from the public view
//! and the private view of the seat that decides, through one [`BotView`].
//! The game itself is used for that view only, and for the copy the discard
//! chain is played on.

use serde::Serialize;
use tarok_bots::net::{OUTPUT_LEN, exp_neg};
use tarok_bots::{
    BotView, Decider, Model, OneDecision, PlayChoice, SeatAgent, agent_ahead, agent_card,
    agent_choice, possible_partners,
};
use tarok_engine::encode::{N_ACTIONS, N_SCORE_PARTS};
use tarok_engine::game::{PrivateView, PublicView};
use tarok_engine::{Action, Card, CardSet, Contract, Game, Phase, PublicPartner, Seat, Target};

use crate::review::{ReviewError, at_decision};
use crate::table::{Level, TableError, USER};
use crate::view::phase_name;

/// A reward of 1 is 50 relative points (`docs/encoding.md` section 8).
const POINTS: f64 = 50.0;

/// The name of the user's seat where a bot has its level.
pub const USER_LEVEL: &str = "user";

/// One legal action.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ActionView {
    pub slot: u16,
    /// The policy at T = 1 (reading 2), 0 to 1. 0 where not `choosable`.
    pub pi: f64,
    /// The estimated result of the deal after this action, in relative points.
    pub q: f64,
    /// False only for slots 10 and 89 under a network that was not trained
    /// with the switch (spec 036, reading 16): it never takes them, and its
    /// `q` there means nothing.
    pub choosable: bool,
}

/// One discard of the chain (open point J).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ChainLink {
    pub card: u8,
    /// The policy of this card after the cards before it.
    pub pi: f64,
}

/// One card against the agent's choice, on the same redrawn hands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CardAgainst {
    pub slot: u16,
    /// What this card would lose, in relative points; negative if the draws
    /// alone speak for it.
    pub loss: f64,
    /// The standard error of `loss`.
    pub error: f64,
    /// On how many redrawn hands this card did better, and worse, than the
    /// agent's card (spec 027).
    pub better: u32,
    pub worse: u32,
}

/// How the agent's move was found (spec 040). Only where it searched: in card
/// play with two or more legal cards, and with a belief network at the talon
/// pick and the discards (spec 047).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayView {
    /// "network", "points" or "search".
    pub decider: &'static str,
    /// The network's most likely card.
    pub network: u16,
    /// The redrawn hands the choice rests on, each counted as often as it was
    /// taken (spec 044); 0 if none could be made.
    pub draws: u32,
    /// The even draws that `draws` were taken from by weight; 0 where the even
    /// draws themselves are used (klop and berač) and where the hands are
    /// dealt straight from the guess (spec 046).
    pub pool: u32,
    /// The hands follow the network's guess: from the pool, or without one
    /// straight from the guess (spec 046). False for even draws.
    pub guessed: bool,
    /// On how many of them the choice did better, and worse, than the
    /// network's card.
    pub better: u32,
    pub worse: u32,
    /// Every legal card, in rising slot order; empty without draws.
    pub cards: Vec<CardAgainst>,
}

impl PlayView {
    pub(crate) fn of(choice: &PlayChoice) -> PlayView {
        let mut cards: Vec<CardAgainst> = choice
            .cards
            .iter()
            .map(|c| CardAgainst {
                slot: c.action.slot() as u16,
                loss: c.loss,
                error: c.error,
                better: c.better as u32,
                worse: c.worse as u32,
            })
            .collect();
        cards.sort_by_key(|c| c.slot);
        PlayView {
            decider: match choice.decider {
                Decider::Network => "network",
                Decider::Points => "points",
                Decider::Search => "search",
            },
            network: choice.network.slot() as u16,
            draws: choice.draws as u32,
            pool: choice.pool as u32,
            guessed: choice.guessed,
            better: choice.better as u32,
            worse: choice.worse as u32,
            cards,
        }
    }
}

/// The partner head. The classes are "none", then the seats one, two and
/// three places after the deciding seat.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartnerHead {
    /// The head's four outputs as the network gives them.
    pub raw: [f64; 4],
    /// Their softmax over all four classes: not renormalised over `possible`.
    pub p: [f64; 4],
    /// The seats that can still be the one teammate (engine seats), in the
    /// order of the classes: `ppo.possible_partners`, as G8 was measured.
    pub possible: Vec<u8>,
}

/// The seat's role, once it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Declarer,
    /// The called partner.
    Partner,
    Opponent,
    /// Klop.
    NoTeams,
}

/// What the seat knows about its one teammate. `public` says that all four
/// seats know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Teammate {
    /// The teams are not fixed: before the contract, and before the king is
    /// called where one is.
    NotFixed,
    /// Klop.
    NoTeams,
    /// The declarer plays alone. Not public: the declarer holds the king it
    /// called.
    Alone { public: bool },
    /// This seat is on the same side. Not public: the called partner's own
    /// knowledge.
    Seat { seat: u8, public: bool },
    /// There is a called king and this seat does not know who holds it.
    Hidden,
}

/// The role, the teammate, and each seat's side as far as this seat knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Teams {
    pub role: Option<Role>,
    pub teammate: Teammate,
    /// True the declarer's side, false the opponents', by engine seat.
    pub sides: [Option<bool>; 4],
}

/// Where a trula card is, as far as the seat knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Place {
    /// In the seat's own hand.
    Hand,
    Played,
    /// Discarded by the declarer, in the seat's knowledge.
    LaidAway,
    /// In the open talon and not taken, or given to a trick in klop.
    Talon,
    /// Not seen, or taken from the open talon by another seat.
    Out,
}

/// Facts counted from the view (reading 5), not the network's beliefs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    /// Taroks that can still come from another seat, or lie in a talon the
    /// seat has not seen.
    pub taroks_out: u8,
    pub pagat: Place,
    pub mond: Place,
    pub skis: Place,
}

/// The JSON of `explain` and `explainRecord`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Explanation {
    /// The index of the decision in the deal's record.
    pub decision: u32,
    pub phase: &'static str,
    /// The seat that decides.
    pub seat: u8,
    /// Who plays the seat: "user", or the level's name; none if not known.
    pub level: Option<&'static str>,
    pub declarer: Option<u8>,
    /// The contract once it is fixed.
    pub contract: Option<u8>,
    /// The kontra level per target before the decision: a kontra's name
    /// depends on it.
    pub kontra: [u8; 6],
    /// Every legal action, in rising slot order.
    pub actions: Vec<ActionView>,
    /// The agent's choice: a slot of `actions`, as the bot makes it
    /// ([`agent_choice`]; specs 040, 044 and 047).
    pub choice: u16,
    /// How the move was found, where the agent searched.
    pub play: Option<PlayView>,
    /// Discard phase: the cards the agent would still lay away, each its
    /// choice after the one before. The first is `choice`.
    pub discard_chain: Option<Vec<ChainLink>>,
    /// The ten parts of the deal's estimated result, in relative points, in
    /// the order of the score. Part 9 is training-only (reading 4).
    pub value: [f64; N_SCORE_PARTS],
    pub partner: PartnerHead,
    pub role: Option<Role>,
    pub teammate: Teammate,
    pub sides: [Option<bool>; 4],
    pub facts: Facts,
    /// The slot that was played: `explainRecord` only.
    pub taken: Option<u16>,
}

impl Explanation {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("an explanation serialises")
    }
}

fn seat_index(seat: Seat) -> u8 {
    seat.index() as u8
}

/// What the seat of `own` knows about the teams.
pub fn teams(public: PublicView<'_>, own: PrivateView<'_>) -> Teams {
    let me = own.seat();
    let declarer = public.declarer();
    if public.contract() == Some(Contract::Klop) {
        return Teams {
            role: Some(Role::NoTeams),
            teammate: Teammate::NoTeams,
            sides: [None; 4],
        };
    }
    let fixed = public
        .contract()
        .is_some_and(|c| !c.calls_king() || public.called_suit().is_some());
    let (true, Some(declarer)) = (fixed, declarer) else {
        return Teams {
            role: (declarer == Some(me)).then_some(Role::Declarer),
            teammate: Teammate::NotFixed,
            sides: Seat::ALL.map(|s| public.side_of(s)),
        };
    };
    let role = if declarer == me {
        Role::Declarer
    } else if own.is_called_partner() {
        Role::Partner
    } else {
        Role::Opponent
    };
    let sides = Seat::ALL.map(|s| own.knows_side_of(s));
    let teammate = match (public.partner(), role) {
        (PublicPartner::Alone, _) => Teammate::Alone { public: true },
        (PublicPartner::With(partner), Role::Declarer) => Teammate::Seat {
            seat: seat_index(partner),
            public: true,
        },
        (known, Role::Partner) => Teammate::Seat {
            seat: seat_index(declarer),
            public: known != PublicPartner::NotKnown,
        },
        // The declarer who holds the king it called.
        (PublicPartner::NotKnown, Role::Declarer)
            if public.called_king().is_some_and(|k| own.hand().contains(k)) =>
        {
            Teammate::Alone { public: false }
        }
        (PublicPartner::NotKnown, Role::Declarer) => Teammate::Hidden,
        // The other opponent: the partner is public, or a kontra showed
        // that seat as an opponent (D150).
        (_, _) => Seat::ALL
            .into_iter()
            .find(|&s| s != me && sides[s.index()] == Some(false))
            .map_or(Teammate::Hidden, |s| Teammate::Seat {
                seat: seat_index(s),
                public: true,
            }),
    };
    Teams {
        role: Some(role),
        teammate,
        sides,
    }
}

/// The facts of reading 5 from the seat's two views.
pub fn facts(public: PublicView<'_>, own: PrivateView<'_>) -> Facts {
    let hand = own.hand();
    let played: CardSet = public
        .tricks()
        .iter()
        .flat_map(|t| t.cards)
        .chain(public.current_trick().iter().copied())
        .collect();
    let laid_away = own.discards() | public.shown_discards();
    let open: CardSet = public.talon().into_iter().flatten().collect();
    let talon = open.difference(public.taken_cards()) | public.klop_talon();
    let place = |card: Card| {
        if hand.contains(card) {
            Place::Hand
        } else if played.contains(card) {
            Place::Played
        } else if laid_away.contains(card) {
            Place::LaidAway
        } else if talon.contains(card) {
            Place::Talon
        } else {
            Place::Out
        }
    };
    Facts {
        taroks_out: CardSet::TAROKS
            .iter()
            .filter(|&c| place(c) == Place::Out)
            .count() as u8,
        pagat: place(Card::PAGAT),
        mond: place(Card::MOND),
        skis: place(Card::SKIS),
    }
}

/// The view of the seat to act in `game`: all that an explanation reads.
pub(crate) fn view_of(game: &Game) -> Result<BotView<'_>, TableError> {
    let seat = game.to_act().ok_or(TableError::Over)?;
    Ok(BotView::new(
        game.public(),
        game.private(seat),
        game.legal_actions(),
    ))
}

/// The network's answer at the decision of `view`, by the seat's cache.
pub(crate) fn answer(
    model: &Model,
    agent: &mut SeatAgent,
    view: &BotView<'_>,
) -> Result<OneDecision, TableError> {
    OneDecision::cached(model, agent, view).map_err(|e| TableError::Network(e.to_string()))
}

/// The network reads the deal up to the decision, for its cache only; no
/// card is searched (spec 040).
pub(crate) fn warm_game(
    model: &Model,
    agent: &mut SeatAgent,
    game: &Game,
) -> Result<(), TableError> {
    answer(model, agent, &view_of(game)?).map(|_| ())
}

/// The agent's search at the decision of `view`, with its numbers: in card
/// play, at the talon pick and at the discards. `None` where the network
/// decides alone; with it this is [`agent_choice`].
pub(crate) fn searched(answered: &OneDecision, view: &BotView<'_>) -> Option<PlayChoice> {
    agent_card(answered, view).or_else(|| agent_ahead(answered, view))
}

/// The policy of one action.
fn pi_of(policy: &[(Action, f64)], action: Action) -> Option<f64> {
    policy.iter().find(|(a, _)| *a == action).map(|&(_, p)| p)
}

/// Every legal action of the view with its policy and estimate, in rising
/// slot order.
pub(crate) fn action_views(view: &BotView<'_>, answered: &OneDecision) -> Vec<ActionView> {
    let policy = answered.probabilities();
    let out = answered.outputs();
    view.legal()
        .iter()
        .map(|a| {
            let pi = pi_of(&policy, a);
            ActionView {
                slot: a.slot() as u16,
                pi: pi.unwrap_or(0.0),
                q: f64::from(out[N_ACTIONS + a.slot()]) * POINTS,
                choosable: pi.is_some(),
            }
        })
        .collect()
}

/// The agent's discards from this decision to the end of the phase, on a
/// copy of the game: `choice`, then each its choice after those before.
fn discard_chain(
    model: &Model,
    agent: &mut SeatAgent,
    game: &Game,
    first: &OneDecision,
    choice: Action,
) -> Result<Vec<ChainLink>, TableError> {
    // A tarok laid down on the copy is a token; the seat's cache must not
    // keep it.
    let real = agent.len();
    let mut copy = game.clone();
    let mut decision = first.clone();
    let mut action = choice;
    let mut chain = Vec::new();
    loop {
        let Action::Discard(card) = action else {
            unreachable!("only discards are legal in the discard phase");
        };
        chain.push(ChainLink {
            card: card.index(),
            pi: pi_of(&decision.probabilities(), action).expect("the choice is legal"),
        });
        copy.apply(action).expect("the choice is legal");
        if copy.phase() != Phase::Discard {
            break;
        }
        let view = view_of(&copy)?;
        decision = answer(model, agent, &view)?;
        action = agent_choice(&decision, &view);
    }
    agent.truncate(real);
    Ok(chain)
}

/// The explanation of the decision that `game` waits for, for the seat to
/// act. `agent` is that seat's cache of this deal, or a new one: the result
/// has the same bits. After an error the cache must be thrown away.
pub fn explain_game(
    model: &Model,
    agent: &mut SeatAgent,
    game: &Game,
    decision: usize,
    level: Option<&'static str>,
) -> Result<Explanation, TableError> {
    let view = view_of(game)?;
    let (public, own) = (view.public(), view.own());
    let answered = answer(model, agent, &view)?;
    let play = searched(&answered, &view);
    let choice = play
        .as_ref()
        .map_or_else(|| answered.most_likely(), |p| p.action);
    let out = answered.outputs();
    debug_assert_eq!(out.len(), OUTPUT_LEN);
    let actions = action_views(&view, &answered);
    let discard_chain = if public.phase() == Phase::Discard {
        Some(discard_chain(model, agent, game, &answered, choice)?)
    } else {
        None
    };
    let value = &out[2 * N_ACTIONS..][..N_SCORE_PARTS];
    let head = &out[2 * N_ACTIONS + N_SCORE_PARTS..][..4];
    let raw: [f64; 4] = std::array::from_fn(|i| f64::from(head[i]));
    let possible = possible_partners(public, own);
    let teams = teams(public, own);
    Ok(Explanation {
        decision: decision as u32,
        phase: phase_name(public.phase()),
        seat: seat_index(view.seat()),
        level,
        declarer: public.declarer().map(seat_index),
        contract: public.contract().map(|c| c.index() as u8),
        kontra: Target::ALL.map(|t| public.kontra_level(t)),
        actions,
        choice: choice.slot() as u16,
        play: play.as_ref().map(PlayView::of),
        discard_chain,
        value: std::array::from_fn(|i| f64::from(value[i]) * POINTS),
        partner: PartnerHead {
            raw,
            p: softmax(raw),
            possible: (1..4)
                .filter(|&r| possible[r])
                .map(|r| seat_index(view.seat().plus(r)))
                .collect(),
        },
        role: teams.role,
        teammate: teams.teammate,
        sides: teams.sides,
        facts: facts(public, own),
        taken: None,
    })
}

/// The softmax, with the same bits natively and in WASM.
fn softmax(x: [f64; 4]) -> [f64; 4] {
    let max = x.into_iter().fold(f64::NEG_INFINITY, f64::max);
    let w = x.map(|v| exp_neg(v - max));
    let total: f64 = w.iter().sum();
    w.map(|v| v / total)
}

/// The explanation of decision `k` of the finished deal in `record`, for
/// the seat that took it (criterion 7). The record is replayed as the
/// review replays it and refused as the review refuses it (D135). It does
/// not hold the bots' level; `level` is what the caller knows of it, and
/// the user's seat is always "user".
pub fn explain_record(
    model: &Model,
    record: &str,
    k: usize,
    level: Option<Level>,
) -> Result<Explanation, ReviewError> {
    let (at, taken) = at_decision(record, k)?;
    let name = if at.to_act() == Some(USER) {
        Some(USER_LEVEL)
    } else {
        level.map(Level::name)
    };
    let mut e = explain_game(model, &mut model.new_seat(), &at, k, name)
        .map_err(|e| ReviewError(e.to_string()))?;
    e.taken = Some(taken.slot() as u16);
    Ok(e)
}
