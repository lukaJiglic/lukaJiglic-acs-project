//! Spec 036, criterion 3, the play-changing toggles: S14 b (reading 2),
//! S18 b (reading 4) and S40 b (reading 12). Each case is written out by
//! hand. Where a value leaves a case unchanged, a second case shows that.

mod common;

use common::flow::{A, B, C, D, act, deal_with, declare, exchange_back_open, say};
use common::{kralj, pip, set, tarok};
use tarok_engine::rules::{KontraLevels, TarokDiscard, TrulaTrick};
use tarok_engine::{
    Action, Card, CardSet, Contract, Deal, Game, Phase, PlayState, Rules, Seat, Suit, Target,
    talon, trick,
};

fn game_under(deal: &Deal, rules: Rules) -> Game {
    Game::with_rules(deal, D, [0; 4], rules)
}

fn discards(game: &Game) -> CardSet {
    game.legal_actions()
        .iter()
        .filter_map(|action| match action {
            Action::Discard(card) => Some(card),
            _ => None,
        })
        .collect()
}

const S14_B: Rules = Rules {
    discard_taroks: TarokDiscard::OnlyForced,
    ..Rules::DEFAULT
};
const S18_B: Rules = Rules {
    kontra_levels: KontraLevels::Two,
    ..Rules::DEFAULT
};
const S40_B: Rules = Rules {
    trula_trick: TrulaTrick::AnyOrder,
    ..Rules::DEFAULT
};

// ---------------------------------------------------------------------
// S14 b: a tarok is discarded only when the hand forces it
// ---------------------------------------------------------------------

#[test]
fn s14_discardable_under_each_value() {
    let srce_1 = pip(Suit::Srce, 1);
    let hand = set(&[
        tarok(1),
        tarok(5),
        tarok(21),
        Card::SKIS,
        srce_1,
        kralj(Suit::Pik),
    ]);
    assert_eq!(
        talon::discardable_under(hand, TarokDiscard::Allowed),
        set(&[tarok(5), srce_1])
    );
    assert_eq!(
        talon::discardable_under(hand, TarokDiscard::OnlyForced),
        set(&[srce_1])
    );
    // No suit card but kings: the taroks may go, the trula never.
    let forced = set(&[tarok(1), tarok(5), tarok(9), kralj(Suit::Pik)]);
    for rule in [TarokDiscard::Allowed, TarokDiscard::OnlyForced] {
        assert_eq!(
            talon::discardable_under(forced, rule),
            set(&[tarok(5), tarok(9)])
        );
    }
    // The Default function is S14 a.
    assert_eq!(
        talon::discardable(hand),
        talon::discardable_under(hand, TarokDiscard::Allowed)
    );
}

/// A holds taroks 1 to 11 and the srce 1. The talon starts with two kings
/// and tarok 13, the first packet of solo tri.
fn s14_deal(a_has_a_suit_card: bool) -> Deal {
    let mut a: Vec<Card> = (1..=11).map(tarok).collect();
    a.push(if a_has_a_suit_card {
        pip(Suit::Srce, 1)
    } else {
        tarok(12)
    });
    deal_with(
        [&a, &[], &[], &[]],
        &[kralj(Suit::Srce), kralj(Suit::Karo), tarok(13)],
    )
}

fn s14_to_discard(rules: Rules, a_has_a_suit_card: bool) -> Game {
    let mut game = game_under(&s14_deal(a_has_a_suit_card), rules);
    declare(&mut game, A, Contract::SoloTri);
    act(&mut game, A, Action::TakePacket(common::flow::packet(0)));
    assert_eq!(game.phase(), Phase::Discard);
    game
}

#[test]
fn s14_b_keeps_taroks_while_a_suit_card_may_go() {
    let srce_1 = pip(Suit::Srce, 1);
    let taroks: CardSet = (2..=11).chain([13]).map(tarok).collect();
    let game = s14_to_discard(Rules::DEFAULT, true);
    assert_eq!(discards(&game), taroks | set(&[srce_1]));
    let mut game = s14_to_discard(S14_B, true);
    assert_eq!(discards(&game), set(&[srce_1]));
    // One card per action: with the srce gone only kings and taroks are
    // left, so the next discard may be a tarok.
    act(&mut game, A, Action::Discard(srce_1));
    assert_eq!(discards(&game), taroks);
}

#[test]
fn s14_b_changes_nothing_when_the_hand_forces_a_tarok() {
    let taroks: CardSet = (2..=13).map(tarok).collect();
    for rules in [Rules::DEFAULT, S14_B] {
        let game = s14_to_discard(rules, false);
        assert_eq!(discards(&game), taroks);
    }
}

// ---------------------------------------------------------------------
// S18 b: two kontra levels
// ---------------------------------------------------------------------

/// Solo tri by A, then: A passes, B kontra on the game, C and D pass. A
/// is to speak with the game at level 1.
fn s18_at_kontra(rules: Rules) -> Game {
    let talon = [pip(Suit::Karo, 1), pip(Suit::Karo, 2), pip(Suit::Karo, 3)];
    let mut game = game_under(&deal_with([&[], &[], &[], &[]], &talon), rules);
    declare(&mut game, A, Contract::SoloTri);
    exchange_back_open(&mut game, 0);
    say(&mut game, A, &[]);
    say(&mut game, B, &[Action::Kontra(Target::Game)]);
    say(&mut game, C, &[]);
    say(&mut game, D, &[]);
    assert_eq!(game.public().kontra_level(Target::Game), 1);
    game
}

#[test]
fn s18_b_allows_re() {
    for rules in [Rules::DEFAULT, S18_B] {
        let game = s18_at_kontra(rules);
        assert_eq!(game.to_act(), Some(A));
        assert!(game.legal_actions().contains(Action::Kontra(Target::Game)));
    }
}

#[test]
fn s18_b_stops_at_re() {
    for (rules, sub_is_legal) in [(Rules::DEFAULT, true), (S18_B, false)] {
        let mut game = s18_at_kontra(rules);
        say(&mut game, A, &[Action::Kontra(Target::Game)]);
        assert_eq!(game.public().kontra_level(Target::Game), 2);
        assert_eq!(game.to_act(), Some(B));
        assert_eq!(
            game.legal_actions().contains(Action::Kontra(Target::Game)),
            sub_is_legal,
            "{rules}"
        );
    }
}

/// The high contracts take the other branch of the kontra rule (D162).
/// Every seat says kontra on the game whenever it may: the level stops at
/// mort under a and at re under b.
#[test]
fn s18_b_stops_at_re_in_the_high_contracts() {
    for contract in [Contract::Berac, Contract::SoloBrez, Contract::Valat] {
        for (rules, top) in [(Rules::DEFAULT, 4), (S18_B, 2)] {
            let mut game = game_under(&deal_with([&[], &[], &[], &[]], &[]), rules);
            declare(&mut game, A, contract);
            let mut steps = 0;
            while game.phase() == Phase::Announcements {
                steps += 1;
                assert!(
                    steps < 40,
                    "{contract} under {rules}: the round does not end"
                );
                let legal = game.legal_actions();
                let action = if legal.contains(Action::Kontra(Target::Game)) {
                    Action::Kontra(Target::Game)
                } else {
                    Action::Done
                };
                game.apply(action).unwrap();
            }
            assert_eq!(
                game.public().kontra_level(Target::Game),
                top,
                "{contract} under {rules}"
            );
        }
    }
}

// ---------------------------------------------------------------------
// S40 b: the pagat wins a trula trick in any order
// ---------------------------------------------------------------------

#[test]
fn s40_winner_of_the_trick() {
    let s = Card::SKIS;
    let m = Card::MOND;
    let p = Card::PAGAT;
    let t2 = tarok(2);
    // Pagat last: the pagat under both values.
    for rule in [TrulaTrick::PagatLast, TrulaTrick::AnyOrder] {
        assert_eq!(trick::winner_so_far_under(&[s, m, p, t2], rule), 2);
    }
    // Pagat first or between: the škis under a, the pagat under b.
    assert_eq!(
        trick::winner_so_far_under(&[p, s, m, t2], TrulaTrick::PagatLast),
        1
    );
    assert_eq!(
        trick::winner_so_far_under(&[p, s, m, t2], TrulaTrick::AnyOrder),
        0
    );
    assert_eq!(
        trick::winner_so_far_under(&[s, p, m], TrulaTrick::PagatLast),
        0
    );
    assert_eq!(
        trick::winner_so_far_under(&[s, p, m], TrulaTrick::AnyOrder),
        1
    );
    // Without all three the value does not matter.
    for rule in [TrulaTrick::PagatLast, TrulaTrick::AnyOrder] {
        assert_eq!(trick::winner_so_far_under(&[p, s, t2], rule), 1);
    }
    // The Default functions are S40 a.
    assert_eq!(trick::winner_so_far(&[p, s, m, t2]), 1);
    assert_eq!(trick::winner(&[p, s, m, t2]), 1);
}

/// Four hands: each seat's named cards plus filler, twelve each. B and C
/// get suit cards only, so their taroks are the named ones; so does D
/// while the suit cards last. A, who leads in every case, gets the rest.
fn hands(named: [&[Card]; 4]) -> [CardSet; 4] {
    let mut taken: CardSet = named
        .iter()
        .flat_map(|cards| cards.iter().copied())
        .collect();
    let mut out = named.map(|cards| cards.iter().copied().collect::<CardSet>());
    for seat in [1, 2, 3, 0] {
        // Suit cards first; taroks only for A and, when the suit cards run
        // out, for D.
        let pool: Vec<Card> = Card::all()
            .filter(|card| !card.is_tarok())
            .chain(Card::all().filter(|card| card.is_tarok() && (seat == 0 || seat == 3)))
            .filter(|&card| !taken.contains(card))
            .take(12 - out[seat].len() as usize)
            .collect();
        for card in pool {
            out[seat].insert(card);
            taken.insert(card);
        }
        assert_eq!(out[seat].len(), 12, "seat {seat}");
    }
    out
}

fn play(state: &mut PlayState, cards: &[Card]) {
    for &card in cards {
        state.play(card).unwrap_or_else(|e| panic!("{card}: {e}"));
    }
}

#[test]
fn s40_b_in_normal_play() {
    let named = [
        &[Card::PAGAT][..],
        &[Card::SKIS][..],
        &[Card::MOND][..],
        &[tarok(2)][..],
    ];
    for (rule, winner) in [(TrulaTrick::PagatLast, B), (TrulaTrick::AnyOrder, A)] {
        let mut state = PlayState::new(hands(named), A).unwrap().with_trula(rule);
        play(&mut state, &[Card::PAGAT, Card::SKIS, Card::MOND, tarok(2)]);
        assert_eq!(state.trick_history()[0].winner, winner, "{rule:?}");
    }
    // Pagat last: A's pagat under both.
    let named = [
        &[Card::SKIS][..],
        &[Card::MOND][..],
        &[Card::PAGAT][..],
        &[tarok(2)][..],
    ];
    for rule in [TrulaTrick::PagatLast, TrulaTrick::AnyOrder] {
        let mut state = PlayState::new(hands(named), A).unwrap().with_trula(rule);
        play(&mut state, &[Card::SKIS, Card::MOND, Card::PAGAT, tarok(2)]);
        assert_eq!(state.trick_history()[0].winner, C, "{rule:?}");
    }
}

/// Klop. A leads tarok 5; B's only tarok is the pagat; C must beat with
/// the mond. D holds the škis and tarok 3. Under a the škis takes the
/// trick, so D must play it. Under b the pagat takes it whatever D plays,
/// so D may play either tarok.
fn klop_hands() -> [CardSet; 4] {
    hands([
        &[tarok(5), tarok(6)][..],
        &[Card::PAGAT][..],
        &[Card::MOND, tarok(4)][..],
        &[Card::SKIS, tarok(3)][..],
    ])
}

#[test]
fn s40_b_in_the_duty_to_beat() {
    for (rule, d_may) in [
        (TrulaTrick::PagatLast, set(&[Card::SKIS])),
        (TrulaTrick::AnyOrder, set(&[Card::SKIS, tarok(3)])),
    ] {
        let mut state = PlayState::new(klop_hands(), A)
            .unwrap()
            .negative()
            .with_trula(rule);
        play(&mut state, &[tarok(5)]);
        assert_eq!(state.legal_cards(), set(&[Card::PAGAT]));
        play(&mut state, &[Card::PAGAT]);
        assert_eq!(state.legal_cards(), set(&[Card::MOND]));
        play(&mut state, &[Card::MOND]);
        assert_eq!(state.legal_cards(), d_may, "{rule:?}");
        assert_eq!(
            trick::legal_cards_negative_under(
                set(&[Card::SKIS, tarok(3)]),
                &[tarok(5), Card::PAGAT, Card::MOND],
                rule
            ),
            d_may
        );
    }
}

#[test]
fn s40_b_reaches_the_game() {
    // The same klop through a whole game: B, C and D pass, A bids klop.
    let [a, b, c, d] = klop_hands().map(|hand| hand.iter().collect::<Vec<_>>());
    let deal = deal_with([&a, &b, &c, &d], &[]);
    for (rules, d_may) in [
        (Rules::DEFAULT, set(&[Card::SKIS])),
        (S40_B, set(&[Card::SKIS, tarok(3)])),
    ] {
        let mut game = game_under(&deal, rules);
        for seat in [B, C, D] {
            act(&mut game, seat, Action::Pass);
        }
        act(&mut game, A, Action::Bid(Contract::Klop));
        assert_eq!(game.phase(), Phase::Play);
        for (seat, card) in [(A, tarok(5)), (B, Card::PAGAT), (C, Card::MOND)] {
            act(&mut game, seat, Action::Play(card));
        }
        let legal: CardSet = game
            .legal_actions()
            .iter()
            .filter_map(|action| match action {
                Action::Play(card) => Some(card),
                _ => None,
            })
            .collect();
        assert_eq!(legal, d_may, "{rules}");
    }
}

#[test]
fn s40_b_in_barvni_valat() {
    // A tarok is led: the trick rule of normal play, with S40.
    let named = [
        &[Card::MOND][..],
        &[Card::PAGAT][..],
        &[Card::SKIS][..],
        &[tarok(2)][..],
    ];
    for (rule, winner) in [(TrulaTrick::PagatLast, C), (TrulaTrick::AnyOrder, B)] {
        let mut state = PlayState::new(hands(named), A)
            .unwrap()
            .colour()
            .with_trula(rule);
        play(&mut state, &[Card::MOND, Card::PAGAT, Card::SKIS, tarok(2)]);
        assert_eq!(state.trick_history()[0].winner, winner, "{rule:?}");
    }
    // A suit is led: the led suit wins under both values.
    let king = kralj(Suit::Srce);
    for rule in [TrulaTrick::PagatLast, TrulaTrick::AnyOrder] {
        assert_eq!(
            trick::winner_colour_under(&[king, Card::SKIS, Card::MOND, Card::PAGAT], rule),
            0
        );
    }
    assert_eq!(
        trick::winner_colour_under(&[Card::MOND, Card::PAGAT, Card::SKIS], TrulaTrick::AnyOrder),
        1
    );
}

#[test]
fn the_seats_are_in_order() {
    // Guards the constants used above.
    assert_eq!([A, B, C, D], Seat::ALL);
}
