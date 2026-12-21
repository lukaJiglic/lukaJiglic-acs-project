//! The labels of spec 042: what the search says about each card.
//!
//! `tarok-c4` with home suits and the search plays all four seats
//! (reading 1). Before the first card every seat takes the network's most
//! likely action. In card play the search chooses, but one card in four
//! is the network's own draw, so the labels also cover positions after a
//! worse card. Every card decision with two or more legal cards and at
//! least one draw gives one row: the legal cards, the mean result of each
//! over the draws, the network's probability of each and the card of the
//! points rule. A row is made from the seat's view only ([`label`]).
//!
//! The file form ([`write_part`]) is read by
//! `src/train/tarok_train/search_learn.py`: little-endian, a header and
//! two arrays of fixed records.

use tarok_engine::{Action, Contract, Game, Phase, Rules, Seat};

use crate::net::{Model, draw, uniform};
use crate::one_decision::OneDecision;
use crate::play_choice::{choose_card_with_means, points_card};
use crate::random::mix;
use crate::set_contract::SetContract;
use crate::view::BotView;

/// The most legal cards of a decision: a hand holds at most 12.
pub const MAX_LEGAL: usize = 12;
/// The share of the cards that is the network's own draw (reading 1).
pub const OWN_SHARE: f64 = 0.25;
/// Draws per decision of these labels: the search as it was in spec 042.
pub const LABEL_DRAWS: usize = 32;
/// The slot of no card.
pub const NO_SLOT: u8 = u8::MAX;
/// The most actions of a deal in the file.
pub const MAX_DEAL_ACTIONS: usize = 192;
/// The first bytes of a part file, and its version.
pub const MAGIC: &[u8; 4] = b"S042";
pub const VERSION: u32 = 1;
/// The bytes of a deal record and of a row record.
pub const DEAL_BYTES: usize = 4 + 8 + 4 + 16 + MAX_DEAL_ACTIONS;
pub const ROW_BYTES: usize = 4 + 8 + MAX_LEGAL + 4 * MAX_LEGAL + 4 * MAX_LEGAL;

/// What the search says at one card decision, from the seat's view only.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// The legal cards, the network's likeliest first.
    pub actions: Vec<Action>,
    /// The mean result of each card over the draws, in relative points.
    pub means: Vec<f64>,
    /// The network's probability of each card, at T = 1.
    pub probs: Vec<f64>,
    /// The card of the points rule, where it applies.
    pub points: Option<Action>,
    /// The card the search chooses.
    pub chosen: Action,
    /// The draws made.
    pub draws: usize,
}

/// The label of the decision of `view`, where the network answered
/// `decision`. `None` outside card play, with one legal card, and where no
/// draw could be made.
pub fn label(decision: &OneDecision, view: &BotView<'_>) -> Option<Label> {
    let (choice, means) = choose_card_with_means(decision, view, LABEL_DRAWS)?;
    if choice.draws == 0 {
        return None;
    }
    let policy = decision.probabilities();
    let actions: Vec<Action> = choice.cards.iter().map(|c| c.action).collect();
    let probs = actions
        .iter()
        .map(|a| policy.iter().find(|(b, _)| b == a).map_or(0.0, |(_, p)| *p))
        .collect();
    Some(Label {
        actions,
        means,
        probs,
        points: points_card(view).map(Action::Play),
        chosen: choice.action,
        draws: choice.draws,
    })
}

/// One row: a label and where it stands in its deal.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The index of the decision in the deal's actions.
    pub decision: usize,
    pub seat: Seat,
    /// [`role`] of the seat.
    pub role: u8,
    pub label: Label,
    /// The card played.
    pub played: Action,
    /// Whether it was the network's own draw.
    pub own: bool,
}

/// One labelled deal.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelledDeal {
    pub seed: u64,
    /// Natural, or set before the cards (D338).
    pub contract: SetContract,
    pub dealer: Seat,
    pub actions: Vec<Action>,
    pub entries: [i32; 4],
    pub rows: Vec<Row>,
    /// Card decisions with two or more legal cards and no draw.
    pub drawless: usize,
}

/// The role of `seat`, from the whole game: 0 declarer, 1 called partner,
/// 2 an opponent of a declarer with a partner, 3 an opponent of a declarer
/// alone, 4 klop. For the reports only: 2 or 3 tells whether a hidden
/// partner exists, which the seat may not know, so it is never an input.
pub fn role(game: &Game, seat: Seat) -> u8 {
    let public = game.public();
    let full = game.full();
    if public.contract() == Some(Contract::Klop) {
        4
    } else if public.declarer() == Some(seat) {
        0
    } else if full.on_declarer_side(seat) {
        1
    } else if full.partner().is_some() {
        2
    } else {
        3
    }
}

/// The view of the seat to act.
fn view(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

/// The stream of a deal's own draws, from the base seed and the deal's
/// index.
pub fn deal_stream(base_seed: u64, index: u64) -> u64 {
    mix(mix(base_seed ^ 0x5EA2_C400_0000_0042) ^ index)
}

/// Plays one deal and labels it. `stream` decides which cards are the
/// network's own draws, and those draws. Under a set `contract` the bids
/// bring it about; in berač only the declarer's cards give rows, because
/// the search gains nothing for the defenders (D338).
pub fn label_deal(
    model: &Model,
    seed: u64,
    contract: SetContract,
    dealer: Seat,
    rules: Rules,
    stream: u64,
) -> LabelledDeal {
    let mut game = Game::with_rules(&contract.deal(seed), dealer, [0; 4], rules);
    let mut seats: Vec<_> = Seat::ALL.iter().map(|_| model.new_seat()).collect();
    let mut actions = Vec::new();
    let mut rows = Vec::new();
    let mut drawless = 0;
    while let Some(seat) = game.to_act() {
        let n = actions.len() as u64;
        let v = view(&game);
        let legal = v.legal();
        let action = if let Some(bid) = contract.bid(&v) {
            bid
        } else if game.phase() == Phase::Play && legal.len() == 1 {
            legal.iter().next().expect("one legal card")
        } else {
            let decision = OneDecision::cached(model, &mut seats[seat.index()], &v)
                .expect("the network reads the engine's own encoding");
            if game.phase() != Phase::Play {
                decision.most_likely()
            } else {
                let own = uniform(stream, n) < OWN_SHARE;
                let drawn = decision.pick(|logits, legal| {
                    draw(logits, legal, uniform(stream ^ 0x0D2A_0000_0000_0042, n))
                });
                match label(&decision, &v) {
                    Some(label) => {
                        let played = if own { drawn } else { label.chosen };
                        let labelled = match contract {
                            SetContract::Berac(declarer) => seat == declarer,
                            _ => true,
                        };
                        if labelled {
                            rows.push(Row {
                                decision: actions.len(),
                                seat,
                                role: role(&game, seat),
                                label,
                                played,
                                own,
                            });
                        }
                        played
                    }
                    None => {
                        drawless += 1;
                        if own { drawn } else { decision.most_likely() }
                    }
                }
            }
        };
        game.apply(action).expect("a legal action");
        actions.push(action);
    }
    LabelledDeal {
        seed,
        contract,
        dealer,
        actions,
        entries: game.score().expect("a finished deal").entries(),
        rows,
        drawless,
    }
}

/// Appends the part file of `deals` (each with its index) to `out`:
///
/// - header: `MAGIC`, `VERSION` (u32), the deals (u32), the rows (u32);
/// - per deal, [`DEAL_BYTES`]: index u32, seed u64, dealer u8, actions u8,
///   rows u8, [`SetContract::code`] u8, entries 4 × i32, the slots of the actions padded with
///   [`NO_SLOT`] to [`MAX_DEAL_ACTIONS`];
/// - per row, [`ROW_BYTES`]: deal index u32, decision u8, seat u8, legal
///   cards u8, points slot u8, played slot u8, own u8, draws u8, role u8,
///   the legal slots, the means (f32) and the probabilities (f32), each
///   padded to [`MAX_LEGAL`].
pub fn write_part(deals: &[(u32, LabelledDeal)], out: &mut Vec<u8>) {
    let rows: usize = deals.iter().map(|(_, d)| d.rows.len()).sum();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(deals.len() as u32).to_le_bytes());
    out.extend_from_slice(&(rows as u32).to_le_bytes());
    for (index, d) in deals {
        assert!(d.actions.len() <= MAX_DEAL_ACTIONS && d.rows.len() <= 255);
        out.extend_from_slice(&index.to_le_bytes());
        out.extend_from_slice(&d.seed.to_le_bytes());
        out.push(d.dealer.index() as u8);
        out.push(d.actions.len() as u8);
        out.push(d.rows.len() as u8);
        out.push(d.contract.code());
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
        for r in &d.rows {
            let l = &r.label;
            assert!(l.actions.len() <= MAX_LEGAL && r.decision < MAX_DEAL_ACTIONS);
            out.extend_from_slice(&index.to_le_bytes());
            out.push(r.decision as u8);
            out.push(r.seat.index() as u8);
            out.push(l.actions.len() as u8);
            out.push(l.points.map_or(NO_SLOT, |a| a.slot() as u8));
            out.push(r.played.slot() as u8);
            out.push(u8::from(r.own));
            out.push(l.draws.min(255) as u8);
            out.push(r.role);
            let mut slots = [NO_SLOT; MAX_LEGAL];
            let mut means = [0f32; MAX_LEGAL];
            let mut probs = [0f32; MAX_LEGAL];
            for i in 0..l.actions.len() {
                slots[i] = l.actions[i].slot() as u8;
                means[i] = l.means[i] as f32;
                probs[i] = l.probs[i] as f32;
            }
            out.extend_from_slice(&slots);
            for m in means {
                out.extend_from_slice(&m.to_le_bytes());
            }
            for p in probs {
                out.extend_from_slice(&p.to_le_bytes());
            }
        }
    }
}
