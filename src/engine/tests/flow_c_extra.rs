//! Spec 010, criteria 46 to 60: odprti berač and barvni valat behind one
//! switch (D165, D168), off by default.
//!
//! Written from the criteria before the code (D73). Seats as in the other
//! flow tests: A is forehand (seat 0), then B, C, D; D deals.
//!
//! The whole deals are written out here card by card. The expected entries
//! follow from the trick rules alone (criteria 50 and 58: flat values), so
//! the comments next to each deal say why the declarer wins or loses.

mod common;

use common::built::{S, karo, kriz, pik, srce};
use common::encoding::{block, card_bits, features, relative};
use common::flow::{A, B, C, D, act, finish, play_scripted, whole_deal};
use common::{court, tarok};
use tarok_engine::encode::{self, observe};
use tarok_engine::record::Record;
use tarok_engine::{
    Action, Card, CardSet, Contract, Deal, EventKind, Game, Phase, Rank, Rules, Seat, Suit, Target,
    trick,
};

const ON: Rules = Rules {
    extra_contracts: true,
    ..Rules::DEFAULT
};

fn on(deal: &Deal) -> Game {
    Game::with_rules(deal, D, [0; 4], ON)
}

fn legal(game: &Game) -> Vec<Action> {
    game.legal_actions().iter().collect()
}

fn t(number: u8) -> Card {
    tarok(number)
}

fn kralj(suit: Suit) -> Card {
    court(suit, Rank::Kralj)
}
fn dama(suit: Suit) -> Card {
    court(suit, Rank::Dama)
}
fn kaval(suit: Suit) -> Card {
    court(suit, Rank::Kaval)
}
fn fant(suit: Suit) -> Card {
    court(suit, Rank::Fant)
}

/// The eight srce cards.
fn all_srce() -> Vec<Card> {
    use Suit::Srce;
    vec![
        kralj(Srce),
        dama(Srce),
        kaval(Srce),
        fant(Srce),
        srce(1),
        srce(2),
        srce(3),
        srce(4),
    ]
}

fn cards(groups: &[&[Card]]) -> Vec<Card> {
    groups
        .iter()
        .flat_map(|group| group.iter().copied())
        .collect()
}

/// A small random number source, so the random deals need no crate.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// A random deal under `rules`, each legal action equally likely, except
/// that a pass is taken half the time in the bidding so that the low
/// contracts come up too. `before` sees the game before each action.
fn random_deal(seed: u64, rules: Rules, mut before: impl FnMut(&Game)) -> Game {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let dealer = Seat::ALL[(seed % 4) as usize];
    let mut game = Game::with_rules(&Deal::from_seed(seed), dealer, [0; 4], rules);
    let mut steps = 0;
    while game.phase() != Phase::Over {
        steps += 1;
        assert!(steps < 400, "seed {seed}: the deal does not end");
        before(&game);
        let legal = game.legal_actions();
        let roll = rng.next();
        let action = if game.phase() == Phase::Bidding
            && roll.is_multiple_of(2)
            && legal.contains(Action::Pass)
        {
            Action::Pass
        } else {
            legal
                .nth(((roll >> 8) % u64::from(legal.len())) as u32)
                .expect("in range")
        };
        game.apply(action).expect("a legal action is accepted");
    }
    game
}

// --- Criterion 46: one switch, off by default -------------------------------

#[test]
fn c46_the_switch_is_off_by_default() {
    assert_eq!(Rules::default(), Rules::DEFAULT);
    const { assert!(!Rules::DEFAULT.extra_contracts) };
    let game = Game::from_seed(1, D);
    assert_eq!(game.public().rules(), Rules::DEFAULT);
    // The environment's games and every earlier test use the Default
    // rules: the golden record and the earlier suites guard that their
    // behaviour is unchanged.
    assert_eq!(
        Game::with_radelci(&Deal::from_seed(1), D, [0; 4])
            .public()
            .rules(),
        Rules::DEFAULT
    );
}

#[test]
fn c46_slots_10_11_and_89_never_legal_with_the_switch_off() {
    let g2 = block("G2");
    for seed in 0..2_000u64 {
        random_deal(seed, Rules::DEFAULT, |game| {
            let mask = game.legal_actions();
            for slot in [10, 11, 89] {
                assert!(!mask.contains_slot(slot), "seed {seed}: slot {slot}");
            }
            if let Some(seat) = game.to_act() {
                let observation = observe(game, seat);
                assert!(observation.state[g2.clone()].iter().all(|&x| x == 0.0));
            }
        });
    }
}

#[test]
fn c46_c47_c51_with_the_switch_on() {
    // Slot 10 comes up in the bidding and the contract choice, slot 89 at
    // the raise, slot 11 never. G2 holds the switch in slot 1368 and
    // nothing else (spec 036, reading 13, which replaces reading 6 here).
    let g2 = block("G2");
    let mut seen = [0u32; 2];
    let mut contracts = [0u32; 12];
    for seed in 0..4_000u64 {
        let game = random_deal(seed, ON, |game| {
            let mask = game.legal_actions();
            assert!(!mask.contains_slot(11), "seed {seed}: slot 11");
            if mask.contains_slot(10) {
                seen[0] += 1;
            }
            if mask.contains_slot(89) {
                seen[1] += 1;
            }
            if let Some(seat) = game.to_act() {
                let observation = observe(game, seat);
                for slot in g2.clone() {
                    let want = if slot == 1368 { 1.0 } else { 0.0 };
                    assert_eq!(observation.state[slot], want, "slot {slot}");
                }
            }
        });
        contracts[game.public().contract().unwrap().index()] += 1;
        assert!(
            game.public().events().len() <= encode::MAX_TOKENS,
            "seed {seed}"
        );
    }
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    assert!(
        contracts[Contract::OdprtiBerac.index()] > 0,
        "{contracts:?}"
    );
    assert!(
        contracts[Contract::BarvniValat.index()] > 0,
        "{contracts:?}"
    );
}

// --- Criterion 47: odprti berač on the ladder --------------------------------

#[test]
fn c47_odprti_berac_is_bid_and_chosen_like_berac() {
    // B speaks first and may open with odprti berač only with the switch on.
    let deal = Deal::from_seed(7);
    let off = Game::new(&deal, D);
    assert!(
        !off.legal_actions()
            .contains(Action::Bid(Contract::OdprtiBerac))
    );
    let mut game = on(&deal);
    assert!(
        game.legal_actions()
            .contains(Action::Bid(Contract::OdprtiBerac))
    );
    assert!(
        !game
            .legal_actions()
            .contains(Action::Bid(Contract::BarvniValat))
    );

    // B wins with berač; the choice then offers berač and every played
    // contract above it, odprti berač included, barvni valat not.
    act(&mut game, B, Action::Bid(Contract::Berac));
    // Above berač: solo brez, odprti berač, valat.
    let above: Vec<Action> = legal(&game)
        .into_iter()
        .filter(|&action| action != Action::Pass)
        .collect();
    assert_eq!(
        above,
        [Contract::SoloBrez, Contract::OdprtiBerac, Contract::Valat].map(Action::Bid)
    );
    for seat in [C, D, A] {
        act(&mut game, seat, Action::Pass);
    }
    assert_eq!(game.phase(), Phase::ContractChoice);
    assert_eq!(
        legal(&game),
        [
            Contract::Berac,
            Contract::SoloBrez,
            Contract::OdprtiBerac,
            Contract::Valat
        ]
        .map(Action::Bid)
    );
    act(&mut game, B, Action::Bid(Contract::OdprtiBerac));
    assert_eq!(game.public().contract(), Some(Contract::OdprtiBerac));
    // No king, no talon: straight to the round, the declarer first.
    assert_eq!(game.phase(), Phase::Announcements);
    assert_eq!(game.to_act(), Some(B));
    assert_eq!(game.public().talon(), None);
}

// --- Criteria 48 to 50: odprti berač -----------------------------------------

/// B holds all eight srce, karo 3 and 4, pik 7 and 8: the lowest cards of
/// karo and pik, and a suit nobody else holds. B leads only the first
/// trick (a trick B wins ends the deal). Srce led: the others trump. Karo
/// or pik led: B's card is the lowest of the suit. A tarok or križ led: B
/// has none and cannot win. So B takes no trick.
fn odprti_berac_won_deal() -> Deal {
    whole_deal(
        [
            &cards(&[
                &[S, t(21), t(20), t(19), t(18), t(17)],
                &[kralj(Suit::Karo), dama(Suit::Karo), kaval(Suit::Karo)],
                &[fant(Suit::Karo), karo(1), karo(2)],
            ]),
            &cards(&[&all_srce(), &[karo(3), karo(4), pik(7), pik(8)]]),
            &cards(&[
                &[t(16), t(15), t(14), t(13), t(12), t(11)],
                &[kralj(Suit::Pik), dama(Suit::Pik), kaval(Suit::Pik)],
                &[fant(Suit::Pik), pik(10), pik(9)],
            ]),
            &cards(&[
                &[t(10), t(9), t(8), t(7), t(6), t(5)],
                &[kralj(Suit::Kriz), dama(Suit::Kriz), kaval(Suit::Kriz)],
                &[fant(Suit::Kriz), kriz(10), kriz(9)],
            ]),
        ],
        [t(4), t(3), t(2), t(1), kriz(8), kriz(7)],
    )
}

/// B bids odprti berač first, the others pass, B names it.
fn odprti_berac(deal: &Deal) -> Game {
    let mut game = on(deal);
    act(&mut game, B, Action::Bid(Contract::OdprtiBerac));
    for seat in [C, D, A] {
        act(&mut game, seat, Action::Pass);
    }
    act(&mut game, B, Action::Bid(Contract::OdprtiBerac));
    game
}

#[test]
fn c48_to_c50_odprti_berac_won() {
    let mut game = odprti_berac(&odprti_berac_won_deal());
    // The round: kontra on the game only (D162). The declarer has nothing
    // to raise yet.
    assert_eq!(legal(&game), [Action::Done]);
    act(&mut game, B, Action::Done);
    assert_eq!(legal(&game), [Action::Kontra(Target::Game), Action::Done]);
    for seat in [C, D, A] {
        act(&mut game, seat, Action::Done);
    }
    assert_eq!(game.phase(), Phase::Play);
    // The declarer leads (criterion 48).
    assert_eq!(game.to_act(), Some(B));
    // Duty to beat and the pagat rule: B leads srce 4; C, void in srce,
    // must play a tarok, and only one that beats.
    act(&mut game, B, Action::Play(srce(4)));
    let c_hand = game.private(C).hand();
    assert_eq!(
        game.legal_actions(),
        tarok_engine::ActionSet::plays(trick::legal_cards_negative(c_hand, &[srce(4)]))
    );
    // Before the end of trick 1 the hand is not shown.
    assert_eq!(game.public().shown_hand(), None);
    finish(&mut game);
    let public = game.public();
    assert_eq!(public.tricks().len(), 12);
    assert!(public.tricks().iter().all(|trick| trick.winner != B));
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [0, 90, 0, 0]);
    assert_eq!(score.parts(B).game, 90);
    // Radelci as berač: every seat gets one.
    assert_eq!(score.radelci_after(), [1, 1, 1, 1]);
    // One shown-hand event, right after trick 1, with the declarer's seat.
    let shown: Vec<_> = public
        .events()
        .iter()
        .enumerate()
        .filter(|(_, event)| event.kind == EventKind::HandShown)
        .collect();
    assert_eq!(shown.len(), 1);
    let (index, event) = shown[0];
    assert_eq!(event.seat, Some(B));
    assert_eq!(event.trick, 1);
    // It follows the fourth card of trick 1 and comes before trick 2.
    assert!(matches!(
        public.events()[index - 1].kind,
        EventKind::Play(_)
    ));
    assert_eq!(public.events()[index - 1].trick, 1);
    assert_eq!(public.events()[index + 1].trick, 2);
}

/// As the won deal, but B holds the pik kralj in place of pik 8, and D
/// holds pik 8 in place of a križ card: when A leads pik, B must beat with
/// the kralj and takes the trick.
fn odprti_berac_lost_deal() -> Deal {
    whole_deal(
        [
            &cards(&[
                &[S, t(21), t(20), t(19), t(18), t(17)],
                &[kralj(Suit::Karo), dama(Suit::Karo), kaval(Suit::Karo)],
                &[fant(Suit::Karo), karo(1), pik(9)],
            ]),
            &cards(&[&all_srce(), &[karo(3), karo(4), kralj(Suit::Pik), pik(7)]]),
            &cards(&[
                &[t(16), t(15), t(14), t(13), t(12), t(11)],
                &[dama(Suit::Pik), kaval(Suit::Pik), fant(Suit::Pik)],
                &[pik(10), karo(2), kriz(9)],
            ]),
            &cards(&[
                &[t(10), t(9), t(8), t(7), t(6), t(5)],
                &[kralj(Suit::Kriz), dama(Suit::Kriz), kaval(Suit::Kriz)],
                &[fant(Suit::Kriz), kriz(10), pik(8)],
            ]),
        ],
        [t(4), t(3), t(2), t(1), kriz(8), kriz(7)],
    )
}

#[test]
fn c48_to_c50_odprti_berac_lost_with_kontra() {
    let mut game = odprti_berac(&odprti_berac_lost_deal());
    act(&mut game, B, Action::Done);
    act(&mut game, C, Action::Kontra(Target::Game));
    act(&mut game, C, Action::Done);
    // Only the declarer may raise further (re); the other opponents not.
    assert_eq!(legal(&game), [Action::Done]);
    act(&mut game, D, Action::Done);
    act(&mut game, A, Action::Done);
    act(&mut game, B, Action::Done);
    assert_eq!(game.phase(), Phase::Play);
    play_scripted(
        &mut game,
        [
            &[t(17), pik(9)],
            &[srce(4), kralj(Suit::Pik)],
            &[t(11), pik(10)],
            &[t(5), pik(8)],
        ],
    );
    // B takes trick 2 and the deal ends there (D163): −90 × 2.
    let public = game.public();
    assert_eq!(game.phase(), Phase::Over);
    assert_eq!(public.tricks().len(), 2);
    assert_eq!(public.tricks()[1].winner, B);
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [0, -180, 0, 0]);
    assert_eq!(score.radelci_after(), [1, 1, 1, 1]);
}

#[test]
fn c49_the_declarers_hand_is_shown_after_the_first_trick() {
    let mut game = odprti_berac(&odprti_berac_won_deal());
    for seat in [B, C, D, A] {
        act(&mut game, seat, Action::Done);
    }
    let f3 = block("F3");
    let f2 = block("F2");
    // Trick 1 under way: nothing shown, F3 of B as A sees it is not B's
    // whole hand.
    act(&mut game, B, Action::Play(srce(4)));
    act(&mut game, C, Action::Play(t(11)));
    act(&mut game, D, Action::Play(t(5)));
    let before = observe(&game, A);
    let b_bits = |observation: &encode::Observation, observer: Seat, hand: CardSet| {
        let at = f3.start + 54 * (relative(observer, B) - 1);
        assert_eq!(
            observation.state[at..at + 54].to_vec(),
            card_bits(hand.iter())
        );
    };
    let at = f3.start + 54 * (relative(A, B) - 1);
    assert_ne!(
        before.state[at..at + 54].to_vec(),
        card_bits(game.private(B).hand().iter())
    );
    act(&mut game, A, Action::Play(t(17)));
    // Shown from here to the end, for every other seat.
    let mut checked = 0;
    while game.phase() != Phase::Over {
        let hand = game.private(B).hand();
        assert_eq!(game.public().shown_hand(), Some(hand));
        for observer in [A, C, D] {
            let observation = observe(&game, observer);
            b_bits(&observation, observer, hand);
            // F2: B cannot hold any other card.
            let at = f2.start + 54 * (relative(observer, B) - 1);
            assert_eq!(
                observation.state[at..at + 54].to_vec(),
                card_bits(hand.complement().iter())
            );
            // One token 267 with B's relative seat and trick 1.
            let rows: Vec<_> = observation
                .tokens
                .iter()
                .filter(|row| row[0] == 267)
                .collect();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0][1], relative(observer, B) as i16);
            assert_eq!(rows[0][2], 1);
            assert_eq!(rows[0][3], 0);
            checked += 1;
        }
        let action = common::flow::lowest_action(&game);
        game.apply(action).unwrap();
    }
    assert!(checked > 30);
}

#[test]
fn c49_a_deal_that_ends_at_trick_1_shows_nothing() {
    // B leads the škis in odprti berač and takes trick 1: −90, no shown
    // hand. B: škis, eleven srce and karo cards; the others must follow
    // with taroks or play anything.
    let deal = whole_deal(
        [
            &cards(&[
                &[t(21), t(20), t(19), t(18), t(17), t(16)],
                &[kralj(Suit::Pik), dama(Suit::Pik), kaval(Suit::Pik)],
                &[fant(Suit::Pik), pik(10), pik(9)],
            ]),
            &cards(&[&[S], &all_srce(), &[karo(1), karo(2), karo(3)]]),
            &cards(&[
                &[t(15), t(14), t(13), t(12), t(11), t(10)],
                &[kralj(Suit::Kriz), dama(Suit::Kriz), kaval(Suit::Kriz)],
                &[fant(Suit::Kriz), kriz(10), kriz(9)],
            ]),
            &cards(&[
                &[t(9), t(8), t(7), t(6), t(5), t(4)],
                &[kralj(Suit::Karo), dama(Suit::Karo), kaval(Suit::Karo)],
                &[fant(Suit::Karo), karo(4), pik(8)],
            ]),
        ],
        [t(3), t(2), t(1), pik(7), kriz(8), kriz(7)],
    );
    let mut game = odprti_berac(&deal);
    for seat in [B, C, D, A] {
        act(&mut game, seat, Action::Done);
    }
    play_scripted(&mut game, [&[t(16)], &[S], &[t(10)], &[t(4)]]);
    assert_eq!(game.public().tricks().len(), 1);
    assert_eq!(game.public().shown_hand(), None);
    assert!(
        !game
            .public()
            .events()
            .iter()
            .any(|event| event.kind == EventKind::HandShown)
    );
    assert_eq!(game.score().unwrap().entries(), [0, -90, 0, 0]);
}

// --- Criteria 51 to 59: barvni valat -----------------------------------------

/// The talon of the barvni valat deals: pik 7, 8, 9 | pik 10, križ 7, 8.
fn bv_talon() -> [Card; 6] {
    [pik(7), pik(8), pik(9), pik(10), kriz(7), kriz(8)]
}

/// B (declarer) holds all eight srce and `karo`; A holds the taroks škis
/// to XV and the other four karo; C taroks XIV to VII and pik kralj to
/// fant; D taroks VI to I and križ 9 to kralj.
fn barvni_deal(b_karo: [Card; 4], a_karo: [Card; 4]) -> Deal {
    whole_deal(
        [
            &cards(&[
                &[S, t(21), t(20), t(19), t(18), t(17), t(16), t(15)],
                &a_karo,
            ]),
            &cards(&[&all_srce(), &b_karo]),
            &cards(&[
                &[t(14), t(13), t(12), t(11), t(10), t(9), t(8), t(7)],
                &[kralj(Suit::Pik), dama(Suit::Pik), kaval(Suit::Pik)],
                &[fant(Suit::Pik)],
            ]),
            &cards(&[
                &[t(6), t(5), t(4), t(3), t(2), t(1)],
                &[kralj(Suit::Kriz), dama(Suit::Kriz), kaval(Suit::Kriz)],
                &[fant(Suit::Kriz), kriz(10), kriz(9)],
            ]),
        ],
        bv_talon(),
    )
}

/// B bids `contract` first, the others pass, B names it, takes the first
/// packet (pik 7, 8, 9) and puts the same three cards down. The game is
/// left at B's first turn of the round.
fn solo_to_the_round(deal: &Deal, contract: Contract, rules: Rules) -> Game {
    let mut game = Game::with_rules(deal, D, [0; 4], rules);
    act(&mut game, B, Action::Bid(contract));
    for seat in [C, D, A] {
        act(&mut game, seat, Action::Pass);
    }
    act(&mut game, B, Action::Bid(contract));
    if contract.calls_king() {
        act(&mut game, B, Action::CallKing(Suit::Kriz));
    }
    let packet = tarok_engine::Packet::new(0).unwrap();
    act(&mut game, B, Action::TakePacket(packet));
    let size = contract.packet_size().unwrap();
    for &card in &[pik(7), pik(8), pik(9)][..size] {
        act(&mut game, B, Action::Discard(card));
    }
    assert_eq!(game.phase(), Phase::Announcements);
    assert_eq!(game.to_act(), Some(B));
    game
}

fn won_barvni_deal() -> Deal {
    use Suit::Karo;
    barvni_deal(
        [kralj(Karo), dama(Karo), kaval(Karo), fant(Karo)],
        [karo(1), karo(2), karo(3), karo(4)],
    )
}

#[test]
fn c51_the_raise_only_from_solo_tri_dve_ena_and_only_with_the_switch() {
    let deal = won_barvni_deal();
    for contract in [Contract::SoloTri, Contract::SoloDve, Contract::SoloEna] {
        // Switch off: never.
        let game = solo_to_the_round(&deal, contract, Rules::DEFAULT);
        assert!(!game.legal_actions().contains(Action::BarvniValat));
        // Switch on: at the declarer's first turn, before anything else.
        let game = solo_to_the_round(&deal, contract, ON);
        assert!(game.legal_actions().contains(Action::BarvniValat));
        assert_eq!(Action::BarvniValat.slot(), 89);
        assert_eq!(Action::from_slot(89), Some(Action::BarvniValat));
        // Passing on it: any other action. After an announcement it is gone.
        let mut said = game.clone();
        act(&mut said, B, Action::Announce(tarok_engine::Bonus::Trula));
        assert!(!said.legal_actions().contains(Action::BarvniValat));
        // After "done" too, also at B's next turn.
        let mut passed = game;
        act(&mut passed, B, Action::Done);
        assert!(!passed.legal_actions().contains(Action::BarvniValat));
        act(&mut passed, C, Action::Kontra(Target::Game));
        act(&mut passed, C, Action::Done);
        act(&mut passed, D, Action::Done);
        act(&mut passed, A, Action::Done);
        assert_eq!(passed.to_act(), Some(B));
        assert!(!passed.legal_actions().contains(Action::BarvniValat));
        assert_eq!(passed.public().contract(), Some(contract));
    }
    // Dve and ena (tri is for forehand only; B cannot bid it): never, not
    // even with the switch on.
    for contract in [Contract::Dve, Contract::Ena] {
        let game = solo_to_the_round(&deal, contract, ON);
        assert!(!game.legal_actions().contains(Action::BarvniValat));
    }
}

#[test]
fn c52_to_c59_barvni_valat_won() {
    let mut game = solo_to_the_round(&won_barvni_deal(), Contract::SoloTri, ON);
    let d3 = block("D3");
    assert_eq!(features(&observe(&game, A), "D3"), [0.0]);
    act(&mut game, B, Action::BarvniValat);
    // Criterion 52: the contract, D3 for every seat, token 158.
    let public = game.public();
    assert_eq!(public.contract(), Some(Contract::BarvniValat));
    let last = public.events().last().unwrap();
    assert_eq!(last.kind, EventKind::BarvniValat);
    assert_eq!(last.seat, Some(B));
    for observer in Seat::ALL {
        let observation = observe(&game, observer);
        assert_eq!(observation.state[d3.clone()], [1.0]);
        let row = observation.tokens.last().unwrap();
        assert_eq!(row[0], 158);
        assert_eq!(row[1], relative(observer, B) as i16);
    }
    // The talon stays shown, the packet stays taken.
    assert_eq!(public.talon(), Some(bv_talon()));
    assert_eq!(public.packet_size(), Some(3));
    // Criterion 56: kontra on the game only. B has nothing more to say.
    assert_eq!(legal(&game), [Action::Done]);
    act(&mut game, B, Action::Done);
    assert_eq!(legal(&game), [Action::Kontra(Target::Game), Action::Done]);
    for seat in [C, D, A] {
        act(&mut game, seat, Action::Done);
    }
    // Criterion 53: the declarer leads.
    assert_eq!(game.phase(), Phase::Play);
    assert_eq!(game.to_act(), Some(B));
    finish(&mut game);
    let public = game.public();
    assert_eq!(public.tricks().len(), 12);
    assert!(public.tricks().iter().all(|trick| trick.winner == B));
    // Criterion 58: +125 in part 0, nothing else.
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [0, 125, 0, 0]);
    let parts = score.parts(B);
    assert_eq!(parts.game, 125);
    assert_eq!(
        parts.difference + parts.valat + parts.trula + parts.kralji,
        0
    );
    assert!(
        Seat::ALL
            .iter()
            .all(|&seat| score.parts(seat).mondfang == 0)
    );
    // The talon packets not taken count for the opponents.
    let rest: CardSet = [pik(10), kriz(7), kriz(8)].into_iter().collect();
    assert!(rest.is_subset(game.full().opponents_pile()));
    assert!(rest.is_disjoint(game.full().declarer_pile()));
    // Criterion 59: every seat gets a radelc.
    assert_eq!(score.radelci_after(), [1, 1, 1, 1]);
}

#[test]
fn c54_c55_c57_barvni_valat_lost_with_kontra() {
    use Suit::Karo;
    // B holds karo dama to karo 1; A holds the karo kralj.
    let deal = barvni_deal(
        [dama(Karo), kaval(Karo), fant(Karo), karo(1)],
        [kralj(Karo), karo(2), karo(3), karo(4)],
    );
    let mut game = solo_to_the_round(&deal, Contract::SoloTri, ON);
    act(&mut game, B, Action::BarvniValat);
    act(&mut game, B, Action::Done);
    act(&mut game, C, Action::Kontra(Target::Game));
    act(&mut game, C, Action::Done);
    act(&mut game, D, Action::Done);
    act(&mut game, A, Action::Done);
    act(&mut game, B, Action::Done);
    assert_eq!(game.phase(), Phase::Play);
    // Trick 1: srce led, the others void play taroks; the srce wins
    // (criterion 54). Trick 2: B leads karo 1, A follows with the karo
    // kralj and takes it; C and D trump and do not win.
    play_scripted(
        &mut game,
        [
            &[t(15), kralj(Karo)],
            &[srce(4), karo(1)],
            &[t(7), t(8)],
            &[t(2), t(3)],
        ],
    );
    let public = game.public();
    assert_eq!(public.tricks()[0].winner, B);
    assert_eq!(public.tricks()[1].winner, A);
    // Criterion 57: the deal ends with the first lost trick.
    assert_eq!(game.phase(), Phase::Over);
    assert_eq!(public.tricks().len(), 2);
    let score = game.score().unwrap();
    assert_eq!(score.entries(), [0, -250, 0, 0]);
    assert_eq!(score.radelci_after(), [1, 1, 1, 1]);
}

#[test]
fn c54_a_void_seat_must_play_a_tarok_as_in_normal_play() {
    // The legal cards are those of spec 002: follow suit, else a tarok,
    // else anything. No duty to beat.
    let mut game = solo_to_the_round(&won_barvni_deal(), Contract::SoloTri, ON);
    act(&mut game, B, Action::BarvniValat);
    for seat in [B, C, D, A] {
        act(&mut game, seat, Action::Done);
    }
    act(&mut game, B, Action::Play(srce(4)));
    let hand = game.private(C).hand();
    assert_eq!(
        game.legal_actions(),
        tarok_engine::ActionSet::plays(trick::legal_cards(hand, Some(srce(4))))
    );
}

#[test]
fn c54_c55_the_trick_rule() {
    use Suit::{Karo, Srce};
    let w = trick::winner_colour;
    // A suit led: the highest card of that suit wins.
    assert_eq!(w(&[srce(3), srce(1), kralj(Srce), srce(4)]), 2);
    assert_eq!(w(&[dama(Srce), srce(1), srce(2), srce(4)]), 0);
    // A tarok played on a suit does not win, however high.
    assert_eq!(w(&[srce(3), S, t(21), srce(4)]), 0);
    assert_eq!(w(&[srce(3), S, srce(2), t(20)]), 2);
    // Another suit never wins.
    assert_eq!(w(&[srce(3), kralj(Karo), srce(4), t(1)]), 0);
    // Criterion 55: škis, mond and pagat on a led suit: the led card wins.
    assert_eq!(w(&[srce(4), S, t(21), t(1)]), 0);
    assert_eq!(w(&[srce(4), t(1), t(21), S]), 0);
    // A tarok led: the highest tarok wins, S40 a with the trula.
    assert_eq!(w(&[t(5), t(9), kralj(Srce), t(7)]), 1);
    assert_eq!(w(&[t(5), S, t(21), t(1)]), 3);
    assert_eq!(
        w(&[t(21), S, t(1), t(2)]),
        trick::winner(&[t(21), S, t(1), t(2)])
    );
    assert_eq!(
        w(&[t(1), S, t(21), t(2)]),
        trick::winner(&[t(1), S, t(21), t(2)])
    );
    // Every trick with a tarok led goes as in normal play.
    let taroks: Vec<Card> = (1..=21).map(t).chain([S]).collect();
    for (i, &a) in taroks.iter().enumerate() {
        for &b in taroks.iter().skip(i + 1).take(3) {
            let cards = [a, b, kralj(Karo), srce(4)];
            assert_eq!(w(&cards), trick::winner(&cards));
        }
    }
}

#[test]
fn c58_barvni_valat_has_no_silent_valat_bonus_or_difference() {
    // Covered by the flat entries above; here the random sweep: every
    // finished barvni valat or odprti berač scores ±value × kontra in part
    // 0 of the declarer and nothing else.
    let mut found = [0u32; 2];
    for seed in 0..6_000u64 {
        let game = random_deal(seed, ON, |_| {});
        let contract = game.public().contract().unwrap();
        let index = match contract {
            Contract::OdprtiBerac => 0,
            Contract::BarvniValat => 1,
            _ => continue,
        };
        found[index] += 1;
        let declarer = game.public().declarer().unwrap();
        let score = game.score().unwrap();
        let value = contract.flat_value().unwrap();
        let times = tarok_engine::announce::multiplier(game.public().kontra_level(Target::Game));
        let entry = score.entry(declarer);
        assert!(
            entry == value * times || entry == -value * times,
            "seed {seed}"
        );
        for seat in Seat::ALL {
            let parts = score.parts(seat);
            let rest = parts.difference
                + parts.trula
                + parts.kralji
                + parts.kralj_ultimo
                + parts.pagat_ultimo
                + parts.valat
                + parts.mondfang
                + parts.klop;
            assert_eq!(rest, 0, "seed {seed}");
            if seat != declarer {
                assert_eq!(score.entry(seat), 0, "seed {seed}");
            }
        }
        // Won exactly when the declarer took no trick (odprti berač) or
        // all twelve (barvni valat).
        let taken = game
            .public()
            .tricks()
            .iter()
            .filter(|trick| trick.winner == declarer)
            .count();
        let won = if index == 0 {
            taken == 0 && game.public().tricks().len() == 12
        } else {
            taken == 12
        };
        assert_eq!(entry > 0, won, "seed {seed}");
        assert_eq!(score.radelci_after(), [1, 1, 1, 1], "seed {seed}");
    }
    assert!(found.iter().all(|&n| n > 0), "{found:?}");
}

// --- Records ------------------------------------------------------------------

#[test]
fn a_record_holds_the_switch() {
    // Reading 10 (spec 010 Results) refused a deal with the switch on.
    // Spec 036, criterion 9: a record of version 2 holds S6, and the deal
    // replays under it.
    let game = random_deal(3, ON, |_| {});
    let record = Record::of_game(3, &game).expect("any rules are recorded");
    assert_eq!(record.toggles["S6"], "a");
    assert_eq!(record.replay().as_ref(), Ok(&game));
}

#[test]
fn c48_c54_the_legal_cards_of_each_new_contract() {
    // On random deals with the switch on: in odprti berač every legal set
    // is that of the duty to beat and the pagat rule (criterion 48); in
    // barvni valat that of spec 002 (criterion 54). Both rules must bite:
    // some sets differ from the other contract's rule.
    let mut checked = [0u32; 2];
    let mut differs = [0u32; 2];
    for seed in 0..6_000u64 {
        random_deal(seed, ON, |game| {
            if game.phase() != Phase::Play {
                return;
            }
            let seat = game.to_act().unwrap();
            let hand = game.private(seat).hand();
            let table = game.public().current_trick();
            let negative = trick::legal_cards_negative(hand, table);
            let normal = trick::legal_cards(hand, table.first().copied());
            let (expected, other, index) = match game.public().contract().unwrap() {
                Contract::OdprtiBerac => (negative, normal, 0),
                Contract::BarvniValat => (normal, negative, 1),
                _ => return,
            };
            assert_eq!(
                game.legal_actions(),
                tarok_engine::ActionSet::plays(expected),
                "seed {seed}"
            );
            checked[index] += 1;
            if expected != other {
                differs[index] += 1;
            }
        });
    }
    assert!(checked.iter().all(|&n| n > 50), "{checked:?}");
    assert!(differs.iter().all(|&n| n > 5), "{differs:?}");
}

#[test]
fn c58_no_mondfang_in_barvni_valat() {
    use Suit::{Karo, Srce};
    // B (declarer) leads the škis and A must give the mond: no −20 for A.
    // B: škis, srce kralj to 3, karo kralj to fant. A: XXI to XV, srce 4,
    // karo 1 to 4. B takes every trick: +125 and nothing else.
    let deal = whole_deal(
        [
            &cards(&[
                &[t(21), t(20), t(19), t(18), t(17), t(16), t(15)],
                &[srce(4), karo(1), karo(2), karo(3), karo(4)],
            ]),
            &cards(&[
                &[S],
                &[kralj(Srce), dama(Srce), kaval(Srce), fant(Srce)],
                &[srce(1), srce(2), srce(3)],
                &[kralj(Karo), dama(Karo), kaval(Karo), fant(Karo)],
            ]),
            &cards(&[
                &[t(14), t(13), t(12), t(11), t(10), t(9), t(8), t(7)],
                &[kralj(Suit::Pik), dama(Suit::Pik), kaval(Suit::Pik)],
                &[fant(Suit::Pik)],
            ]),
            &cards(&[
                &[t(6), t(5), t(4), t(3), t(2), t(1)],
                &[kralj(Suit::Kriz), dama(Suit::Kriz), kaval(Suit::Kriz)],
                &[fant(Suit::Kriz), kriz(10), kriz(9)],
            ]),
        ],
        bv_talon(),
    );
    let mut game = solo_to_the_round(&deal, Contract::SoloTri, ON);
    act(&mut game, B, Action::BarvniValat);
    for seat in [B, C, D, A] {
        act(&mut game, seat, Action::Done);
    }
    play_scripted(&mut game, [&[t(21)], &[S], &[t(7)], &[t(2)]]);
    let public = game.public();
    assert_eq!(public.tricks()[0].cards, [S, t(7), t(2), t(21)]);
    assert_eq!(public.tricks().len(), 12);
    assert!(public.tricks().iter().all(|trick| trick.winner == B));
    let score = game.score().unwrap();
    assert!(
        Seat::ALL
            .iter()
            .all(|&seat| score.parts(seat).mondfang == 0)
    );
    assert_eq!(score.entries(), [0, 125, 0, 0]);
}
