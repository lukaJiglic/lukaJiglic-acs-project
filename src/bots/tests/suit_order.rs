//! Spec 034, criterion 5: the network bot reads a version 2 network in the
//! seat's canonical suit order and puts its outputs back by real slot.
//!
//! The test network is `tarok-c1`'s weights with the metadata set to
//! encoding version 2. It plays badly, but the property does not depend on
//! the weights: in a deal and its suit-permuted twin the bot's outputs are
//! the same, moved by the permutation.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::net::{Model, NetBot, OUTPUT_LEN, observe};
use tarok_bots::{Bot, BotView, Key, Letter};
use tarok_engine::encode::suits::{N_ORDERS, all_orders};
use tarok_engine::encode::{N_ACTIONS, SuitOrder};
use tarok_engine::net::weights;
use tarok_engine::{ActionSet, Card, CardSet, Deal, Game, Phase, Seat, Suit};

fn c1_bytes() -> Vec<u8> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c1/model.safetensors");
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `tarok-c1`'s weights, marked as a network of encoding version 2.
fn model_v2() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let file = weights::parse(&c1_bytes()).expect("the release parses");
        let mut meta = file.metadata.clone();
        meta.insert("encoding_version".into(), "2".into());
        let tensors: Vec<_> = file.tensors.into_iter().collect();
        let model = Model::from_bytes(&weights::write(&tensors, &meta)).expect("version 2 loads");
        assert_eq!(model.encoding_version(), 2);
        Arc::new(model)
    }))
}

fn key(deal: u64, seat: usize) -> Key {
    Key {
        seed: 34_500,
        deal,
        seat: seat as u8,
        letter: Letter::A,
    }
}

fn view_for(game: &Game, seat: Seat) -> BotView<'_> {
    let legal = if game.to_act() == Some(seat) {
        game.legal_actions()
    } else {
        ActionSet::EMPTY
    };
    BotView::new(game.public(), game.private(seat), legal)
}

fn permuted_deal(deal: &Deal, p: SuitOrder) -> Deal {
    let hands = deal.hands().map(|hand| p.cards(hand));
    Deal::new(hands, deal.talon().map(|c| p.card(c))).expect("a deal")
}

/// No seat holds two suits the same way: then the canonical order of the
/// twin is the same order moved by the permutation, with no tie to break.
fn no_ties(deal: &Deal) -> bool {
    deal.hands().iter().all(|&hand| {
        let holdings: Vec<u8> = Suit::ALL
            .iter()
            .map(|&s| {
                (hand & CardSet::suit(s))
                    .iter()
                    .map(|c| 1u8 << (c.index() - 22 - 8 * s.index()))
                    .sum()
            })
            .collect();
        (0..4).all(|a| (a + 1..4).all(|b| holdings[a] != holdings[b]))
    })
}

/// The bot's outputs in the twin deal are its outputs in the original,
/// moved by the permutation: logits and q by slot, cards by card, value and
/// partner equal. A bot that did not put the slots back fails here
/// (criterion 18, the planted fault "the suit map not inverted on the slot").
#[test]
fn s034_a_version_2_bot_sees_a_permuted_deal_the_same_way() {
    let model = model_v2();
    let orders = all_orders();
    let mut checked = 0;
    for deal_index in 0..60u64 {
        let deal = Deal::from_seed(34_500 + deal_index);
        if !no_ties(&deal) {
            continue;
        }
        let p = orders[1 + (deal_index as usize % (N_ORDERS - 1))];
        let dealer = Seat::ALL[(deal_index % 4) as usize];
        let mut a = Game::new(&deal, dealer);
        let mut b = Game::new(&permuted_deal(&deal, p), dealer);
        let mut bots_a: Vec<NetBot> = (0..4)
            .map(|s| NetBot::new(Arc::clone(&model), key(deal_index, s)))
            .collect();
        let mut bots_b: Vec<NetBot> = (0..4)
            .map(|s| NetBot::new(Arc::clone(&model), key(deal_index, s)))
            .collect();
        while a.public().phase() != Phase::Over {
            let seat = a.to_act().expect("a seat to act");
            let s = seat.index();
            let out_a = bots_a[s].outputs(&view_for(&a, seat)).expect("outputs");
            let out_b = bots_b[s].outputs(&view_for(&b, seat)).expect("outputs");
            assert_eq!(out_a.len(), OUTPUT_LEN);
            for slot in 0..N_ACTIONS {
                let twin = p.slot(slot);
                assert_eq!(
                    out_a[slot].to_bits(),
                    out_b[twin].to_bits(),
                    "logit of slot {slot}"
                );
                assert_eq!(
                    out_a[N_ACTIONS + slot].to_bits(),
                    out_b[N_ACTIONS + twin].to_bits()
                );
                if out_a[slot].is_finite() {
                    assert!(
                        a.legal_actions().contains_slot(slot),
                        "a finite logit is legal"
                    );
                }
            }
            assert_eq!(
                out_a[2 * N_ACTIONS..2 * N_ACTIONS + 14],
                out_b[2 * N_ACTIONS..2 * N_ACTIONS + 14]
            );
            let cards = OUTPUT_LEN - 216;
            for index in 0..54u8 {
                let card = Card::from_index(index).unwrap();
                let (r, t) = (index as usize, p.card(card).index() as usize);
                assert_eq!(
                    out_a[cards + 4 * r..cards + 4 * r + 4],
                    out_b[cards + 4 * t..cards + 4 * t + 4]
                );
            }
            let choice = bots_a[s].act(&view_for(&a, seat));
            let twin = bots_b[s].act(&view_for(&b, seat));
            assert_eq!(
                p.action(choice.action),
                twin.action,
                "the same choice, moved"
            );
            a.apply(choice.action).expect("a legal choice");
            b.apply(twin.action).expect("a legal choice");
        }
        checked += 1;
    }
    assert!(checked >= 10, "only {checked} deals without ties");
}

/// Criterion 5: a version 1 network is read as before. Its bot's outputs
/// are the network's outputs on the version 1 observation, bit for bit.
#[test]
fn s034_a_version_1_bot_is_unchanged() {
    let model = Arc::new(Model::from_bytes(&c1_bytes()).expect("tarok-c1 loads"));
    assert_eq!(model.encoding_version(), 1);
    let deal = Deal::from_seed(34_600);
    let mut game = Game::new(&deal, Seat::ALL[0]);
    let mut bots: Vec<NetBot> = (0..4)
        .map(|s| NetBot::new(Arc::clone(&model), key(9, s)))
        .collect();
    let mut seats: Vec<_> = (0..4).map(|_| model.new_seat()).collect();
    while game.public().phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let view = view_for(&game, seat);
        let o = observe(&view);
        let want = seats[seat.index()]
            .step(&model, &o.tokens, o.n_tokens, &o.state, &o.mask)
            .unwrap();
        let got = bots[seat.index()].outputs(&view).unwrap();
        assert!(
            got.iter()
                .zip(&want)
                .all(|(x, y)| x.to_bits() == y.to_bits())
        );
        let best = (0..N_ACTIONS)
            .filter(|&s| got[s].is_finite())
            .max_by(|&x, &y| got[x].total_cmp(&got[y]))
            .expect("a legal slot");
        let choice = tarok_engine::Action::from_slot(best).unwrap();
        game.apply(choice).unwrap();
    }
}
