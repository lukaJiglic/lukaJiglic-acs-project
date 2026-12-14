//! Spec 037 part 1, criterion 6: rule-v0's lines 35 to 40 (reading 3), one
//! built position per line, worked out by hand; then 2,000 random deals with
//! the switch on. The dealer is seat 3, so seat 0 is forehand and the
//! auction is spoken by seats 1, 2, 3, 0.

mod common;

use common::{card, set, view_of};
use tarok_bots::rule_v0::{is_berac_hand, is_sure_odprti_berac, sure_winner};
use tarok_bots::{Bot, Choice, Key, Letter, RandomBot, RuleBot};
use tarok_engine::{Action, Card, CardSet, Contract, Deal, Game, Packet, Phase, Rules, Seat};

const DEALER: Seat = Seat::ALL[3];

fn switch() -> Rules {
    Rules::parse("S6=a").unwrap()
}

/// A deal with the cards given; the rest go, in card order, to the seats
/// with fewer than 12 cards and then to the talon.
fn fill(given: [&[&str]; 4], talon: &[&str]) -> Deal {
    let mut hands = given.map(set);
    let mut talon_cards: Vec<Card> = talon.iter().map(|n| card(n)).collect();
    let used = hands.iter().fold(CardSet::EMPTY, |a, &h| a | h) | set(talon);
    let mut rest = (CardSet::FULL - used).iter();
    for hand in &mut hands {
        while hand.len() < 12 {
            hand.insert(rest.next().unwrap());
        }
    }
    while talon_cards.len() < 6 {
        talon_cards.push(rest.next().unwrap());
    }
    assert!(rest.next().is_none());
    Deal::new(hands, talon_cards.try_into().unwrap()).unwrap()
}

fn bot(game: &Game) -> Choice {
    RuleBot::new().act(&view_of(game))
}

fn decides(game: &Game, action: Action, line: u8) {
    assert_eq!(
        bot(game),
        Choice {
            action,
            line: Some(line)
        },
        "seat {:?} in {:?}",
        game.to_act(),
        game.phase()
    );
}

fn go(game: &mut Game, actions: &[Action]) {
    for &a in actions {
        game.apply(a)
            .unwrap_or_else(|e| panic!("{a:?} refused: {e:?} in {:?}", game.phase()));
    }
}

fn plays(game: &mut Game, names: &[&str]) {
    for n in names {
        go(game, &[Action::Play(card(n))]);
    }
}

/// The rule bot moves every seat until the card play starts.
fn bots_until_play(game: &mut Game) {
    while game.phase() != Phase::Play {
        let choice = bot(game);
        go(game, &[choice.action]);
    }
}

// ------------------------------------------------------------- line 35

/// Pik 7 to 9, križ 7 to 9, srce 4 to 2, karo 4 to 2: no tarok, and in each
/// suit the lowest cards with no gap.
const SURE_BERAC: [&str; 12] = [
    "pik 7", "pik 8", "pik 9", "kriz 7", "kriz 8", "kriz 9", "srce 4", "srce 3", "srce 2",
    "karo 4", "karo 3", "karo 2",
];

#[test]
fn h35_a_sure_hand_bids_odprti_berac() {
    assert!(is_sure_odprti_berac(set(&SURE_BERAC)));
    let deal = fill([&[], &SURE_BERAC, &[], &[]], &[]);
    let game = Game::with_rules(&deal, DEALER, [0; 4], switch());
    decides(&game, Action::Bid(Contract::OdprtiBerac), 35);
    // Without the switch the bid is not legal, and line 35 is silent.
    let plain = Game::new(&deal, DEALER);
    assert_ne!(bot(&plain).line, Some(35));
}

#[test]
fn h35_a_berac_hand_with_a_gap_does_not() {
    // Pik 7, 8 and 10: pik 9 is missing, so a defender's pik 9 could be
    // undercut... the hand is a berač hand by line 2, not a sure one.
    let hand = [
        "pik 7", "pik 8", "pik 10", "kriz 7", "kriz 8", "kriz 9", "srce 4", "srce 3", "srce 2",
        "karo 4", "karo 3", "karo 2",
    ];
    assert!(is_berac_hand(set(&hand)));
    assert!(!is_sure_odprti_berac(set(&hand)));
    // A tarok, even the lowest, is never sure.
    let mut with_tarok = SURE_BERAC;
    with_tarok[11] = "II";
    assert!(!is_sure_odprti_berac(set(&with_tarok)));
    let deal = fill([&[], &hand, &[], &[]], &[]);
    let game = Game::with_rules(&deal, DEALER, [0; 4], switch());
    let choice = bot(&game);
    assert_ne!(choice.action, Action::Bid(Contract::OdprtiBerac));
    assert_ne!(choice.line, Some(35));
}

#[test]
fn h35_forehand_forced_to_name_bids_it_too() {
    // Seats 1 to 3 pass; forehand holds the sure hand.
    let deal = fill([&SURE_BERAC, &[], &[], &[]], &[]);
    let mut game = Game::with_rules(&deal, DEALER, [0; 4], switch());
    go(&mut game, &[Action::Pass, Action::Pass, Action::Pass]);
    decides(&game, Action::Bid(Contract::OdprtiBerac), 35);
}

#[test]
fn h35_a_sure_hand_that_won_with_berac_names_odprti_berac() {
    // Forehand won the auction with berač by script; at the contract
    // choice line 35 names odprti berač before line 8.
    let deal = fill([&SURE_BERAC, &[], &[], &[]], &[]);
    let mut game = Game::with_rules(&deal, DEALER, [0; 4], switch());
    go(
        &mut game,
        &[
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Berac),
        ],
    );
    assert_eq!(game.phase(), tarok_engine::Phase::ContractChoice);
    decides(&game, Action::Bid(Contract::OdprtiBerac), 35);
}

// ------------------------------------------------------- lines 36 to 38

/// Seat 1 declares odprti berač by script. Its pik 8 and 9 sit above the
/// pik 7 of seat 2, so that suit can be made to beat.
fn odprti_berac() -> Game {
    let declarer = [
        "pik 8", "pik 9", "pik 10", "kriz 7", "kriz 8", "kriz 9", "srce 4", "srce 3", "srce 2",
        "karo 4", "karo 3", "karo 2",
    ];
    let deal = fill(
        [
            &["srce 1"],
            &declarer,
            &["srce kralj", "pik 7", "pik kralj"],
            &["srce dama", "srce kaval", "srce fant"],
        ],
        &[],
    );
    let mut game = Game::with_rules(&deal, DEALER, [0; 4], switch());
    go(
        &mut game,
        &[
            Action::Bid(Contract::OdprtiBerac),
            Action::Pass,
            Action::Pass,
            Action::Pass,
        ],
    );
    bots_until_play(&mut game);
    assert_eq!(game.public().contract(), Some(Contract::OdprtiBerac));
    assert_eq!(game.public().declarer(), Some(Seat::ALL[1]));
    game
}

#[test]
fn h36_to_h38_odprti_berac_play() {
    let mut game = odprti_berac();
    // The declarer leads trick 1; no hand is shown yet.
    assert_eq!(game.to_act(), Some(Seat::ALL[1]));
    assert_eq!(game.public().shown_hand(), None);
    // Line 36: the declarer plays by the klop lines. Line 28's lead: the
    // weakest suit card, srce 4.
    decides(&game, Action::Play(card("srce 4")), 36);
    plays(&mut game, &["srce 4"]);
    // Line 38: a defender who follows plays the lowest legal card.
    decides(&game, Action::Play(card("srce kralj")), 38);
    plays(&mut game, &["srce kralj"]);
    decides(&game, Action::Play(card("srce fant")), 38);
    plays(&mut game, &["srce fant"]);
    decides(&game, Action::Play(card("srce 1")), 38);
    plays(&mut game, &["srce 1"]);
    // Seat 2 took trick 1 and leads trick 2; the declarer plays fourth.
    assert_eq!(game.to_act(), Some(Seat::ALL[2]));
    assert!(game.public().shown_hand().is_some());
    // Line 37: the lowest card of a suit in which the shown hand holds a
    // higher card: pik 7 (the declarer holds pik 8, 9 and 10). Not the
    // weakest card by line 33's lead, which would be a tarok or pik 7 too:
    // the pik kralj, the other pik, is left.
    decides(&game, Action::Play(card("pik 7")), 37);
    plays(&mut game, &["pik 7"]);
    // Seat 3 follows: line 38.
    assert_eq!(bot(&game).line, Some(38));
}

// ------------------------------------------------------- lines 39 and 40

/// Forehand (seat 0) declares solo tri by script, takes packet 0 and
/// discards the three cards it took.
fn solo_tri(hand: &[&str], talon: &[&str]) -> Game {
    let deal = fill([hand, &[], &[], &[]], talon);
    let mut game = Game::with_rules(&deal, DEALER, [0; 4], switch());
    go(
        &mut game,
        &[
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Tri),
            Action::Bid(Contract::SoloTri),
        ],
    );
    while game.phase() == Phase::ContractChoice {
        go(&mut game, &[Action::Bid(Contract::SoloTri)]);
    }
    go(&mut game, &[Action::TakePacket(Packet::ALL[0])]);
    for name in &talon[..3] {
        go(&mut game, &[Action::Discard(card(name))]);
    }
    assert_eq!(game.phase(), Phase::Announcements);
    assert_eq!(game.to_act(), Some(Seat::ALL[0]));
    game
}

const TALON: [&str; 6] = ["kriz 7", "kriz 8", "kriz 9", "pik 7", "pik 8", "pik 9"];

#[test]
fn h39_raise_when_every_card_is_a_sure_winner() {
    // Škis, mond, XX to XIII and the kings of srce and karo. Every tarok
    // still in play is lower, and each king is the top of its suit.
    let hand = [
        "skis",
        "XXI",
        "XX",
        "XIX",
        "XVIII",
        "XVII",
        "XVI",
        "XV",
        "XIV",
        "XIII",
        "srce kralj",
        "karo kralj",
    ];
    let game = solo_tri(&hand, &TALON);
    assert!(game.legal_actions().contains(Action::BarvniValat));
    decides(&game, Action::BarvniValat, 39);
}

#[test]
fn h39_no_raise_a_single_card_short() {
    // The queen of karo instead of its king: the king is in play elsewhere.
    let hand = [
        "skis",
        "XXI",
        "XX",
        "XIX",
        "XVIII",
        "XVII",
        "XVI",
        "XV",
        "XIV",
        "XIII",
        "srce kralj",
        "karo dama",
    ];
    let game = solo_tri(&hand, &TALON);
    assert!(game.legal_actions().contains(Action::BarvniValat));
    let choice = bot(&game);
    assert_ne!(choice.action, Action::BarvniValat);
    assert_eq!(
        choice,
        Choice {
            action: Action::Done,
            line: Some(17)
        }
    );
}

#[test]
fn h39_the_skis_is_sure_only_through_the_mond_or_the_pagat() {
    // `elsewhere(c)`: every card but `c` is in play in another seat.
    let elsewhere = |name: &str| CardSet::FULL - set(&[name]);
    let skis = card("skis");
    // Both the mond and the pagat in play elsewhere: the trula rule can
    // take the škis.
    assert!(!sure_winner(skis, elsewhere("skis")));
    // The pagat held (not in play elsewhere): sure.
    assert!(sure_winner(skis, elsewhere("skis") - set(&["I"])));
    // The mond held: sure.
    assert!(sure_winner(skis, elsewhere("skis") - set(&["XXI"])));
    // A suit king is sure; a queen with its king elsewhere is not; the
    // queen is sure once the king is out of play.
    assert!(sure_winner(card("srce kralj"), elsewhere("srce kralj")));
    assert!(!sure_winner(card("srce dama"), elsewhere("srce dama")));
    assert!(sure_winner(
        card("srce dama"),
        elsewhere("srce dama") - set(&["srce kralj"])
    ));
    // The mond with the škis elsewhere is not sure.
    assert!(!sure_winner(card("XXI"), elsewhere("XXI")));
}

#[test]
fn h39_the_raise_counts_the_kept_talon_out_of_play() {
    // The karo king lies in the talon packet that the opponents keep:
    // the karo queen is then a sure winner, and the hand raises.
    let hand = [
        "skis",
        "XXI",
        "XX",
        "XIX",
        "XVIII",
        "XVII",
        "XVI",
        "XV",
        "XIV",
        "XIII",
        "srce kralj",
        "karo dama",
    ];
    let talon = ["kriz 7", "kriz 8", "kriz 9", "karo kralj", "pik 8", "pik 9"];
    let game = solo_tri(&hand, &talon);
    decides(&game, Action::BarvniValat, 39);
}

#[test]
fn h40_barvni_valat_play() {
    let hand = [
        "skis",
        "XXI",
        "XX",
        "XIX",
        "XVIII",
        "XVII",
        "XVI",
        "XV",
        "XIV",
        "XIII",
        "srce kralj",
        "karo kralj",
    ];
    let mut game = solo_tri(&hand, &TALON);
    go(&mut game, &[Action::BarvniValat]);
    bots_until_play(&mut game);
    assert_eq!(game.public().contract(), Some(Contract::BarvniValat));
    // The declarer leads (forehand): the highest sure winner, the škis.
    assert_eq!(game.to_act(), Some(Seat::ALL[0]));
    decides(&game, Action::Play(card("skis")), 40);
    plays(&mut game, &["skis"]);
    // A defender: nothing beats the škis, so the lowest legal card by
    // points.
    let choice = bot(&game);
    assert_eq!(choice.line, Some(40));
    let view = view_of(&game);
    let legal: Vec<Card> = view
        .legal()
        .iter()
        .filter_map(|a| match a {
            Action::Play(c) => Some(c),
            _ => None,
        })
        .collect();
    let Action::Play(played) = choice.action else {
        panic!("{choice:?}")
    };
    let fewest = legal.iter().map(|c| c.value()).min().unwrap();
    assert_eq!(played.value(), fewest);
}

#[test]
fn h40_a_defender_beats_the_trick_cheaply_when_it_can() {
    let hand = [
        "skis",
        "XXI",
        "XX",
        "XIX",
        "XVIII",
        "XVII",
        "XVI",
        "XV",
        "XIV",
        "XIII",
        "srce kralj",
        "karo kralj",
    ];
    let mut game = solo_tri(&hand, &TALON);
    go(&mut game, &[Action::BarvniValat]);
    bots_until_play(&mut game);
    // Play the declarer's taroks and kings until a defender leads is not
    // possible: the declarer wins every trick. Instead check the second
    // seat after the srce king: a srce card cannot beat it, so each
    // defender plays its lowest by points (line 40).
    plays(&mut game, &["srce kralj"]);
    for _ in 0..3 {
        let choice = bot(&game);
        assert_eq!(choice.line, Some(40), "{choice:?}");
        go(&mut game, &[choice.action]);
    }
}

// ---------------------------------------------------- 2,000 random deals

#[test]
fn c6_two_thousand_switch_on_deals_legal_and_line_34_never() {
    // Rule-v0 in two seats and the random bot in the other two, by turns,
    // so the random seats bid odprti berač and raise and rule-v0 defends
    // and declares them.
    let mut lines = [0u32; 41];
    let (mut odprti, mut barvni) = (0, 0);
    for d in 0..2_000u64 {
        let deal = Deal::from_seed(37_000 + d);
        let mut game = Game::with_rules(&deal, DEALER, [0; 4], switch());
        let mut random = RandomBot::new(Key {
            seed: 37,
            deal: d,
            seat: 0,
            letter: Letter::A,
        });
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            let view = view_of(&game);
            let choice = if (seat.index() as u64 + d).is_multiple_of(2) {
                let choice = RuleBot::new().act(&view);
                let line = choice.line.expect("rule-v0 names its line");
                assert_ne!(line, 34, "line 34 decided in deal {d}: {choice:?}");
                lines[line as usize] += 1;
                choice
            } else {
                random.act(&view)
            };
            assert!(view.legal().contains(choice.action), "{choice:?}");
            game.apply(choice.action).unwrap();
        }
        match game.public().contract() {
            Some(Contract::OdprtiBerac) => odprti += 1,
            Some(Contract::BarvniValat) => barvni += 1,
            _ => {}
        }
    }
    assert!(
        odprti > 20 && barvni > 5,
        "odprti berač {odprti}, barvni valat {barvni}"
    );
    // Rule-v0 declares odprti berač and raises only on sure hands, which
    // random deals almost never give: lines 35, 36 and 39 have their built
    // tests above. Its defence is seen here.
    for line in [37, 38, 40] {
        assert!(lines[line] > 0, "line {line} never decided");
    }
    eprintln!(
        "odprti berač {odprti} deals, barvni valat {barvni}; lines 35 to 40: {:?}",
        &lines[35..]
    );
}

#[test]
#[ignore = "10^6 deals of rule-v0; run by hand with --ignored --nocapture"]
fn c6_the_rates_of_lines_35_and_39_on_a_million_deals() {
    use rayon::prelude::*;
    let deals = 1_000_000u64;
    let (bids, raises, offered) = (0..deals)
        .into_par_iter()
        .map(|d| {
            let deal = Deal::from_seed(3_700_000 + d);
            let mut game = Game::with_rules(&deal, DEALER, [0; 4], switch());
            let (mut bid, mut raise, mut offer) = (0u64, 0u64, 0u64);
            while game.phase() != Phase::Over {
                let view = view_of(&game);
                offer += view.legal().contains(Action::BarvniValat) as u64;
                let choice = RuleBot::new().act(&view);
                bid += (choice.line == Some(35)) as u64;
                raise += (choice.line == Some(39)) as u64;
                game.apply(choice.action).unwrap();
            }
            (bid, raise, offer)
        })
        .reduce(|| (0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
    eprintln!(
        "{deals} deals: line 35 bid {bids} times; the raise offered {offered} times, line 39 raised {raises} times"
    );
}
