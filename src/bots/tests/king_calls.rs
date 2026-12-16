//! A measurement, not a check (spec 034, D238): which king the network
//! calls, and whether it calls the matching king when the same deal is
//! dealt with its four suits permuted. The rules treat the suits alike, so
//! a network that has learned the game should call the permuted king.
//!
//! Self-play, all four seats the network, most likely action before the
//! first card (the app's rule). Each deal is played to the king call twice:
//! as dealt, and with the suits permuted by a permutation drawn from the
//! deal's number.
//!
//! Run (cmd, from `src\bots`; `TAROK_KING_MODEL` names another weight file,
//! `TAROK_HOME_SUITS=1` reads the called suit as pik, as the app does):
//!
//! ```text
//! cargo test --release --features arena --test king_calls -- --ignored --nocapture
//! ```

use std::path::PathBuf;
use std::sync::Arc;

use tarok_bots::arena::deal_of;
use tarok_bots::net::{ChoiceRule, Model, NetBot, choose, probabilities};
use tarok_bots::{BotView, Key, Letter};
use tarok_engine::encode::N_ACTIONS;
use tarok_engine::{Action, Card, CardSet, Deal, Game, Phase, Seat, Suit};

const SEED: u64 = 34_000;
const DEALS: u64 = 4_000;

/// The card in suit `to[s]` at the same strength, for a card of suit `s`.
fn permute_card(card: Card, to: [Suit; 4]) -> Card {
    let Some(suit) = card.suit() else {
        return card;
    };
    let first = |s: Suit| Card::court(s, tarok_engine::Rank::Fant).index() - 4;
    let offset = card.index() - first(suit);
    Card::from_index(first(to[suit.index() as usize]) + offset).expect("a card")
}

fn permute_set(set: CardSet, to: [Suit; 4]) -> CardSet {
    set.iter().map(|c| permute_card(c, to)).collect()
}

/// Permutation number `k` of the 24, as the target suit of each suit.
fn permutation(k: u64) -> [Suit; 4] {
    let mut rest: Vec<Suit> = Suit::ALL.to_vec();
    let mut k = k % 24;
    let mut out = [Suit::Srce; 4];
    for (i, f) in [6u64, 2, 1, 1].iter().enumerate() {
        let j = (k / f) as usize;
        k %= f;
        out[i] = rest.remove(j);
    }
    out
}

/// What happened up to and at the king call.
#[derive(Clone, Debug)]
struct Call {
    declarer: Seat,
    contract: String,
    suit: Suit,
    /// The network's probability of each king slot (srce, karo, pik, križ).
    p: [f64; 4],
    /// Cards of each suit in the declarer's hand at the call.
    counts: [u32; 4],
}

/// Plays the deal to the end of the king call. `None` when no king is called.
fn to_king_call(model: &Arc<Model>, deal: &Deal, dealer: Seat, d: u64) -> Option<Call> {
    let mut game = Game::new(deal, dealer);
    let mut bots: Vec<NetBot> = Seat::ALL
        .iter()
        .map(|s| {
            let key = Key {
                seed: SEED,
                deal: d,
                seat: s.index() as u8,
                letter: Letter::A,
            };
            NetBot::with_rule(Arc::clone(model), key, ChoiceRule::LikelyBeforePlay)
        })
        .collect();
    loop {
        let phase = game.phase();
        if !matches!(
            phase,
            Phase::Bidding | Phase::ContractChoice | Phase::KingCall
        ) {
            return None;
        }
        let seat = game.to_act()?;
        let legal = game.legal_actions();
        let view = BotView::new(game.public(), game.private(seat), legal);
        let out = bots[seat.index()].outputs(&view).expect("the network runs");
        let logits = &out[..N_ACTIONS];
        let slot = choose(ChoiceRule::LikelyBeforePlay, phase, logits, legal, 0.5);
        let action = Action::from_slot(slot).expect("a slot");
        if phase == Phase::KingCall {
            let mut p = [0.0; 4];
            for (s, q) in probabilities(logits, legal) {
                if let Some(Action::CallKing(suit)) = Action::from_slot(s) {
                    p[suit.index() as usize] = q;
                }
            }
            let hand = game.private(seat).hand();
            let counts = Suit::ALL.map(|s| (hand & CardSet::suit(s)).len());
            let Action::CallKing(suit) = action else {
                unreachable!()
            };
            let contract = game
                .public()
                .winning_bid()
                .map_or(String::new(), |c| format!("{c:?}"));
            return Some(Call {
                declarer: seat,
                contract,
                suit,
                p,
                counts,
            });
        }
        game.apply(action).expect("legal");
    }
}

#[test]
#[ignore]
fn measure_king_calls() {
    let path = std::env::var_os("TAROK_KING_MODEL").map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../models/tarok-c1/model.safetensors")
        },
        PathBuf::from,
    );
    println!("model: {}", path.display());
    let mut model = Model::from_bytes(&std::fs::read(&path).expect("weights")).expect("loads");
    if std::env::var_os("TAROK_HOME_SUITS").is_some() {
        println!("home suits, as in the app");
        model = model.with_home_suits();
    }
    let model = Arc::new(model);

    let mut calls = [0u64; 4];
    let mut mean_p = [0.0f64; 4];
    // Calls by the declarer's count in the called suit.
    let mut by_count = [0u64; 9];
    // Two legal kings with the same count in the declarer's hand: which one is called.
    let mut tie_calls = [0u64; 4];
    let mut tie_cases = 0u64;
    let mut n = 0u64;
    let (mut both, mut same_bids, mut equivariant, mut tv_sum) = (0u64, 0u64, 0u64, 0.0f64);
    for d in 0..DEALS {
        let (_, deal, dealer) = deal_of(SEED, d);
        let Some(a) = to_king_call(&model, &deal, dealer, d) else {
            continue;
        };
        n += 1;
        let s = a.suit.index() as usize;
        calls[s] += 1;
        for (mean, p) in mean_p.iter_mut().zip(a.p) {
            *mean += p;
        }
        by_count[a.counts[s] as usize] += 1;
        let legal: Vec<usize> = (0..4).filter(|&i| a.p[i] > 0.0).collect();
        if legal.iter().any(|&i| i != s && a.counts[i] == a.counts[s]) {
            tie_cases += 1;
            tie_calls[s] += 1;
        }

        let to = permutation(d);
        let hands = deal.hands().map(|h| permute_set(h, to));
        let talon = deal.talon().map(|c| permute_card(c, to));
        let pdeal = Deal::new(hands, talon).expect("a permuted deal is a deal");
        let Some(b) = to_king_call(&model, &pdeal, dealer, d) else {
            continue;
        };
        both += 1;
        if b.declarer != a.declarer || b.contract != a.contract {
            continue;
        }
        same_bids += 1;
        if b.suit == to[s] {
            equivariant += 1;
        }
        let tv: f64 = (0..4)
            .map(|i| (a.p[i] - b.p[to[i].index() as usize]).abs())
            .sum::<f64>()
            / 2.0;
        tv_sum += tv;
    }
    let names = ["srce", "karo", "pik", "križ"];
    println!("{DEALS} deals, seed {SEED}, likely-before-play: {n} king calls");
    for i in 0..4 {
        println!(
            "  {:5}: called {:5} ({:.1}%), mean probability {:.3}",
            names[i],
            calls[i],
            100.0 * calls[i] as f64 / n as f64,
            mean_p[i] / n as f64
        );
    }
    println!("  cards of the called suit in the declarer's hand: {by_count:?}");
    println!(
        "  calls with another legal king of the same count: {tie_cases}; by suit {:?}",
        tie_calls
    );
    println!(
        "  permuted deal: king called in both {both}; same declarer and contract {same_bids}; \
         the permuted king called {equivariant} ({:.1}%); mean total variation of the four king probabilities {:.3}",
        100.0 * equivariant as f64 / same_bids.max(1) as f64,
        tv_sum / same_bids.max(1) as f64
    );
}

/// `tarok-c1` with one change: at the king call it averages the network's
/// probability of each king over the 24 suit permutations of its own hand
/// and calls the most likely king of the average. The call is then the
/// same for a hand and its permuted twin, up to the permutation. The other
/// three hands of each permuted game are filled from the remaining cards;
/// they are hidden at the king call, so the network's input does not
/// depend on them. Every other decision is the plain network's.
struct SymKing {
    inner: NetBot,
    model: Arc<Model>,
    key: Key,
}

fn sym_king_probabilities(model: &Arc<Model>, key: Key, view: &BotView<'_>) -> [f64; 4] {
    let public = view.public();
    let me = view.own().seat();
    let hand = view.own().hand();
    let actions: Vec<Action> = public
        .events()
        .iter()
        .filter_map(|e| match e.kind {
            tarok_engine::EventKind::Bid(None) => Some(Action::Pass),
            tarok_engine::EventKind::Bid(Some(c)) | tarok_engine::EventKind::Contract(c) => {
                Some(Action::Bid(c))
            }
            _ => None,
        })
        .collect();
    let mut sum = [0.0f64; 4];
    for k in 0..24 {
        let to = permutation(k);
        let mine = permute_set(hand, to);
        let rest: Vec<Card> = Card::all().filter(|c| !mine.contains(*c)).collect();
        let mut hands = [CardSet::EMPTY; 4];
        hands[me.index()] = mine;
        let mut it = rest.into_iter();
        for s in Seat::ALL {
            if s != me {
                hands[s.index()] = it.by_ref().take(12).collect();
            }
        }
        let talon: Vec<Card> = it.collect();
        let deal = Deal::new(hands, talon.try_into().expect("six cards")).expect("a deal");
        let mut game = Game::new(&deal, public.dealer());
        for &a in &actions {
            game.apply(a).expect("the same bids are legal");
        }
        assert_eq!(game.phase(), Phase::KingCall);
        let legal = game.legal_actions();
        let pview = BotView::new(game.public(), game.private(me), legal);
        let mut bot = NetBot::with_rule(Arc::clone(model), key, ChoiceRule::LikelyBeforePlay);
        let out = bot.outputs(&pview).expect("the network runs");
        for (slot, q) in probabilities(&out[..N_ACTIONS], legal) {
            if let Some(Action::CallKing(suit)) = Action::from_slot(slot) {
                // Suit `suit` of the permuted game is suit to⁻¹(suit) of the real one.
                let real = (0..4).find(|&i| to[i] == suit).expect("a permutation");
                sum[real] += q / 24.0;
            }
        }
    }
    sum
}

impl tarok_bots::Bot for SymKing {
    fn act(&mut self, view: &BotView<'_>) -> tarok_bots::Choice {
        let plain = self.inner.act(view);
        if view.public().phase() != Phase::KingCall {
            return plain;
        }
        let p = sym_king_probabilities(&self.model, self.key, view);
        let best = (0..4)
            .filter(|&i| view.legal().contains(Action::CallKing(Suit::ALL[i])))
            .max_by(|&i, &j| p[i].total_cmp(&p[j]))
            .expect("a legal king");
        tarok_bots::Choice {
            action: Action::CallKing(Suit::ALL[best]),
            line: None,
        }
    }
}

struct SymMaker(Arc<Model>);

impl tarok_bots::arena::Maker for SymMaker {
    fn name(&self) -> String {
        "net:sym-king".into()
    }
    fn make(&self, key: Key) -> Box<dyn tarok_bots::Bot> {
        Box::new(SymKing {
            inner: NetBot::with_rule(Arc::clone(&self.0), key, ChoiceRule::LikelyBeforePlay),
            model: Arc::clone(&self.0),
            key,
        })
    }
}

struct PlainMaker(Arc<Model>);

impl tarok_bots::arena::Maker for PlainMaker {
    fn name(&self) -> String {
        "net:likely-before-play".into()
    }
    fn make(&self, key: Key) -> Box<dyn tarok_bots::Bot> {
        Box::new(NetBot::with_rule(
            Arc::clone(&self.0),
            key,
            ChoiceRule::LikelyBeforePlay,
        ))
    }
}

/// The cost of the king-call habit: the suit-fair king call against the
/// plain network, both otherwise `tarok-c1` under likely-before-play.
/// `TAROK_KING_DEALS` sets the number of deals (default 4,000).
#[test]
#[ignore]
fn measure_suit_fair_king_call() {
    let path = std::env::var_os("TAROK_KING_MODEL").map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../models/tarok-c1/model.safetensors")
        },
        PathBuf::from,
    );
    let deals: u64 = std::env::var("TAROK_KING_DEALS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4_000);
    let model =
        Arc::new(Model::from_bytes(&std::fs::read(&path).expect("weights")).expect("loads"));
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let t = tarok_bots::arena::run(
        &SymMaker(Arc::clone(&model)),
        &PlainMaker(model),
        34_100,
        deals,
        threads,
    )
    .expect("legal play");
    let st = t.statistics();
    println!("model: {}", path.display());
    println!(
        "suit-fair king call (A) against the plain network (B), {deals} deals x 8 seatings, seed 34100, {:.0} s",
        t.seconds
    );
    for (name, i) in [("a", st.a), ("b", st.b), ("h", st.h)] {
        println!(
            "  {name}: {:+.4} ({:+.4} to {:+.4}), {:+.2} points per deal",
            i.mean,
            i.low,
            i.high,
            i.mean * 50.0
        );
    }
    println!("  {}", st.words);
}

/// The suit-fair probabilities of the four kings sum to one on 200 deals,
/// and the permuted games replay the real bids without error.
#[test]
#[ignore]
fn suit_fair_king_call_is_symmetric() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c1/model.safetensors");
    let model =
        Arc::new(Model::from_bytes(&std::fs::read(&path).expect("weights")).expect("loads"));
    let mut checked = 0;
    for d in 0..200 {
        let (_, deal, dealer) = deal_of(SEED, d);
        if to_king_call(&model, &deal, dealer, d).is_none() {
            continue;
        }
        let mut game = Game::new(&deal, dealer);
        let mut bots: Vec<NetBot> = Seat::ALL
            .iter()
            .map(|s| {
                NetBot::with_rule(
                    Arc::clone(&model),
                    Key {
                        seed: SEED,
                        deal: d,
                        seat: s.index() as u8,
                        letter: Letter::A,
                    },
                    ChoiceRule::LikelyBeforePlay,
                )
            })
            .collect();
        while game.phase() != Phase::KingCall {
            let seat = game.to_act().unwrap();
            let legal = game.legal_actions();
            let view = BotView::new(game.public(), game.private(seat), legal);
            let action = tarok_bots::Bot::act(&mut bots[seat.index()], &view).action;
            game.apply(action).unwrap();
        }
        let seat = game.to_act().unwrap();
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let key = Key {
            seed: SEED,
            deal: d,
            seat: seat.index() as u8,
            letter: Letter::A,
        };
        let p = sym_king_probabilities(&model, key, &view);
        assert!(
            (p.iter().sum::<f64>() - 1.0).abs() < 1e-6,
            "deal {d}: {p:?}"
        );
        checked += 1;
    }
    assert!(checked > 50);
}
