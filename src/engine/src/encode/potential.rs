//! The potential of reward shaping (spec 038, readings 6 and 7; D271, D274,
//! D275). For training only: it reads the true teams.
//!
//! The lead L of the declarer's side is half of (its card points − the other
//! side's card points), from completed tricks only, each card worth its value
//! − 2/3 as `points.rs` counts, not rounded. The discard and the talon are not
//! in it. L is 0 in klop, berač, odprti berač, valat and barvni valat, where
//! card points do not decide the score.
//!
//! The potential of a seat is the difference part's formula applied to the
//! running lead: the seats of the declarer's side enter L, the others 0;
//! then own − mean of the other three. With a partner that is ±(2/3)·L; in
//! a solo the declarer gets L and each defender −L/3. It is in points;
//! the trainer multiplies by w / 50. The four potentials sum to zero.
//!
//! Under the rules (spec 036, reading 18): the lead is not rounded, so S25
//! changes nothing. Under S26 b the partner enters L / 2, as it writes half.
//! Solo brez counts its lead under both values of S31.

use crate::contract::Contract;
use crate::deal::Seat;
use crate::game::Game;
use crate::points::thirds;
use crate::rules::PartnerShare;

/// Card points decide the score of the contract.
pub fn counts_card_points(contract: Contract) -> bool {
    !matches!(
        contract,
        Contract::Klop
            | Contract::Berac
            | Contract::OdprtiBerac
            | Contract::BarvniValat
            | Contract::Valat
    )
}

/// The lead L of the declarer's side, in sixths of a point (an integer),
/// or 0 where card points do not count.
pub fn declarer_lead_sixths(game: &Game) -> i32 {
    let public = game.public();
    let Some(contract) = public.contract() else {
        return 0;
    };
    if !counts_card_points(contract) || public.declarer().is_none() {
        return 0;
    }
    let full = game.full();
    let mut lead = 0i32; // declarer side minus other side, in thirds
    for trick in public.tricks() {
        let pile = trick.cards.iter().copied().collect();
        let t = i32::from(thirds(pile));
        if full.on_declarer_side(trick.winner) {
            lead += t;
        } else {
            lead -= t;
        }
    }
    // L = (lead / 3) / 2 points = lead / 6 points: `lead` in thirds is L
    // in sixths.
    lead
}

/// The potential of `seat` in points (before w / 50).
pub fn potential(game: &Game, seat: Seat) -> f32 {
    let l = f64::from(declarer_lead_sixths(game)) / 6.0;
    if l == 0.0 {
        return 0.0;
    }
    let full = game.full();
    let declarer = game.public().declarer();
    let partner_share = match game.public().rules().partner_share {
        PartnerShare::Same => 1.0,
        PartnerShare::Half => 0.5,
    };
    let entry = |s: Seat| {
        if Some(s) == declarer {
            l
        } else if full.on_declarer_side(s) {
            l * partner_share
        } else {
            0.0
        }
    };
    let total: f64 = Seat::ALL.iter().map(|&s| entry(s)).sum();
    let own = entry(seat);
    (own - (total - own) / 3.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cardset::CardSet;

    /// Plays a seeded game until `stop` says so. Bidding: the first seat
    /// that can bids one of tri to solo ena (chosen by the seed), the rest
    /// pass; other phases: a legal action at a seeded position, with
    /// announcements, kontra and barvni valat skipped.
    fn play_until(seed: u64, stop: impl Fn(&Game) -> bool) -> Game {
        let targets = [
            Contract::Tri,
            Contract::Dve,
            Contract::Ena,
            Contract::SoloTri,
            Contract::SoloDve,
            Contract::SoloEna,
        ];
        play_until_with(seed, targets[(seed % 6) as usize], stop)
    }

    /// As `play_until`, with the contract to bid given. Klop comes when all
    /// pass and forehand names it.
    fn play_until_with(seed: u64, want: Contract, stop: impl Fn(&Game) -> bool) -> Game {
        use crate::Action;
        let mut g = Game::from_seed(seed, Seat::ALL[(seed % 4) as usize]);
        let mut step = 0usize;
        while g.phase() != crate::Phase::Over && !stop(&g) {
            let legal: Vec<Action> = g.legal_actions().iter().collect();
            let pick = match g.phase() {
                crate::Phase::Bidding | crate::Phase::ContractChoice => {
                    if legal.contains(&Action::Bid(want)) {
                        Action::Bid(want)
                    } else if legal.contains(&Action::Pass) {
                        Action::Pass
                    } else {
                        legal[0]
                    }
                }
                crate::Phase::Announcements => {
                    if legal.contains(&Action::Done) {
                        Action::Done
                    } else {
                        legal[0]
                    }
                }
                _ => legal[(seed as usize).wrapping_mul(31).wrapping_add(step * 7) % legal.len()],
            };
            g.apply(pick).unwrap();
            step += 1;
        }
        g
    }

    /// The lead by another path: the piles each seat has won.
    fn lead_by_piles(game: &Game) -> i32 {
        let full = game.full();
        let public = game.public();
        let mut lead = 0i32;
        for s in Seat::ALL {
            let pile: CardSet = public.tricks_won(s);
            let t = i32::from(thirds(pile));
            lead += if full.on_declarer_side(s) { t } else { -t };
        }
        lead
    }

    #[test]
    fn the_lead_matches_the_won_piles_and_the_potentials_sum_to_zero() {
        let mut checked = 0;
        for seed in 0..400u64 {
            let g = play_until(seed, |_| false);
            let Some(c) = g.public().contract() else {
                continue;
            };
            for k in 0..=12usize {
                let g = play_until(seed, |g| g.public().tricks().len() >= k);
                let p: Vec<f32> = Seat::ALL.iter().map(|&s| potential(&g, s)).collect();
                assert!(p.iter().sum::<f32>().abs() < 1e-4, "seed {seed}: {p:?}");
                if counts_card_points(c) && g.public().declarer().is_some() {
                    assert_eq!(
                        declarer_lead_sixths(&g),
                        lead_by_piles(&g),
                        "seed {seed}, trick {k}"
                    );
                    checked += 1;
                } else {
                    assert!(p.iter().all(|&x| x == 0.0), "{c:?}");
                }
                if k == 0 {
                    assert!(p.iter().all(|&x| x == 0.0));
                }
            }
        }
        assert!(checked > 100, "{checked}");
    }

    #[test]
    fn partner_and_solo_shares() {
        let mut partner = 0;
        let mut solo = 0;
        for seed in 0..600u64 {
            let g = play_until(seed, |g| g.public().tricks().len() >= 6);
            let l = f64::from(declarer_lead_sixths(&g)) / 6.0;
            if l == 0.0 {
                continue;
            }
            let full = g.full();
            let side: Vec<bool> = Seat::ALL
                .iter()
                .map(|&s| full.on_declarer_side(s))
                .collect();
            let n = side.iter().filter(|&&x| x).count();
            for (i, &s) in Seat::ALL.iter().enumerate() {
                let want = match (n, side[i]) {
                    (2, true) => 2.0 * l / 3.0,
                    (2, false) => -2.0 * l / 3.0,
                    (1, true) => l,
                    (1, false) => -l / 3.0,
                    _ => unreachable!(),
                };
                assert!((f64::from(potential(&g, s)) - want).abs() < 1e-4);
            }
            if n == 2 {
                partner += 1;
            } else {
                solo += 1;
            }
        }
        assert!(partner > 10 && solo > 3, "{partner} {solo}");
    }

    /// The lead counted by hand: each card's value from its face (pagat,
    /// mond, škis and kings 5, queens 4, cavaliers 3, jacks 2, the rest 1),
    /// minus 2/3, summed over the completed tricks by the side of the
    /// seat that won each, with the partner found from the dealt hands.
    /// No code of `points.rs` or `on_declarer_side` is used.
    fn lead_by_hand(seed: u64, game: &Game) -> i32 {
        use crate::{Face, Rank};
        let dealt = Game::from_seed(seed, Seat::ALL[(seed % 4) as usize]);
        let declarer = game.public().declarer().unwrap();
        let partner = game.public().called_king().and_then(|king| {
            Seat::ALL
                .into_iter()
                .find(|&s| s != declarer && dealt.full().hand(s).contains(king))
        });
        let side = |s: Seat| s == declarer || Some(s) == partner;
        let mut lead = 0i32;
        for trick in game.public().tricks() {
            let t: i32 = trick
                .cards
                .iter()
                .map(|card| {
                    let value = match card.face() {
                        Face::Skis | Face::Tarok(1 | 21) => 5,
                        Face::Court(_, Rank::Kralj) => 5,
                        Face::Court(_, Rank::Dama) => 4,
                        Face::Court(_, Rank::Kaval) => 3,
                        Face::Court(_, Rank::Fant) => 2,
                        _ => 1,
                    };
                    3 * value - 2
                })
                .sum();
            lead += if side(trick.winner) { t } else { -t };
        }
        lead
    }

    /// Spec 038, criterion 6: after each trick the lead matches a count by
    /// hand, for all four seats; the discard and the talon are left out.
    #[test]
    fn the_lead_matches_a_count_by_hand_after_each_trick() {
        let mut checked = 0;
        for seed in 0..300u64 {
            for want in [
                Contract::Tri,
                Contract::Dve,
                Contract::Ena,
                Contract::SoloTri,
            ] {
                for k in [1usize, 4, 8, 12] {
                    let g = play_until_with(seed, want, |g| g.public().tricks().len() >= k);
                    if g.public().contract() != Some(want) || g.public().tricks().len() < k {
                        continue;
                    }
                    assert_eq!(
                        declarer_lead_sixths(&g),
                        lead_by_hand(seed, &g),
                        "seed {seed} {want:?} trick {k}"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 400, "{checked}");
    }

    /// Spec 038, criterion 6: zero in every contract where card points do
    /// not decide the score, after every trick. Solo brez counts.
    #[test]
    fn zero_where_card_points_do_not_count() {
        let mut reached = std::collections::HashMap::new();
        for seed in 0..300u64 {
            for want in [
                Contract::Klop,
                Contract::Berac,
                Contract::Valat,
                Contract::SoloBrez,
            ] {
                let full = play_until_with(seed, want, |_| false);
                if full.public().contract() != Some(want) {
                    continue;
                }
                let tricks = full.public().tricks().len();
                for k in 1..=tricks {
                    let g = play_until_with(seed, want, |g| g.public().tricks().len() >= k);
                    let p: Vec<f32> = Seat::ALL.iter().map(|&s| potential(&g, s)).collect();
                    if want == Contract::SoloBrez {
                        if declarer_lead_sixths(&g) != 0 {
                            *reached.entry("solo brez, not zero").or_insert(0) += 1;
                        }
                    } else {
                        assert!(
                            p.iter().all(|&x| x == 0.0),
                            "seed {seed} {want:?} trick {k}: {p:?}"
                        );
                        assert_eq!(declarer_lead_sixths(&g), 0);
                    }
                }
                *reached
                    .entry(format!("{want:?}").leak() as &str)
                    .or_insert(0) += usize::from(tricks > 0);
            }
        }
        for name in ["Klop", "Berac", "Valat", "solo brez, not zero"] {
            assert!(
                reached.get(name).copied().unwrap_or(0) > 3,
                "{name}: {reached:?}"
            );
        }
    }

    /// Spec 038, criterion 6: while the partner is hidden, the true teams
    /// count. The partner, found from the dealt hands, gets the declarer's
    /// share; the two others get the opposite.
    #[test]
    fn the_true_teams_count_while_the_partner_is_hidden() {
        use crate::game::PublicPartner;
        let mut checked = 0;
        for seed in 0..400u64 {
            for want in [Contract::Tri, Contract::Dve, Contract::Ena] {
                for k in [2usize, 4, 6] {
                    let g = play_until_with(seed, want, |g| g.public().tricks().len() >= k);
                    if g.public().contract() != Some(want)
                        || g.public().partner() != PublicPartner::NotKnown
                        || declarer_lead_sixths(&g) == 0
                    {
                        continue;
                    }
                    let dealt = Game::from_seed(seed, Seat::ALL[(seed % 4) as usize]);
                    let declarer = g.public().declarer().unwrap();
                    let king = g.public().called_king().unwrap();
                    let Some(partner) = Seat::ALL
                        .into_iter()
                        .find(|&s| s != declarer && dealt.full().hand(s).contains(king))
                    else {
                        continue; // the declarer holds the king or it lies in the talon
                    };
                    let l = f64::from(declarer_lead_sixths(&g)) / 6.0;
                    for s in Seat::ALL {
                        let want_p = if s == declarer || s == partner {
                            2.0 * l / 3.0
                        } else {
                            -2.0 * l / 3.0
                        };
                        assert!(
                            (f64::from(potential(&g, s)) - want_p).abs() < 1e-4,
                            "seed {seed} seat {s:?}"
                        );
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked > 30, "{checked}");
    }
}
