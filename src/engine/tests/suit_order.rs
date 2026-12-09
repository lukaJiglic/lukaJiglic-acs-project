//! Spec 034, criteria 1 to 4: the canonical suit order of encoding version 2.
//!
//! A deal and the same deal with its suits permuted are the same game. In
//! version 2 a seat sees both the same way: its observations are equal
//! decision by decision, and the scores are equal.

use tarok_engine::card::{Card, Suit};
use tarok_engine::cardset::CardSet;
use tarok_engine::encode::suits::{self, N_ORDERS, all_orders};
use tarok_engine::encode::{
    self, CRITIC_FEATURES, N_ACTIONS, N_EVENTS, STATE_FEATURES, SuitOrder, TOKEN_FIELDS,
    dealt_hand, gather_tables, observe, observe_canonical, observe_in,
};
use tarok_engine::game::Game;
#[cfg(feature = "vecenv")]
use tarok_engine::vecenv::{VecEnv, deal_seed};
use tarok_engine::{Action, Deal, Phase, Seat};

/// SplitMix64: the test's own random numbers.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// The deal with every card moved by `p`: the same game with other suits.
fn permuted_deal(deal: &Deal, p: SuitOrder) -> Deal {
    let hands = deal.hands().map(|hand| p.cards(hand));
    let talon = deal.talon().map(|card| p.card(card));
    Deal::new(hands, talon).expect("a permuted deal is a deal")
}

/// A random legal action.
fn random_action(game: &Game, rng: &mut Rng) -> Action {
    let legal: Vec<Action> = game.legal_actions().iter().collect();
    legal[rng.below(legal.len())]
}

/// The four seats' dealt hands have no two suits of the same holding.
fn no_ties(deal: &Deal) -> bool {
    deal.hands().iter().all(|&hand| {
        let holdings: Vec<CardSet> = Suit::ALL
            .iter()
            .map(|&s| suits_shifted(hand & CardSet::suit(s), s))
            .collect();
        (0..4).all(|a| (a + 1..4).all(|b| holdings[a] != holdings[b]))
    })
}

/// A suit's cards moved to srce, to compare holdings across suits.
fn suits_shifted(cards: CardSet, suit: Suit) -> CardSet {
    let to_srce = SuitOrder::from_places(swap_places(suit, Suit::Srce)).expect("a swap");
    to_srce.cards(cards)
}

/// The places of the swap of two suits.
fn swap_places(a: Suit, b: Suit) -> [u8; 4] {
    let mut to = [0, 1, 2, 3];
    to.swap(a.index() as usize, b.index() as usize);
    to
}

/// Criterion 4, first bullet: a deal and its permuted twin give the same
/// observations to every seat at every decision, and the same scores.
#[test]
fn c04_permuted_deals_give_the_same_observations_and_rewards() {
    let mut rng = Rng(34_001);
    let orders = all_orders();
    let mut checked = 0;
    for game_index in 0..300u64 {
        let deal = Deal::from_seed(34_000 + game_index);
        if !no_ties(&deal) {
            continue;
        }
        let p = orders[rng.below(N_ORDERS)];
        let dealer = Seat::ALL[(game_index % 4) as usize];
        let mut a = Game::new(&deal, dealer);
        let mut b = Game::new(&permuted_deal(&deal, p), dealer);
        while a.public().phase() != Phase::Over {
            for seat in Seat::ALL {
                assert_eq!(
                    observe_canonical(&a, seat),
                    observe_canonical(&b, seat),
                    "deal {game_index}, seat {seat:?}"
                );
            }
            let action = random_action(&a, &mut rng);
            a.apply(action).expect("legal");
            b.apply(p.action(action))
                .expect("the permuted action is legal");
        }
        assert_eq!(a.score().unwrap().entries(), b.score().unwrap().entries());
        checked += 1;
    }
    assert!(checked > 50, "only {checked} deals without ties");
}

/// Criterion 4, second bullet: the map and its inverse give back every card,
/// suit, action and slot.
#[test]
fn c04_the_map_and_its_inverse_give_back_every_card_and_slot() {
    let orders = all_orders();
    assert_eq!(orders.len(), N_ORDERS);
    assert_eq!(orders[0], SuitOrder::IDENTITY);
    for (index, &order) in orders.iter().enumerate() {
        assert_eq!(order.index(), index);
        assert_eq!(SuitOrder::from_index(index), Some(order));
        let inverse = order.inverse();
        for card in Card::all() {
            assert_eq!(order.real_card(order.card(card)), card);
            assert_eq!(inverse.card(card), order.real_card(card));
            assert_eq!(card.is_tarok(), order.card(card).is_tarok());
            if card.is_tarok() {
                assert_eq!(order.card(card), card);
            }
        }
        for suit in Suit::ALL {
            assert_eq!(order.real_suit(order.suit(suit)), suit);
        }
        let mut seen = [false; N_ACTIONS];
        for slot in 0..N_ACTIONS {
            assert_eq!(order.real_slot(order.slot(slot)), slot);
            seen[order.slot(slot)] = true;
        }
        assert!(seen.iter().all(|&s| s), "the slot map is a permutation");
    }
    assert_eq!(SuitOrder::from_index(N_ORDERS), None);
    assert_eq!(SuitOrder::from_places([0, 0, 1, 2]), None);
}

/// Criterion 4, third bullet: the order of a seat is the order of the hand
/// it was dealt, at every decision of the deal: after the talon, the
/// discard and in card play.
#[test]
fn c04_the_order_is_fixed_for_the_whole_deal() {
    let mut rng = Rng(34_002);
    let mut declarers = 0;
    for game_index in 0..6_000u64 {
        let deal = Deal::from_seed(40_000 + game_index);
        let mut game = Game::new(&deal, Seat::ALL[(game_index % 4) as usize]);
        loop {
            for seat in Seat::ALL {
                assert_eq!(
                    dealt_hand(game.public(), game.private(seat)),
                    deal.hand(seat),
                    "deal {game_index}, seat {seat:?}"
                );
            }
            if game.public().phase() == Phase::Over {
                break;
            }
            let action = random_action(&game, &mut rng);
            game.apply(action).expect("legal");
        }
        if !game.public().taken_cards().is_empty() {
            declarers += 1;
        }
    }
    assert!(declarers > 20, "only {declarers} deals with a talon taken");
}

/// The deal of the hand-built test: seat 0 holds six taroks and the same
/// three cards in karo and in pik; srce and križ are void. The rest is
/// dealt out in card order.
fn tied_deal(swap: bool) -> Deal {
    let card = |index: u8| Card::from_index(index).expect("a card");
    let first = |suit: Suit| 22 + 8 * suit.index();
    let mut own: Vec<Card> = (0..6).map(card).collect();
    for suit in [Suit::Karo, Suit::Pik] {
        for offset in [7, 6, 0] {
            own.push(card(first(suit) + offset));
        }
    }
    let own: CardSet = own.into_iter().collect();
    let rest: Vec<Card> = Card::all().filter(|c| !own.contains(*c)).collect();
    let hand = |n: usize| {
        rest[n * 12..(n + 1) * 12]
            .iter()
            .copied()
            .collect::<CardSet>()
    };
    let talon: [Card; 6] = rest[36..42].try_into().expect("six cards");
    let deal = Deal::new([own, hand(0), hand(1), hand(2)], talon).expect("a deal");
    if swap {
        let p = SuitOrder::from_places(swap_places(Suit::Karo, Suit::Pik)).expect("a swap");
        permuted_deal(&deal, p)
    } else {
        deal
    }
}

/// Criterion 4, fourth bullet: a seat with two suits of the same holding
/// sees the same thing under a swap of those suits, up to the history. At
/// the first decision there is no history yet.
#[test]
fn c04_a_swap_of_two_suits_of_the_same_holding_changes_nothing_before_play() {
    let a = Game::new(&tied_deal(false), Seat::ALL[3]);
    let b = Game::new(&tied_deal(true), Seat::ALL[3]);
    assert_eq!(a.to_act(), b.to_act());
    let seat = Seat::ALL[0];
    assert_eq!(
        a.private(seat).hand(),
        b.private(seat).hand(),
        "the swap keeps seat 0's hand"
    );
    assert_eq!(observe_canonical(&a, seat), observe_canonical(&b, seat));
}

/// Reading 2 (changed in the build): a tie between two suits of the same
/// holding goes to a hash of the whole hand, not to the suit index. So no
/// real suit is preferred: over many hands with srce and križ tied, each
/// comes first about half the time.
#[test]
fn c01_a_tie_prefers_no_real_suit() {
    let mut rng = Rng(34_003);
    let (mut ties, mut srce_first) = (0u32, 0u32);
    for _ in 0..200_000 {
        let hand: CardSet = {
            let mut cards: Vec<Card> = Card::all().collect();
            for i in 0..12 {
                let j = i + rng.below(54 - i);
                cards.swap(i, j);
            }
            cards[..12].iter().copied().collect()
        };
        let srce = hand & CardSet::suit(Suit::Srce);
        let kriz = hand & CardSet::suit(Suit::Kriz);
        if suits_shifted(kriz, Suit::Kriz) != srce {
            continue;
        }
        ties += 1;
        let order = SuitOrder::from_hand(hand);
        if order.suit(Suit::Srce).index() < order.suit(Suit::Kriz).index() {
            srce_first += 1;
        }
    }
    assert!(ties > 2_000, "only {ties} ties");
    let share = f64::from(srce_first) / f64::from(ties);
    assert!(
        (share - 0.5).abs() < 0.03,
        "srce first in {share:.3} of {ties} ties"
    );
}

/// Reading 2: the longest suit comes first; at equal length the stronger
/// holding.
#[test]
fn c01_the_key_is_count_then_holding() {
    let card = |suit: Suit, offset: u8| Card::from_index(22 + 8 * suit.index() + offset).unwrap();
    let hand: CardSet = [
        card(Suit::Pik, 0),
        card(Suit::Pik, 1),
        card(Suit::Pik, 2),
        card(Suit::Karo, 7),
        card(Suit::Karo, 0),
        card(Suit::Srce, 6),
        card(Suit::Srce, 5),
        card(Suit::Kriz, 3),
    ]
    .into_iter()
    .chain((0..4).map(|i| Card::from_index(i).unwrap()))
    .collect();
    let order = SuitOrder::from_hand(hand);
    // pik (3 cards), then karo (king high) before srce (6 and 5), then križ.
    assert_eq!(order.suit(Suit::Pik), Suit::ALL[0]);
    assert_eq!(order.suit(Suit::Karo), Suit::ALL[1]);
    assert_eq!(order.suit(Suit::Srce), Suit::ALL[2]);
    assert_eq!(order.suit(Suit::Kriz), Suit::ALL[3]);
}

/// Criterion 2: the tables the training code applies give what
/// `observe_in` gives, for every order, at random decisions.
#[test]
fn c02_the_gather_tables_equal_the_mapping() {
    let t = gather_tables();
    assert_eq!(t.state.len(), N_ORDERS * STATE_FEATURES);
    assert_eq!(t.critic.len(), N_ORDERS * CRITIC_FEATURES);
    assert_eq!(t.cards.len(), N_ORDERS * 54);
    assert_eq!(t.slots.len(), N_ORDERS * N_ACTIONS);
    assert_eq!(t.events.len(), N_ORDERS * N_EVENTS);
    let mut rng = Rng(34_004);
    let orders = all_orders();
    for game_index in 0..40u64 {
        let mut game = Game::from_seed(34_600 + game_index, Seat::ALL[0]);
        while game.public().phase() != Phase::Over {
            let seat = game.to_act().expect("a seat to act");
            let v1 = observe(&game, seat);
            let o = rng.below(N_ORDERS);
            let order = orders[o];
            let v2 = observe_in(&game, seat, order);
            let row = |table: &[i64], width: usize, i: usize| table[o * width + i] as usize;
            for i in 0..STATE_FEATURES {
                assert_eq!(v2.state[i], v1.state[row(&t.state, STATE_FEATURES, i)]);
            }
            for i in 0..CRITIC_FEATURES {
                assert_eq!(v2.critic[i], v1.critic[row(&t.critic, CRITIC_FEATURES, i)]);
            }
            for i in 0..N_ACTIONS {
                assert_eq!(v2.mask[i], v1.mask[row(&t.slots, N_ACTIONS, i)]);
            }
            for i in 0..54 {
                assert_eq!(v2.card_target[i], v1.card_target[row(&t.cards, 54, i)]);
            }
            for (a, b) in v1.tokens.iter().zip(&v2.tokens) {
                assert_eq!(b[0] as usize, row(&t.events, N_EVENTS, a[0] as usize));
                assert_eq!(a[1..TOKEN_FIELDS], b[1..TOKEN_FIELDS]);
            }
            // The chosen canonical slot maps back to a legal real slot.
            let canonical: Vec<usize> = (0..N_ACTIONS).filter(|&i| v2.mask[i]).collect();
            let pick = canonical[rng.below(canonical.len())];
            let real = row(&t.slots, N_ACTIONS, pick);
            assert!(game.legal_actions().contains_slot(real));
            game.apply(Action::from_slot(real).unwrap()).expect("legal");
        }
    }
}

/// Criterion 2: the identity order is version 1.
#[test]
fn c02_the_identity_order_is_version_1() {
    let mut rng = Rng(34_005);
    let mut game = Game::from_seed(34_700, Seat::ALL[1]);
    while game.public().phase() != Phase::Over {
        for seat in Seat::ALL {
            assert_eq!(
                observe_in(&game, seat, SuitOrder::IDENTITY),
                observe(&game, seat)
            );
        }
        let action = random_action(&game, &mut rng);
        game.apply(action).expect("legal");
    }
}

/// Criterion 2: the environment's order of each row is the order of the
/// hand the seat to act was dealt.
#[cfg(feature = "vecenv")]
#[test]
fn c02_the_env_gives_the_order_of_the_seat_to_act() {
    let base = 34_800;
    let mut env = VecEnv::new(16, base, 2).expect("an env");
    let mut rng = Rng(34_006);
    for _ in 0..400 {
        let orders = env.suit_orders();
        for (table, &o) in orders.iter().enumerate() {
            let (run, deal, _) = env.position(table).expect("a table");
            let game = env.game(table).expect("a table");
            let seat = game.to_act().expect("a seat to act");
            let dealt = Deal::from_seed(deal_seed(base, table as u64, run, u64::from(deal)));
            assert_eq!(o as usize, SuitOrder::from_hand(dealt.hand(seat)).index());
        }
        let actions: Vec<i64> = (0..16)
            .map(|t| random_action(env.game(t).unwrap(), &mut rng).slot() as i64)
            .collect();
        env.step(&actions).expect("legal actions");
    }
}

/// Criterion 4, last bullet: 3,000 seeded deals with suits permuted at
/// random give the four seats the same scores.
#[test]
fn c04_three_thousand_permuted_deals_score_the_same() {
    let mut rng = Rng(34_007);
    let orders = all_orders();
    for game_index in 0..3_000u64 {
        let deal = Deal::from_seed(35_000 + game_index);
        let p = orders[rng.below(N_ORDERS)];
        let dealer = Seat::ALL[(game_index % 4) as usize];
        let mut a = Game::new(&deal, dealer);
        let mut b = Game::new(&permuted_deal(&deal, p), dealer);
        while a.public().phase() != Phase::Over {
            let action = random_action(&a, &mut rng);
            a.apply(action).expect("legal");
            b.apply(p.action(action))
                .expect("the permuted action is legal");
        }
        assert_eq!(
            a.score().unwrap().entries(),
            b.score().unwrap().entries(),
            "deal {game_index}"
        );
    }
}

/// The outputs of a version 2 network go back to real slots and cards.
#[test]
fn c05_outputs_map_back_to_real_slots_and_cards() {
    for order in all_orders() {
        let mut values: Vec<f32> = (0..N_ACTIONS).map(|i| i as f32).collect();
        suits::real_slot_values(order, &mut values);
        for (real, &v) in values.iter().enumerate() {
            assert_eq!(order.slot(real), v as usize);
        }
        let mut rows: Vec<f32> = (0..54 * 4).map(|i| i as f32).collect();
        suits::real_card_rows(order, &mut rows, 4);
        for real in 0..54u8 {
            let canonical = order.card(Card::from_index(real).unwrap()).index() as usize;
            let r = real as usize;
            assert_eq!(
                rows[r * 4..r * 4 + 4],
                [0, 1, 2, 3].map(|k| (canonical * 4 + k) as f32)
            );
        }
    }
    let _ = encode::CANONICAL_VERSION;
}
