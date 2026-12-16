//! Spec 041 (D323, D330): who writes pagat ultimo. Under S41 b, the
//! Default, only the player of the pagat; under S41 a the declarer's side,
//! as before engine 0.7.0.
//!
//! The deals are built by hand. Each case names what all four seats write
//! for the bonus, under both values. A value changes no legal action, so
//! one game is played again with the same actions under the other rules.

mod common;

use common::built::*;
use common::flow::{act, deal_with, with_round};
use common::second_scorer_c::{engine_parts_c, second_score_c};
use common::{SUITS, kralj, tarok};
use tarok_engine::Contract::{SoloEna, SoloTri, Tri};
use tarok_engine::rules::{PagatUltimoWriter, PartnerShare};
use tarok_engine::{
    Action, Bonus, Card, CardSet, Contract, Deal, Game, Rules, Score, Seat, Suit, Target,
};

const A: Seat = Seat::ALL[0];
const B: Seat = Seat::ALL[1];
const C: Seat = Seat::ALL[2];
const D: Seat = Seat::ALL[3];
const PAGAT: Card = Card::PAGAT;

const PLAYER: Rules = Rules::DEFAULT;
const SIDE: Rules = Rules {
    pagat_writer: PagatUltimoWriter::Side,
    ..Rules::DEFAULT
};

type Turns<'a> = &'a [(Seat, &'a [Action])];

fn ann(bonus: Bonus) -> Action {
    Action::Announce(bonus)
}

fn k(target: Target) -> Action {
    Action::Kontra(target)
}

/// The cards as they were dealt, found from a finished game.
fn deal_of(game: &Game) -> Deal {
    let public = game.public();
    let mut hands = [CardSet::EMPTY; 4];
    for trick in public.tricks() {
        for (at, &card) in trick.cards.iter().enumerate() {
            hands[trick.leader.plus(at).index()].insert(card);
        }
    }
    let declarer = public.declarer().expect("a declarer").index();
    for card in game.full().discards().iter() {
        hands[declarer].insert(card);
    }
    for card in public.taken_cards().iter() {
        hands[declarer].remove(card);
    }
    Deal::new(hands, game.full().talon()).expect("a deal")
}

/// The same actions again under `rules`, with these radelci.
fn under(game: &Game, rules: Rules, radelci: [u8; 4]) -> Game {
    let mut again = Game::with_rules(&deal_of(game), game.public().dealer(), radelci, rules);
    for action in game.full().actions() {
        again
            .apply(action)
            .expect("the rule changes no legal action");
    }
    again
}

fn score(game: &Game) -> Score {
    // The second scorer of the tests agrees on every part of every seat.
    let second = second_score_c(game);
    for seat in Seat::ALL {
        assert_eq!(
            engine_parts_c(game, seat),
            second.parts[seat.index()],
            "{seat:?}"
        );
    }
    game.score().expect("the deal is over")
}

fn bonus(score: &Score) -> [i32; 4] {
    Seat::ALL.map(|seat| score.parts(seat).pagat_ultimo)
}

/// Plays the built deal with `turns` said and checks what A, B, C and D
/// write for pagat ultimo under the player's rule and under the side's. No
/// other part of any seat changes.
fn check(
    turns: Turns<'_>,
    build: impl FnOnce() -> (Game, Score),
    player: [i32; 4],
    side: [i32; 4],
) -> Game {
    let (game, _) = with_round(turns, build);
    let by_player = score(&under(&game, PLAYER, [0; 4]));
    let by_side = score(&under(&game, SIDE, [0; 4]));
    assert_eq!(bonus(&by_player), player, "S41 b");
    assert_eq!(bonus(&by_side), side, "S41 a");
    for seat in Seat::ALL {
        let mut rest = *by_player.parts(seat);
        rest.pagat_ultimo = by_side.parts(seat).pagat_ultimo;
        assert_eq!(rest, *by_side.parts(seat), "{seat:?}");
    }
    game
}

/// The last trick: who played the pagat to it, and who took it.
fn last_trick(game: &Game) -> (Option<Seat>, Seat) {
    let trick = game.public().tricks()[11];
    let at = trick.cards.iter().position(|&card| card == PAGAT);
    (at.map(|at| trick.leader.plus(at)), trick.winner)
}

/// C's pagat falls in the last trick under the XIX of `xix` (A or D). With
/// a call of križ C is A's partner, without one A plays alone.
fn c_plays_the_pagat(xix: Seat, contract: Contract, call: Option<Suit>) -> (Game, Score) {
    let game = a_declares(&pagat_and_a_higher_tarok(xix), contract, call);
    finished(game, pagat_and_a_higher_tarok_scripts(xix))
}

/// A's pagat takes the last trick and D, who holds the pik kralj, is A's
/// partner: the hands and the play of `pagat_ultimo_own_wins`. B takes the
/// two tricks that keep it from being a valat.
fn own_wins_with_a_partner() -> (Game, Score) {
    let mut a = top_taroks(14);
    a.extend([PAGAT, karo(4), srce(4)]);
    let mut b = taroks(2..=5);
    b.extend([
        karo(3),
        kralj(Suit::Srce),
        pik(7),
        pik(8),
        pik(9),
        pik(10),
        fant(Suit::Pik),
        kaval(Suit::Pik),
    ]);
    let deal = deal_with([&a, &b, &[], &[kralj(Suit::Pik)]], &karo_talon());
    let game = a_declares(&deal, Tri, Some(Suit::Pik));
    let mut a_script = top_taroks(14);
    a_script.extend([karo(4), srce(4), PAGAT]);
    let mut b_script = taroks(2..=5);
    b_script.extend([
        pik(8),
        pik(9),
        pik(10),
        fant(Suit::Pik),
        kaval(Suit::Pik),
        karo(3),
        kralj(Suit::Srce),
        pik(7),
    ]);
    finished(game, [&a_script, &b_script, &[], &[]])
}

/// A's pagat falls in the last trick under D's tarok II and B, who holds
/// the srce kralj, is A's partner: the play of `pagat_ultimo_own_loses`.
fn own_loses_with_a_partner() -> (Game, Score) {
    let mut a = top_taroks(14);
    a.extend([PAGAT, karo(4), srce(4)]);
    let mut d = taroks(2..=11);
    d.extend([karo(3), srce(3)]);
    let mut b = taroks([12, 13]);
    b.push(kralj(Suit::Srce));
    let deal = deal_with([&a, &b, &[], &d], &karo_talon());
    let game = a_declares(&deal, Tri, Some(Suit::Srce));
    let mut a_script = top_taroks(14);
    a_script.extend([karo(4), srce(4), PAGAT]);
    let mut d_script = taroks(3..=11);
    d_script.extend([karo(3), srce(3), tarok(2)]);
    finished(game, [&a_script, &[], &[], &d_script])
}

/// A plays solo ena and takes all twelve tricks, the last with the pagat.
fn all_twelve_for_a() -> (Game, Score) {
    let mut a = top_taroks(12);
    a.push(PAGAT);
    let deal = deal_with([&a, &[], &[], &[]], &low_talon());
    finished(a_declares(&deal, SoloEna, None), [&a, &[], &[], &[]])
}

const SAY: &[Action] = &[Action::Announce(Bonus::PagatUltimo)];
const KONTRA: &[Action] = &[Action::Kontra(Target::PagatUltimo)];

// ---------------------------------------------------------------------
// The rule itself
// ---------------------------------------------------------------------

#[test]
fn the_switch_is_s41_and_the_default_is_the_player() {
    assert_eq!(PagatUltimoWriter::ID, "S41");
    assert_eq!(Rules::DEFAULT.letter("S41"), Some('b'));
    assert_eq!(SIDE.letter("S41"), Some('a'));
    // Reading 9: the other presets keep the side's rule.
    for name in ["pagat", "majority", "taroknet"] {
        assert_eq!(
            Rules::preset(name).unwrap().letter("S41"),
            Some('a'),
            "{name}"
        );
    }
    assert!(Rules::DEFAULT.to_string().ends_with("S40=a,S41=b"));
}

#[test]
fn a_stored_text_without_the_switch_keeps_the_rule_it_was_played_with() {
    // Criterion 5: a session of engine 0.6.0 holds thirteen switches.
    let old = "S6=b,S14=a,S15=a,S18=a,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=a";
    assert_eq!(Rules::parse_stored(old).unwrap(), SIDE);
    // A set typed by hand starts from the Default.
    assert_eq!(Rules::parse(old).unwrap(), PLAYER);
    // A text that names the switch is read as it stands.
    let new = PLAYER.to_string();
    assert_eq!(Rules::parse_stored(&new).unwrap(), PLAYER);
    assert_eq!(Rules::parse_stored(&SIDE.to_string()).unwrap(), SIDE);
    assert!(Rules::parse_stored("S99=a").is_err());
}

// ---------------------------------------------------------------------
// Criterion 1: silent and announced, won and lost, each holder
// ---------------------------------------------------------------------

#[test]
fn the_declarers_pagat() {
    // Silent: won with the pagat itself, then lost to D's tarok.
    let game = check(&[], own_wins_with_a_partner, [25, 0, 0, 0], [25, 0, 0, 25]);
    assert_eq!(last_trick(&game), (Some(A), A));
    assert_eq!(game.full().partner(), Some(D));
    let game = check(
        &[],
        own_loses_with_a_partner,
        [-25, 0, 0, 0],
        [-25, -25, 0, 0],
    );
    assert_eq!(last_trick(&game), (Some(A), D));
    assert_eq!(game.full().partner(), Some(B));
    // Announced by A.
    let said: Turns<'_> = &[(A, SAY)];
    check(said, own_wins_with_a_partner, [50, 0, 0, 0], [50, 0, 0, 50]);
    check(
        said,
        own_loses_with_a_partner,
        [-50, 0, 0, 0],
        [-50, -50, 0, 0],
    );
    // Alone nothing changes: A is the whole side.
    check(&[], pagat_ultimo_own_wins, [25, 0, 0, 0], [25, 0, 0, 0]);
    check(said, pagat_ultimo_own_loses, [-50, 0, 0, 0], [-50, 0, 0, 0]);
}

#[test]
fn the_partners_pagat() {
    // C plays the pagat under A's XIX: the side takes the trick with
    // another card, so C has won it (D126, reading 4).
    let won = || c_plays_the_pagat(A, Tri, Some(Suit::Kriz));
    let game = check(&[], won, [0, 0, 25, 0], [25, 0, 25, 0]);
    assert_eq!(last_trick(&game), (Some(C), A));
    assert_eq!(game.full().partner(), Some(C));
    let lost = || c_plays_the_pagat(D, Tri, Some(Suit::Kriz));
    let game = check(&[], lost, [0, 0, -25, 0], [-25, 0, -25, 0]);
    assert_eq!(last_trick(&game), (Some(C), D));
    let said: Turns<'_> = &[(C, SAY)];
    check(said, won, [0, 0, 50, 0], [50, 0, 50, 0]);
    check(said, lost, [0, 0, -50, 0], [-50, 0, -50, 0]);
}

#[test]
fn an_opponents_pagat() {
    // Reading 2: the opponent writes its own plus or minus, and the
    // declarer's side writes nothing for it.
    // D must lead its pagat and A takes it with the XII.
    let game = check(
        &[],
        pagat_ultimo_opponent_loses,
        [0, 0, 0, -25],
        [25, 0, 0, 0],
    );
    assert_eq!(last_trick(&game), (Some(D), A));
    check(
        &[(D, SAY)],
        pagat_ultimo_opponent_loses,
        [0, 0, 0, -50],
        [50, 0, 0, 0],
    );
    // B's pagat takes the last trick itself.
    let game = check(&[], trula_for_the_opponents, [0, 25, 0, 0], [-25, 0, 0, 0]);
    assert_eq!(last_trick(&game), (Some(B), B));
    check(
        &[(B, SAY)],
        trula_for_the_opponents,
        [0, 50, 0, 0],
        [-50, 0, 0, 0],
    );
    // C's pagat under the XIX of D, another opponent: C has won it.
    let game = check(
        &[],
        || c_plays_the_pagat(D, SoloTri, None),
        [0, 0, 25, 0],
        [-25, 0, 0, 0],
    );
    assert_eq!(last_trick(&game), (Some(C), D));
    check(
        &[(C, SAY)],
        || c_plays_the_pagat(A, SoloTri, None),
        [0, 0, -50, 0],
        [50, 0, 0, 0],
    );
}

#[test]
fn an_announced_pagat_played_too_early_is_lost_by_its_announcer() {
    // A takes the eleventh trick with the pagat: no bonus when silent, and
    // minus when announced (D141).
    let game = check(&[], trula_for_a, [0; 4], [0; 4]);
    assert_eq!(trick_of(&game, PAGAT), 11);
    let game = check(&[(A, SAY)], trula_for_a, [-50, 0, 0, 0], [-50, 0, 0, 0]);
    assert_eq!(trick_of(&game, PAGAT), 11);
}

// ---------------------------------------------------------------------
// Criterion 2: kontra, radelc, half shares, valat, the failed claim
// ---------------------------------------------------------------------

#[test]
fn kontra_multiplies_the_players_entry() {
    check(
        &[(A, SAY), (B, KONTRA)],
        own_wins_with_a_partner,
        [100, 0, 0, 0],
        [100, 0, 0, 100],
    );
    check(
        &[(A, SAY), (D, KONTRA)],
        own_loses_with_a_partner,
        [-100, 0, 0, 0],
        [-100, -100, 0, 0],
    );
    check(
        &[(D, SAY), (A, KONTRA)],
        pagat_ultimo_opponent_loses,
        [0, 0, 0, -100],
        [100, 0, 0, 0],
    );
    // Kontra on the game leaves a silent pagat ultimo as it is.
    check(
        &[(B, &[k(Target::Game)])],
        pagat_ultimo_own_wins,
        [25, 0, 0, 0],
        [25, 0, 0, 0],
    );
}

#[test]
fn the_declarers_radelc_doubles_its_sides_entry_only() {
    let one_for_a = [1, 0, 0, 0];
    let with_radelc = |build: fn() -> (Game, Score), rules| {
        let (game, _) = build();
        bonus(&score(&under(&game, rules, one_for_a)))
    };
    let partners = || c_plays_the_pagat(A, Tri, Some(Suit::Kriz));
    assert_eq!(with_radelc(own_wins_with_a_partner, PLAYER), [50, 0, 0, 0]);
    assert_eq!(with_radelc(partners, PLAYER), [0, 0, 50, 0]);
    assert_eq!(with_radelc(partners, SIDE), [50, 0, 50, 0]);
    // An opponent's entry is not doubled (reading 6).
    assert_eq!(
        with_radelc(pagat_ultimo_opponent_loses, PLAYER),
        [0, 0, 0, -25]
    );
    assert_eq!(
        with_radelc(pagat_ultimo_opponent_loses, SIDE),
        [50, 0, 0, 0]
    );
}

#[test]
fn the_bonus_is_left_out_of_the_partners_half() {
    let half = Rules {
        partner_share: PartnerShare::Half,
        ..PLAYER
    };
    // A's pagat: the partner D writes half of the rest of A's entry.
    let (game, _) = own_wins_with_a_partner();
    let s = score(&under(&game, half, [0; 4]));
    let rest = s.parts(A).entry() - 25 - s.parts(A).mondfang;
    assert_eq!(bonus(&s), [25, 0, 0, 0]);
    assert!(rest > 0, "A wins the game");
    assert_eq!(
        s.parts(D).entry() - s.parts(D).mondfang,
        (rest + 1) / 2,
        "half of {rest}, rounded up"
    );
    // C's pagat: the partner writes all of it next to its half.
    let (game, _) = c_plays_the_pagat(A, Tri, Some(Suit::Kriz));
    let s = score(&under(&game, half, [0; 4]));
    let rest = s.parts(A).entry() - s.parts(A).mondfang;
    assert_eq!(bonus(&s), [0, 0, 25, 0]);
    let own = s.parts(C).entry() - s.parts(C).mondfang - 25;
    assert_eq!(
        own,
        if rest >= 0 {
            (rest + 1) / 2
        } else {
            (rest - 1) / 2
        }
    );
    // Under the side's rule the bonus is halved with the rest (S26 b).
    let side = Rules {
        partner_share: PartnerShare::Half,
        ..SIDE
    };
    let s = score(&under(&game, side, [0; 4]));
    assert_eq!(s.parts(A).pagat_ultimo, 25);
    assert!((12..=13).contains(&s.parts(C).pagat_ultimo));
}

#[test]
fn a_valat_removes_pagat_ultimo() {
    for turns in [&[][..], &[(A, SAY)][..]] {
        let game = check(turns, all_twelve_for_a, [0; 4], [0; 4]);
        assert_eq!(last_trick(&game), (Some(A), A));
        assert_eq!(score(&game).parts(A).valat, 250);
    }
}

#[test]
fn the_failed_claim_stays_with_the_announcer() {
    let claims = |game: &Game, rules| {
        let s = score(&under(game, rules, [0; 4]));
        Seat::ALL.map(|seat| s.parts(seat).failed_claims.pagat_ultimo)
    };
    // The partner's and an opponent's lost announcement, under both rules.
    for rules in [PLAYER, SIDE] {
        let (game, _) = with_round(&[(C, SAY)], || c_plays_the_pagat(D, Tri, Some(Suit::Kriz)));
        assert_eq!(claims(&game, rules), [0, 0, -50, 0]);
        let (game, _) = with_round(&[(D, SAY), (A, KONTRA)], pagat_ultimo_opponent_loses);
        assert_eq!(claims(&game, rules), [0, 0, 0, -100]);
        // A won announcement costs nothing.
        let (game, _) = with_round(&[(C, SAY)], || c_plays_the_pagat(A, Tri, Some(Suit::Kriz)));
        assert_eq!(claims(&game, rules), [0; 4]);
    }
}

#[test]
fn the_parts_add_up_to_the_entry() {
    let builds: [fn() -> (Game, Score); 4] = [
        own_wins_with_a_partner,
        own_loses_with_a_partner,
        pagat_ultimo_opponent_loses,
        trula_for_the_opponents,
    ];
    for build in builds {
        let (game, _) = build();
        for radelci in [[0; 4], [1, 1, 1, 1]] {
            let s = score(&under(&game, PLAYER, radelci));
            for seat in Seat::ALL {
                let p = engine_parts_c(&under(&game, PLAYER, radelci), seat);
                // The tenth part, the +70 of a cancelled radelc, is for
                // training (D117) and is not in the entry.
                assert_eq!(s.parts(seat).entry(), p[..9].iter().sum::<i32>());
                assert_eq!(s.entries()[seat.index()], s.parts(seat).entry());
            }
        }
    }
}

// Helpers of the shared module this file does not need elsewhere.
#[test]
fn the_built_deals_are_what_they_say() {
    let (game, _) = own_wins_with_a_partner();
    assert!(deal_of(&game).hand(A).contains(PAGAT));
    assert!(
        SUITS
            .iter()
            .all(|&s| !deal_of(&game).hand(A).contains(kralj(s)))
    );
    let mut again = Game::new(&deal_of(&game), game.public().dealer());
    let first = game.full().actions().next().unwrap();
    let seat = again.to_act().unwrap();
    act(&mut again, seat, first);
    assert_eq!(ann(Bonus::PagatUltimo), SAY[0]);
}
