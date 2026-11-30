//! Spec 011, criteria 11 and 12: one test per line of the rule bot v0,
//! each in a built position worked out by hand. The dealer is seat 3, so
//! seat 0 is forehand; the auction is spoken by seats 1, 2, 3, 0.

mod common;

use common::{card, set, view_of};
use tarok_bots::rule_v0::{ceiling, is_berac_hand, strength};
use tarok_bots::{Bot, Choice, RuleBot};
use tarok_engine::{
    Action, Bonus, Card, CardSet, Contract, Deal, Game, Packet, Phase, Seat, Suit, Target,
};

const DEALER: Seat = Seat::ALL[3];

fn cards(names: &[&str]) -> Vec<Card> {
    names.iter().map(|n| card(n)).collect()
}

/// A deal with the cards given; the rest go, in card order, to the seats
/// with fewer than 12 cards and then to the talon.
fn fill(given: [&[&str]; 4], talon: &[&str]) -> Deal {
    let mut hands = given.map(set);
    let mut talon_cards = cards(talon);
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

fn exact(hands: [&[&str]; 4], talon: &[&str]) -> Deal {
    for h in hands {
        assert_eq!(h.len(), 12, "{h:?}");
    }
    assert_eq!(talon.len(), 6);
    fill(hands, talon)
}

fn bot(game: &Game) -> Choice {
    RuleBot::new().act(&view_of(game))
}

fn decides(game: &Game, action: Action, line: u8) {
    let choice = bot(game);
    assert_eq!(
        choice,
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

fn done_until_play(game: &mut Game) {
    while game.phase() == Phase::Announcements {
        go(game, &[Action::Done]);
    }
}

/// Seats 1, 2 and 3 pass; forehand (seat 0) must name a contract and names
/// tri; then names `contract`.
fn forehand_declares(deal: &Deal, contract: Contract) -> Game {
    let mut game = Game::new(deal, DEALER);
    go(
        &mut game,
        &[
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Tri),
            Action::Bid(contract),
        ],
    );
    game
}

/// The talon exchange by script: king (if any), packet, discards.
fn exchange(game: &mut Game, king: Option<Suit>, packet: usize, discards: &[&str]) {
    if let Some(suit) = king {
        go(game, &[Action::CallKing(suit)]);
    }
    go(game, &[Action::TakePacket(Packet::ALL[packet])]);
    for d in discards {
        go(game, &[Action::Discard(card(d))]);
    }
}

// ------------------------------------------------------------- measures

#[test]
fn h01_strength_of_a_hand() {
    // Taroks: škis 1 + 3, XXI 2, XX 2, XV 2, XIV 1, I 1 = 12. A king 3, a
    // queen 1. Six taroks: srce and pik are singletons, +1 each. S = 18.
    let hand = set(&[
        "skis",
        "XXI",
        "XX",
        "XV",
        "XIV",
        "I",
        "srce kralj",
        "pik dama",
        "karo 1",
        "karo 2",
        "kriz 7",
        "kriz 8",
    ]);
    assert_eq!(strength(hand), 18);
    // Four taroks: no bonus for voids. 4 + 2 + 2 + 2 + 3 = 13.
    let hand = set(&[
        "skis",
        "XXI",
        "XX",
        "XIX",
        "srce kralj",
        "srce 1",
        "srce 2",
        "karo 1",
        "karo 2",
        "pik 7",
        "pik 8",
        "kriz 7",
    ]);
    assert_eq!(strength(hand), 13);
    assert_eq!(ceiling(hand), Some(Contract::Tri));
    // Five taroks and two voids: 5 + 2 x 2 = 9, no king.
    let hand = set(&[
        "II", "III", "IV", "V", "VI", "pik 7", "pik 8", "pik 9", "pik 10", "kriz 7", "kriz 8",
        "kriz 9",
    ]);
    assert_eq!(strength(hand), 9);
}

#[test]
fn h02_berac_hand() {
    let base = [
        "III",
        "srce 1",
        "srce 2",
        "srce 3",
        "karo 1",
        "karo 2",
        "karo 3",
        "pik 7",
        "pik 8",
        "pik 9",
        "kriz 7",
        "kriz fant",
    ];
    assert!(is_berac_hand(set(&base)));
    assert_eq!(ceiling(set(&base)), Some(Contract::Berac));
    let with = |from: &str, to: &str| {
        let mut h = base.to_vec();
        let at = h.iter().position(|c| *c == from).unwrap();
        h[at] = to;
        set(&h)
    };
    assert!(!is_berac_hand(with("srce 1", "II")), "two taroks");
    assert!(!is_berac_hand(with("III", "VI")), "tarok above V");
    assert!(!is_berac_hand(with("III", "I")), "the pagat");
    assert!(!is_berac_hand(with("srce 1", "srce dama")), "a queen");
    assert!(!is_berac_hand(with("srce 1", "srce kralj")), "a king");
    assert!(
        !is_berac_hand(with("srce 1", "srce kaval")),
        "a cavalier and a jack"
    );
    assert!(is_berac_hand(with("III", "srce 4")), "no tarok");
}

// -------------------------------------------------------------- bidding

/// Deal B (berač): seat 1 S = 2, seat 0 S = 16.
fn deal_b() -> Deal {
    exact(
        [
            &[
                "srce kaval",
                "srce fant",
                "srce 2",
                "karo dama",
                "karo kaval",
                "karo fant",
                "karo kralj",
                "XIII",
                "XIV",
                "XV",
                "XVI",
                "XVII",
            ],
            &[
                "srce 4", "karo 1", "pik 7", "pik 8", "kriz 7", "kriz 8", "II", "pik 9", "kriz 9",
                "pik 10", "kriz 10", "III",
            ],
            &[
                "srce kralj",
                "srce 1",
                "karo 3",
                "pik kralj",
                "pik dama",
                "kriz kralj",
                "kriz dama",
                "IV",
                "V",
                "VI",
                "VII",
                "VIII",
            ],
            &[
                "srce dama",
                "srce 3",
                "karo 2",
                "karo 4",
                "pik kaval",
                "pik fant",
                "kriz kaval",
                "kriz fant",
                "IX",
                "X",
                "XI",
                "XII",
            ],
        ],
        &["XVIII", "XIX", "XX", "XXI", "skis", "I"],
    )
}

/// Deal F (following): seat 0 S = 9, seat 1 S = 22.
fn deal_f() -> Deal {
    exact(
        [
            &[
                "srce kralj",
                "srce 4",
                "srce 2",
                "karo kralj",
                "karo 1",
                "pik 7",
                "pik 8",
                "kriz 7",
                "kriz 8",
                "II",
                "III",
                "IV",
            ],
            &[
                "skis",
                "XXI",
                "karo 4",
                "karo 3",
                "pik kralj",
                "pik 10",
                "kriz kralj",
                "kriz 10",
                "XX",
                "XIX",
                "XVIII",
                "XVII",
            ],
            &[
                "srce dama",
                "srce kaval",
                "srce 1",
                "karo dama",
                "karo 2",
                "pik dama",
                "pik 9",
                "kriz dama",
                "kriz 9",
                "XVI",
                "XV",
                "X",
            ],
            &[
                "srce fant",
                "srce 3",
                "karo fant",
                "karo kaval",
                "pik fant",
                "pik kaval",
                "kriz fant",
                "kriz kaval",
                "XIV",
                "XIII",
                "XII",
                "XI",
            ],
        ],
        &["I", "V", "VI", "VII", "VIII", "IX"],
    )
}

#[test]
fn h03_no_ceiling_pass() {
    // Seat 1 speaks first with S = 2 and no berač hand.
    let game = Game::new(&deal_b(), DEALER);
    decides(&game, Action::Pass, 3);
}

const TRI_HAND: [&str; 12] = [
    "skis",
    "XXI",
    "XX",
    "XIX",
    "srce kralj",
    "srce 1",
    "srce 2",
    "karo 1",
    "karo 2",
    "pik 7",
    "pik 8",
    "kriz 7",
];

#[test]
fn h04_valat_is_never_bid() {
    // Seat 1 bids solo brez; seat 2 (ceiling tri) could only bid valat.
    let mut game = Game::new(&fill([&[], &[], &TRI_HAND, &[]], &[]), DEALER);
    go(&mut game, &[Action::Bid(Contract::SoloBrez)]);
    decides(&game, Action::Pass, 4);
}

#[test]
fn h05_forced_forehand_names_klop_or_tri() {
    // Deal F: seat 0 has no ceiling (S = 9): klop.
    let mut game = Game::new(&deal_f(), DEALER);
    go(&mut game, &[Action::Pass, Action::Pass, Action::Pass]);
    decides(&game, Action::Bid(Contract::Klop), 5);
    // Deal B: seat 0 has the ceiling dve (S = 16): tri.
    let mut game = Game::new(&deal_b(), DEALER);
    go(&mut game, &[Action::Pass, Action::Pass, Action::Pass]);
    decides(&game, Action::Bid(Contract::Tri), 5);
}

#[test]
fn h06_bid_the_lowest_legal_contract_up_to_the_ceiling() {
    // Deal F: seat 1 (ceiling solo tri) opens with dve, the lowest it may.
    let game = Game::new(&deal_f(), DEALER);
    assert_eq!(
        ceiling(deal_f().hand(Seat::ALL[1])),
        Some(Contract::SoloTri)
    );
    decides(&game, Action::Bid(Contract::Dve), 6);
}

#[test]
fn h07_pass_above_the_ceiling() {
    // Seat 1 has the ceiling tri; it may open with dve only.
    let game = Game::new(&fill([&[], &TRI_HAND, &[], &[]], &[]), DEALER);
    decides(&game, Action::Pass, 7);
}

#[test]
fn h08_name_the_ceiling_or_the_winning_bid() {
    // Deal B: seat 0 (ceiling dve) won with tri and names dve.
    let mut game = Game::new(&deal_b(), DEALER);
    go(
        &mut game,
        &[
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Tri),
        ],
    );
    decides(&game, Action::Bid(Contract::Dve), 8);
    // Deal F: seat 0 has no ceiling and names the winning bid.
    let mut game = Game::new(&deal_f(), DEALER);
    go(
        &mut game,
        &[
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Tri),
        ],
    );
    decides(&game, Action::Bid(Contract::Tri), 8);
}

// ------------------------------------------------------ king and talon

#[test]
fn h09_all_four_kings_call_the_shortest_suit() {
    let hand = [
        "srce kralj",
        "srce 1",
        "srce 2",
        "karo kralj",
        "karo 1",
        "pik kralj",
        "pik 7",
        "pik 8",
        "kriz kralj",
        "kriz 7",
        "kriz 8",
        "kriz 9",
    ];
    let game = forehand_declares(&fill([&hand, &[], &[], &[]], &[]), Contract::Tri);
    decides(&game, Action::CallKing(Suit::Karo), 9);
}

#[test]
fn h10_call_the_longest_suit_without_its_king() {
    // Karo and pik both have three cards; karo has more points (6 to 5).
    let hand = [
        "srce kralj",
        "srce 1",
        "srce 2",
        "srce 3",
        "karo dama",
        "karo 1",
        "karo 2",
        "pik kaval",
        "pik 7",
        "pik 8",
        "kriz 7",
        "II",
    ];
    let game = forehand_declares(&fill([&hand, &[], &[], &[]], &[]), Contract::Tri);
    decides(&game, Action::CallKing(Suit::Karo), 10);
}

#[test]
fn h11_take_the_packet_of_the_highest_value() {
    // Packet 0: 1 + 1 + 5 + 3 for the called king = 10. Packet 1: three
    // taroks, 3 x (1 + 2) = 9. Without the king's 3 packet 1 would win.
    let deal = fill(
        [&[], &[], &[], &[]],
        &["karo 3", "karo 4", "kriz kralj", "VI", "VII", "VIII"],
    );
    let mut game = forehand_declares(&deal, Contract::Tri);
    go(&mut game, &[Action::CallKing(Suit::Kriz)]);
    decides(&game, Action::TakePacket(Packet::ALL[0]), 11);
}

#[test]
fn h12_discard_from_the_shortest_suit_not_the_called_one() {
    let hand = [
        "skis",
        "XXI",
        "XX",
        "XIX",
        "XVIII",
        "I",
        "srce kralj",
        "srce 1",
        "karo dama",
        "karo 1",
        "pik 8",
        "kriz 7",
    ];
    let deal = fill(
        [&hand, &[], &[], &[]],
        &["II", "III", "IV", "VI", "VII", "pik 7"],
    );
    let mut game = forehand_declares(&deal, Contract::Tri);
    go(
        &mut game,
        &[
            Action::CallKing(Suit::Kriz),
            Action::TakePacket(Packet::ALL[1]),
        ],
    );
    // Srce and kriz have one card each to discard; kriz is called.
    decides(&game, Action::Discard(card("srce 1")), 12);
    go(&mut game, &[Action::Discard(card("srce 1"))]);
    // Karo (5 points) and pik (2 points) have two each: karo, its queen.
    decides(&game, Action::Discard(card("karo dama")), 12);
}

#[test]
fn h13_only_taroks_discard_the_weakest() {
    let hand = [
        "srce kralj",
        "karo kralj",
        "pik kralj",
        "kriz kralj",
        "I",
        "XXI",
        "skis",
        "X",
        "XI",
        "XII",
        "XIII",
        "II",
    ];
    let deal = fill(
        [&hand, &[], &[], &[]],
        &["VI", "VII", "VIII", "III", "IV", "V"],
    );
    let mut game = forehand_declares(&deal, Contract::Tri);
    go(
        &mut game,
        &[
            Action::CallKing(Suit::Srce),
            Action::TakePacket(Packet::ALL[1]),
        ],
    );
    decides(&game, Action::Discard(card("II")), 13);
}

// -------------------------------------------------------- announcements

fn to_round(hand: &[&str], others: [&[&str]; 3], king: Suit) -> Game {
    let deal = fill(
        [hand, others[0], others[1], others[2]],
        &["VI", "VII", "VIII", "IX", "X", "XI"],
    );
    let mut game = forehand_declares(&deal, Contract::Tri);
    exchange(&mut game, Some(king), 0, &["VI", "VII", "VIII"]);
    assert_eq!(game.phase(), Phase::Announcements);
    game
}

#[test]
fn h14_announce_trula() {
    let hand = [
        "I", "XXI", "skis", "II", "III", "srce 1", "srce 2", "karo 1", "karo 2", "pik 7", "pik 8",
        "kriz 7",
    ];
    let game = to_round(&hand, [&[], &[], &[]], Suit::Kriz);
    decides(&game, Action::Announce(Bonus::Trula), 14);
}

#[test]
fn h15_announce_kralji() {
    let hand = [
        "srce kralj",
        "karo kralj",
        "pik kralj",
        "kriz kralj",
        "srce 1",
        "karo 1",
        "pik 7",
        "kriz 7",
        "II",
        "III",
        "IV",
        "V",
    ];
    let game = to_round(&hand, [&[], &[], &[]], Suit::Kriz);
    decides(&game, Action::Announce(Bonus::Kralji), 15);
}

const PLAIN: [&str; 12] = [
    "srce 4", "srce 3", "karo 4", "karo 3", "pik 7", "pik 8", "kriz 7", "kriz 8", "II", "III",
    "IV", "V",
];

#[test]
fn h16_kontra_on_a_valat_of_the_other_side() {
    // The declarer (seat 0) announces valat; seat 1 holds no king and knows
    // it is an opponent.
    let mut game = to_round(&[], [&PLAIN, &[], &["kriz kralj"]], Suit::Kriz);
    // The speaker keeps the turn after an announcement; "done" passes it.
    go(&mut game, &[Action::Announce(Bonus::Valat), Action::Done]);
    assert_eq!(game.to_act(), Some(Seat::ALL[1]));
    decides(&game, Action::Kontra(Target::Valat), 16);
}

#[test]
fn h17_otherwise_done() {
    let mut game = to_round(&[], [&PLAIN, &[], &["kriz kralj"]], Suit::Kriz);
    go(&mut game, &[Action::Done]);
    decides(&game, Action::Done, 17);
}

#[test]
fn h18_kontra_on_the_game_of_a_valat_contract_only() {
    // Deal B: seat 1 bids and plays valat; seat 2 says kontra on the game.
    let mut game = Game::new(&deal_b(), DEALER);
    go(
        &mut game,
        &[
            Action::Bid(Contract::Valat),
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Valat),
        ],
    );
    assert_eq!(game.phase(), Phase::Announcements);
    go(&mut game, &[Action::Done]);
    decides(&game, Action::Kontra(Target::Game), 18);
    // In berač: "done".
    let mut game = berac();
    go(&mut game, &[Action::Done]);
    assert_eq!(game.phase(), Phase::Announcements);
    decides(&game, Action::Done, 18);
}

// ------------------------------------------------ normal play: leading

/// Seat 0 plays solo tri on `deal` with packet 1 taken and put down.
fn solo_tri(deal: &Deal) -> Game {
    let mut game = forehand_declares(deal, Contract::SoloTri);
    exchange(&mut game, None, 1, &["VII", "VIII", "IX"]);
    done_until_play(&mut game);
    assert_eq!(game.to_act(), Some(Seat::ALL[0]));
    game
}

#[test]
fn h19_declarer_side_leads_the_top_tarok() {
    // Seat 0 holds five taroks with the škis.
    let deal = exact(
        [
            &[
                "srce kralj",
                "srce 4",
                "srce 2",
                "karo kralj",
                "karo 1",
                "kriz 7",
                "kriz 8",
                "skis",
                "XXI",
                "XX",
                "XIX",
                "XVIII",
            ],
            &[
                "II",
                "III",
                "IV",
                "pik 7",
                "pik 8",
                "karo 4",
                "karo 3",
                "pik kralj",
                "pik 10",
                "kriz kralj",
                "kriz 10",
                "XVII",
            ],
            &[
                "srce dama",
                "srce kaval",
                "srce 1",
                "karo dama",
                "karo 2",
                "pik dama",
                "pik 9",
                "kriz dama",
                "kriz 9",
                "XVI",
                "XV",
                "X",
            ],
            &[
                "srce fant",
                "srce 3",
                "karo fant",
                "karo kaval",
                "pik fant",
                "pik kaval",
                "kriz fant",
                "kriz kaval",
                "XIV",
                "XIII",
                "XII",
                "XI",
            ],
        ],
        &["I", "V", "VI", "VII", "VIII", "IX"],
    );
    decides(&solo_tri(&deal), Action::Play(Card::SKIS), 19);
}

#[test]
fn h20_lead_a_king_of_an_untouched_suit() {
    // Deal F: seat 0 has three taroks and the kings of srce and karo.
    decides(&solo_tri(&deal_f()), Action::Play(card("srce kralj")), 20);
}

/// Deal F with seat 0's kings swapped for seat 3's jacks.
fn deal_g() -> Deal {
    exact(
        [
            &[
                "srce fant",
                "srce 4",
                "srce 2",
                "karo fant",
                "karo 1",
                "pik 7",
                "pik 8",
                "kriz 7",
                "kriz 8",
                "II",
                "III",
                "IV",
            ],
            &[
                "skis",
                "XXI",
                "karo 4",
                "karo 3",
                "pik kralj",
                "pik 10",
                "kriz kralj",
                "kriz 10",
                "XX",
                "XIX",
                "XVIII",
                "XVII",
            ],
            &[
                "srce dama",
                "srce kaval",
                "srce 1",
                "karo dama",
                "karo 2",
                "pik dama",
                "pik 9",
                "kriz dama",
                "kriz 9",
                "XVI",
                "XV",
                "X",
            ],
            &[
                "srce kralj",
                "srce 3",
                "karo kralj",
                "karo kaval",
                "pik fant",
                "pik kaval",
                "kriz fant",
                "kriz kaval",
                "XIV",
                "XIII",
                "XII",
                "XI",
            ],
        ],
        &["I", "V", "VI", "VII", "VIII", "IX"],
    )
}

#[test]
fn h21_declarer_leads_the_called_suit() {
    // Tri, karo called; the karo king is with seat 3. The weakest karo of
    // seat 0 is the 1 (a pip, below the jack).
    let mut game = forehand_declares(&deal_g(), Contract::Tri);
    exchange(&mut game, Some(Suit::Karo), 1, &["VII", "VIII", "IX"]);
    done_until_play(&mut game);
    decides(&game, Action::Play(card("karo 1")), 21);
}

#[test]
fn h22_lead_the_cheapest_card_of_the_longest_suit() {
    // Solo tri, no king: srce is longest (fant, 4, 2); the 4 and the 2 have
    // one point each; the 4 is weaker.
    decides(&solo_tri(&deal_g()), Action::Play(card("srce 4")), 22);
}

// ---------------------------------------------- normal play: following

#[test]
fn h23_friend_wins_and_the_bot_plays_last() {
    let mut game = solo_tri(&deal_f());
    plays(&mut game, &["srce 4", "XVII", "srce 1"]);
    // Seat 3: srce fant (2 points) or srce 3 (1).
    decides(&game, Action::Play(card("srce fant")), 23);
}

#[test]
fn h24_friend_wins_with_the_top_tarok() {
    let mut game = solo_tri(&deal_f());
    plays(&mut game, &["srce 4", "skis"]);
    // Seat 2 has srce dama, kaval, 1: the queen.
    decides(&game, Action::Play(card("srce dama")), 24);
}

#[test]
fn h25_win_cheaply_when_playing_last() {
    let mut game = solo_tri(&deal_f());
    plays(&mut game, &["karo 1", "karo 4", "karo 2"]);
    // The declarer wins with karo 1; seat 3's jack and cavalier both win.
    decides(&game, Action::Play(card("karo fant")), 25);
}

#[test]
fn h26_win_with_a_sure_winner_or_the_strongest() {
    // Seat 1 is void in srce: its weakest tarok above every unseen tarok
    // (unseen: II to IV and X to XVI) is XVII.
    let mut game = solo_tri(&deal_f());
    plays(&mut game, &["srce 4"]);
    decides(&game, Action::Play(card("XVII")), 26);
    // Without the škis seat 1 has no sure winner; the mond does not count
    // while the škis is unseen, so the strongest other winner: XX.
    let deal = exact(
        [
            &[
                "srce kralj",
                "srce 4",
                "srce 2",
                "karo kralj",
                "karo 1",
                "pik 7",
                "pik 8",
                "kriz 7",
                "kriz 8",
                "II",
                "III",
                "IV",
            ],
            &[
                "XI",
                "XXI",
                "karo 4",
                "karo 3",
                "pik kralj",
                "pik 10",
                "kriz kralj",
                "kriz 10",
                "XX",
                "XIX",
                "XVIII",
                "XVII",
            ],
            &[
                "srce dama",
                "srce kaval",
                "srce 1",
                "karo dama",
                "karo 2",
                "pik dama",
                "pik 9",
                "kriz dama",
                "kriz 9",
                "XVI",
                "XV",
                "X",
            ],
            &[
                "srce fant",
                "srce 3",
                "karo fant",
                "karo kaval",
                "pik fant",
                "pik kaval",
                "kriz fant",
                "kriz kaval",
                "XIV",
                "XIII",
                "XII",
                "skis",
            ],
        ],
        &["I", "V", "VI", "VII", "VIII", "IX"],
    );
    let mut game = solo_tri(&deal);
    plays(&mut game, &["srce 4"]);
    decides(&game, Action::Play(card("XX")), 26);
}

#[test]
fn h27_otherwise_the_cheapest() {
    let mut game = solo_tri(&deal_f());
    plays(&mut game, &["karo kralj", "karo 4", "karo 2"]);
    // Nothing beats the king: karo fant (2 points) before the kaval (3).
    decides(&game, Action::Play(card("karo fant")), 27);
}

// ------------------------------------------------------------------ klop

fn deal_k() -> Deal {
    exact(
        [
            &[
                "srce 4",
                "srce kralj",
                "pik 7",
                "pik kralj",
                "karo 1",
                "kriz 7",
                "I",
                "II",
                "III",
                "IV",
                "V",
                "VI",
            ],
            &[
                "srce dama",
                "srce 2",
                "pik 8",
                "karo 2",
                "kriz 8",
                "VII",
                "VIII",
                "IX",
                "X",
                "XI",
                "XII",
                "XIII",
            ],
            &[
                "srce 1", "srce 3", "pik 9", "karo 3", "kriz 9", "XIV", "XV", "XVI", "XVII",
                "XVIII", "XIX", "XX",
            ],
            &[
                "srce fant",
                "srce kaval",
                "pik 10",
                "karo 4",
                "kriz 10",
                "XXI",
                "skis",
                "pik fant",
                "pik kaval",
                "karo fant",
                "karo kaval",
                "kriz fant",
            ],
        ],
        &[
            "pik dama",
            "karo dama",
            "karo kralj",
            "kriz kaval",
            "kriz dama",
            "kriz kralj",
        ],
    )
}

fn klop() -> Game {
    let mut game = Game::new(&deal_k(), DEALER);
    go(
        &mut game,
        &[
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Klop),
        ],
    );
    assert_eq!(game.phase(), Phase::Play);
    game
}

#[test]
fn h28_klop_lead_the_weakest_suit_card() {
    decides(&klop(), Action::Play(card("srce 4")), 28);
}

#[test]
fn h29_klop_unload_points_when_not_winning() {
    let mut game = klop();
    plays(&mut game, &["srce kralj"]);
    decides(&game, Action::Play(card("srce dama")), 29);
}

#[test]
fn h30_klop_last_and_must_win_take_the_fewest_points() {
    let mut game = klop();
    plays(&mut game, &["srce 4", "srce 2", "srce 1"]);
    decides(&game, Action::Play(card("srce fant")), 30);
}

#[test]
fn h31_klop_must_win_not_last_the_weakest() {
    let mut game = klop();
    plays(&mut game, &["srce 4"]);
    decides(&game, Action::Play(card("srce 2")), 31);
}

// ----------------------------------------------------------------- berač

/// Deal B: seat 1 bids and plays berač; the round is still open.
fn berac() -> Game {
    let mut game = Game::new(&deal_b(), DEALER);
    go(
        &mut game,
        &[
            Action::Bid(Contract::Berac),
            Action::Pass,
            Action::Pass,
            Action::Pass,
            Action::Bid(Contract::Berac),
        ],
    );
    game
}

fn berac_play() -> Game {
    let mut game = berac();
    done_until_play(&mut game);
    assert_eq!(game.to_act(), Some(Seat::ALL[1]));
    game
}

#[test]
fn h32_berac_declarer_plays_as_in_klop() {
    // Seat 1 leads its weakest suit card, as line 28 says.
    decides(&berac_play(), Action::Play(card("srce 4")), 32);
}

#[test]
fn h33_berac_opponents() {
    // The declarer led and wins now; seat 3 cannot beat karo 1: the
    // strongest of karo 2 and 4 that does not win, the 2.
    let mut game = berac_play();
    plays(&mut game, &["karo 1", "karo 3"]);
    decides(&game, Action::Play(card("karo 2")), 33);

    // Reading 9: the declarer played and seat 2 wins with the king; seat 3
    // plays its strongest legal card, the queen.
    let mut game = berac_play();
    plays(&mut game, &["srce 4", "srce kralj"]);
    decides(&game, Action::Play(card("srce dama")), 33);

    // Seat 2 won trick 1 and leads its weakest suit card, srce 1.
    let mut game = berac_play();
    plays(&mut game, &["srce 4", "srce kralj", "srce 3", "srce 2"]);
    assert_eq!(game.to_act(), Some(Seat::ALL[2]));
    decides(&game, Action::Play(card("srce 1")), 33);

    // Seat 3 follows before the declarer: the weakest legal card.
    plays(&mut game, &["pik dama"]);
    decides(&game, Action::Play(card("pik fant")), 33);
}

/// Criterion 12: every choice of the rule bot carries a line number. Here
/// over the decisions of all four seats in 300 deals; the 10,000 deals of
/// criterion 7 check it again.
#[test]
fn c12_every_choice_names_its_line() {
    for d in 0..300u64 {
        let deal = Deal::from_seed(12_011_000 + d);
        let mut game = Game::new(&deal, Seat::ALL[(d % 4) as usize]);
        while game.phase() != Phase::Over {
            let choice = bot(&game);
            assert!(
                choice.line.is_some_and(|l| (3..=34).contains(&l)),
                "{choice:?}"
            );
            game.apply(choice.action).unwrap();
        }
    }
}
