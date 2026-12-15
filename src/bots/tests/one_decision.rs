//! Spec 025, criteria 1 to 3: the outputs of one decision in real slots and
//! cards, cached and from the whole prefix, for encoding versions 1 and 2;
//! and the port of `ppo.possible_partners`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use serde::Deserialize;
use tarok_bots::net::{Model, NetBot, OUTPUT_LEN, most_likely, observe, probabilities};
use tarok_bots::one_decision::{OneDecision, possible_partners};
use tarok_bots::{Bot, BotView, Key, Letter, RuleBot, SeatAgent};
use tarok_engine::encode::suits::{N_ORDERS, all_orders};
use tarok_engine::encode::{N_ACTIONS, SuitOrder};
use tarok_engine::net::weights;
use tarok_engine::{Action, Card, CardSet, Deal, Game, Phase, PublicPartner, Seat, Suit};

/// The first card-location output.
const CARDS: usize = OUTPUT_LEN - 216;

fn c1_bytes() -> Vec<u8> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c1/model.safetensors");
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn model_v1() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(
        MODEL.get_or_init(|| Arc::new(Model::from_bytes(&c1_bytes()).expect("tarok-c1 loads"))),
    )
}

/// `tarok-c1`'s weights, marked as a network of encoding version 2, as in
/// `suit_order.rs`.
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

fn view_of(game: &Game) -> BotView<'_> {
    let seat = game.to_act().expect("a seat to act");
    BotView::new(game.public(), game.private(seat), game.legal_actions())
}

fn bits(out: &[f32]) -> Vec<u32> {
    out.iter().map(|x| x.to_bits()).collect()
}

/// Criterion 3a: on every decision of three seeded deals of `tarok-c1`, the
/// cached form, the whole-prefix form, the net bot's outputs and the plain
/// forward pass are the same bits. So is a cache that skips decisions.
#[test]
fn c03a_the_cached_and_the_whole_form_are_equal_bit_for_bit() {
    let model = model_v1();
    let mut decisions = 0;
    let mut phases: BTreeSet<String> = BTreeSet::new();
    for seed in [25_001u64, 25_002, 25_003] {
        let mut game = Game::new(&Deal::from_seed(seed), Seat::ALL[(seed % 4) as usize]);
        let mut seats: Vec<SeatAgent> = (0..4).map(|_| model.new_seat()).collect();
        let mut lazy: Vec<SeatAgent> = (0..4).map(|_| model.new_seat()).collect();
        let mut bots: Vec<NetBot> = (0..4u8)
            .map(|seat| {
                let key = Key {
                    seed,
                    deal: 1,
                    seat,
                    letter: Letter::A,
                };
                NetBot::new(Arc::clone(&model), key)
            })
            .collect();
        let mut drawn = seed;
        while game.phase() != Phase::Over {
            let view = view_of(&game);
            let s = view.seat().index();
            let cached = OneDecision::cached(&model, &mut seats[s], &view).expect("cached");
            let whole = OneDecision::whole(&model, &view).expect("whole");
            let want = bits(&whole.outputs());
            assert_eq!(want.len(), OUTPUT_LEN);
            assert_eq!(bits(&cached.outputs()), want, "seed {seed}");
            assert_eq!(bits(&bots[s].outputs(&view).expect("the bot")), want);
            // Version 1 with nothing between: the encoder, then the network.
            let o = observe(&view);
            let plain = model
                .prefix(&o.tokens, o.n_tokens, &o.state, &o.mask)
                .expect("the network");
            assert_eq!(bits(&plain), want);
            // The user asks for a hint now and then only.
            if decisions % 3 == 0 {
                let l = OneDecision::cached(&model, &mut lazy[s], &view).expect("lazy");
                assert_eq!(bits(&l.outputs()), want, "a cache that skipped decisions");
            }
            // The choice and the policy are the net bot's own.
            assert_eq!(
                whole.most_likely().slot(),
                most_likely(&plain[..N_ACTIONS], view.legal())
            );
            let pi: Vec<(usize, f64)> = whole
                .probabilities()
                .into_iter()
                .map(|(a, p)| (a.slot(), p))
                .collect();
            assert_eq!(pi, probabilities(&plain[..N_ACTIONS], view.legal()));
            decisions += 1;
            phases.insert(format!("{:?}", game.phase()));
            // The choice before the first card; then half the moves are any
            // legal card.
            drawn = drawn
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let action = if game.phase() != Phase::Play || drawn >> 63 == 0 {
                whole.most_likely()
            } else {
                let legal = view.legal();
                legal
                    .nth(((drawn >> 33) % u64::from(legal.len())) as u32)
                    .expect("a legal action")
            };
            game.apply(action).expect("legal");
        }
    }
    assert!(decisions > 150, "{decisions} decisions");
    assert_eq!(phases.len(), 7, "every phase: {phases:?}");
}

fn permuted_deal(deal: &Deal, p: SuitOrder) -> Deal {
    let hands = deal.hands().map(|hand| p.cards(hand));
    Deal::new(hands, deal.talon().map(|c| p.card(c))).expect("a deal")
}

/// No seat holds two suits the same way, so the canonical order has no tie
/// for the hash to break (as in `suit_order.rs`).
fn no_ties(deal: &Deal) -> bool {
    deal.hands().iter().all(|&hand| {
        let holdings: Vec<u64> = Suit::ALL
            .iter()
            .map(|&s| (hand & CardSet::suit(s)).bits() >> (22 + 8 * s.index()))
            .collect();
        (0..4).all(|a| (a + 1..4).all(|b| holdings[a] != holdings[b]))
    })
}

/// Criterion 3b: for a version 2 network, a deal and its suit-permuted twin
/// give the same outputs after the permutation, in both forms. The outputs
/// are by real slot: a logit is finite exactly where the real action is
/// legal. A decision whose slots are not put back fails here.
#[test]
fn c03b_a_version_2_network_answers_a_permuted_deal_the_same_way() {
    let model = model_v2();
    let orders = all_orders();
    let mut deals = 0;
    let mut king_calls = 0;
    for n in 0..60u64 {
        let deal = Deal::from_seed(25_100 + n);
        if !no_ties(&deal) {
            continue;
        }
        let p = orders[1 + (n as usize % (N_ORDERS - 1))];
        let dealer = Seat::ALL[(n % 4) as usize];
        let mut a = Game::new(&deal, dealer);
        let mut b = Game::new(&permuted_deal(&deal, p), dealer);
        let mut cache_a: Vec<SeatAgent> = (0..4).map(|_| model.new_seat()).collect();
        let mut cache_b: Vec<SeatAgent> = (0..4).map(|_| model.new_seat()).collect();
        // rule-v0 plays, so kings are called; its moves are permuted.
        let mut rule: Vec<RuleBot> = (0..4).map(|_| RuleBot::new()).collect();
        while a.phase() != Phase::Over {
            let (va, vb) = (view_of(&a), view_of(&b));
            assert_eq!(va.seat(), vb.seat());
            let s = va.seat().index();
            let da = OneDecision::cached(&model, &mut cache_a[s], &va).expect("outputs");
            let db = OneDecision::cached(&model, &mut cache_b[s], &vb).expect("outputs");
            let (oa, ob) = (da.outputs(), db.outputs());
            if deals < 2 {
                let whole = OneDecision::whole(&model, &va).expect("outputs");
                assert_eq!(bits(&whole.outputs()), bits(&oa));
            }
            for slot in 0..N_ACTIONS {
                let twin = p.slot(slot);
                assert_eq!(oa[slot].to_bits(), ob[twin].to_bits(), "logit {slot}");
                assert_eq!(
                    oa[N_ACTIONS + slot].to_bits(),
                    ob[N_ACTIONS + twin].to_bits(),
                    "q {slot}"
                );
                assert_eq!(
                    oa[slot].is_finite(),
                    a.legal_actions().contains_slot(slot),
                    "slot {slot} is a real slot"
                );
            }
            assert_eq!(oa[2 * N_ACTIONS..CARDS], ob[2 * N_ACTIONS..CARDS]);
            for index in 0..54u8 {
                let card = Card::from_index(index).expect("a card");
                let (r, t) = (4 * index as usize, 4 * p.card(card).index() as usize);
                assert_eq!(oa[CARDS + r..CARDS + r + 4], ob[CARDS + t..CARDS + t + 4]);
            }
            assert_eq!(p.action(da.most_likely()), db.most_likely());
            for (action, pi) in da.probabilities() {
                let twin = db
                    .probabilities()
                    .into_iter()
                    .find(|(x, _)| *x == p.action(action))
                    .expect("the twin's action");
                assert_eq!(pi.to_bits(), twin.1.to_bits());
            }
            assert_eq!(
                possible_partners(va.public(), va.own()),
                possible_partners(vb.public(), vb.own())
            );
            king_calls += u32::from(a.phase() == Phase::KingCall);
            let action = rule[s].act(&va).action;
            a.apply(action).expect("legal");
            b.apply(p.action(action)).expect("legal in the twin");
        }
        deals += 1;
    }
    assert!(deals >= 10, "only {deals} deals without ties");
    assert!(king_calls >= 5, "only {king_calls} king calls");
}

#[derive(Deserialize)]
struct Fixture {
    deals: Vec<RecordedDeal>,
}

/// One deal of `tests/data/possible-partners.json`, written by
/// `src/train/tests/test_spec025.py`.
#[derive(Deserialize)]
struct RecordedDeal {
    seed: String,
    dealer: u8,
    slots: Vec<usize>,
    seats: Vec<usize>,
    /// Per decision: the relative seats `ppo.possible_partners` leaves.
    possible: Vec<Vec<usize>>,
}

/// Criterion 2: the port equals `ppo.possible_partners` on over 1,000
/// recorded decisions, in every role.
#[test]
fn c02_possible_partners_equals_ppo_on_recorded_decisions() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/possible-partners.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let fixture: Fixture = serde_json::from_str(&text).expect("the fixture reads");
    let mut compared = 0;
    // Declarer, called partner, opponent; each with the partner hidden and public.
    let mut seen = [[0u32; 2]; 3];
    for deal in &fixture.deals {
        let cards = Deal::from_seed(deal.seed.parse().expect("a seed"));
        let mut game = Game::new(&cards, Seat::new(deal.dealer).expect("a seat"));
        for (k, &slot) in deal.slots.iter().enumerate() {
            let view = view_of(&game);
            let seat = view.seat();
            assert_eq!(seat.index(), deal.seats[k], "the same deal");
            let got = possible_partners(view.public(), view.own());
            let want: [bool; 4] = std::array::from_fn(|r| deal.possible[k].contains(&r));
            assert_eq!(got, want, "seed {}, decision {k}", deal.seed);
            compared += 1;
            let public = matches!(view.public().partner(), PublicPartner::With(_));
            if view.public().called_suit().is_some() {
                let role = if view.public().declarer() == Some(seat) {
                    0
                } else if view.own().is_called_partner() {
                    1
                } else {
                    2
                };
                seen[role][usize::from(public)] += 1;
            }
            game.apply(Action::from_slot(slot).expect("an action"))
                .expect("legal");
        }
        assert_eq!(game.phase(), Phase::Over);
    }
    assert!(compared >= 1_000, "{compared} decisions");
    assert!(
        seen.iter().flatten().all(|&n| n >= 10),
        "every role, hidden and public: {seen:?}"
    );
}
