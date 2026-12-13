//! Spec 033, criteria 1 to 3: the redraw of hidden cards. Written from the
//! criteria before the code (D73), and widened after the review pass found
//! that the first version kept the true split of the taken packet between
//! the declarer's hand and the discards.
//!
//! What the seat knows is checked through the engine's own encoding of the
//! seat's view (`encode::observe`), not through a copy of the module's rule.
//! The draw is checked against `redraw_by_rejection`, which applies no rule
//! of its own and keeps a shuffle only if the engine replays the game.

#![allow(clippy::needless_range_loop)]

use std::collections::BTreeSet;

use tarok_bots::redraw::{Redrawer, hidden, redraw, redraw_by_rejection};
use tarok_bots::{BotKind, Key, Letter, view::BotView};
use tarok_engine::encode::inference::{shown_voids, suit_cards};
use tarok_engine::encode::observe;
use tarok_engine::{Card, CardSet, Deal, Game, Phase, Rules, Seat};

/// A game of `kind` in all four seats from `seed`, stopped after `steps`
/// actions (or at its end).
fn position_with(kind: BotKind, rules: Rules, seed: u64, steps: usize) -> Game {
    let deal = Deal::from_seed(seed);
    let dealer = Seat::ALL[(seed % 4) as usize];
    let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
    let mut bots: Vec<_> = (0..4)
        .map(|seat| {
            kind.make(Key {
                seed,
                deal: 0,
                seat,
                letter: Letter::A,
            })
        })
        .collect();
    for _ in 0..steps {
        if game.phase() == Phase::Over {
            break;
        }
        let seat = game.to_act().unwrap();
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let action = bots[seat.index()].act(&view).action;
        game.apply(action).unwrap();
    }
    game
}

fn position(seed: u64, steps: usize) -> Game {
    position_with(BotKind::RuleV0, Rules::DEFAULT, seed, steps)
}

/// Positions at every phase: rule-v0 (the normal contracts), random play
/// (berač, solo brez, valat and the rest), and random play with the switch
/// for odprti berač and barvni valat on.
fn positions() -> Vec<Game> {
    let extra = Rules {
        extra_contracts: true,
        ..Rules::DEFAULT
    };
    let mut out = Vec::new();
    for seed in 0..2_500u64 {
        for n in [3usize, 12, 25, 45] {
            let steps = n + (seed % 7) as usize;
            out.push(position(330_000 + seed, steps));
            if seed < 600 {
                out.push(position_with(
                    BotKind::Random,
                    Rules::DEFAULT,
                    340_000 + seed,
                    steps,
                ));
            }
            if seed < 300 {
                out.push(position_with(BotKind::Random, extra, 350_000 + seed, steps));
            }
        }
    }
    out.retain(|g| g.phase() != Phase::Over);
    out
}

/// The parts of the seat's observation that the seat sees.
fn view(game: &Game, seat: Seat) -> (Vec<[i16; 5]>, Vec<f32>, Vec<bool>) {
    let o = observe(game, seat);
    (o.tokens, o.state, o.mask)
}

#[test]
fn c01_a_redrawn_game_looks_the_same_to_the_seat_and_replays() {
    let games = positions();
    let mut phases = BTreeSet::new();
    let mut contracts = BTreeSet::new();
    let mut packet_hidden = 0;
    let mut talon_hidden = 0;
    for (i, game) in games.iter().enumerate() {
        let seat = game.to_act().unwrap();
        let new = redraw(game, seat, i as u64).expect("a redraw").game;
        phases.insert(format!("{:?}", game.phase()));
        if let Some(c) = game.public().contract() {
            contracts.insert(c.to_string());
        }
        let taken = game.public().taken_cards();
        packet_hidden += usize::from(!(hidden(game, seat) & taken).is_empty());
        talon_hidden += usize::from(
            !(hidden(game, seat) & (game.full().talon().into_iter().collect::<CardSet>() - taken))
                .is_empty(),
        );
        assert_eq!(new.phase(), game.phase());
        assert_eq!(new.to_act(), game.to_act());
        assert_eq!(new.public().events(), game.public().events());
        assert_eq!(new.legal_actions(), game.legal_actions());
        assert_eq!(new.private(seat).hand(), game.private(seat).hand());
        assert_eq!(new.private(seat).discards(), game.private(seat).discards());
        assert!(view(&new, seat) == view(game, seat), "position {i}");
        for s in Seat::ALL {
            assert_eq!(new.full().hand(s).len(), game.full().hand(s).len());
        }
    }
    assert!(games.len() >= 10_000, "{} positions", games.len());
    assert!(phases.len() >= 6, "{phases:?}");
    for c in [
        "klop",
        "tri",
        "dve",
        "ena",
        "berac",
        "solo brez",
        "valat",
        "odprti berac",
    ] {
        assert!(contracts.contains(c), "no {c} in {contracts:?}");
    }
    assert!(
        packet_hidden >= 500,
        "{packet_hidden} with a hidden packet card"
    );
    assert!(
        talon_hidden >= 1_000,
        "{talon_hidden} with a hidden talon card"
    );
}

#[test]
fn c01_the_split_of_the_taken_packet_is_not_kept() {
    // The case the review found: tri, declarer seat 3, packet {škis, karo
    // 4, pik fant}; the declarer put pik fant down and kept karo 4. Seat 0
    // knows neither. Both must happen in its redraws.
    // rule-v0 in all seats, dealer seat 2, up to the round of announcements.
    let game = (0..80)
        .map(|n| position(500_002, n))
        .find(|g| g.phase() == Phase::Announcements)
        .expect("the round of announcements");
    let declarer = game.public().declarer().unwrap();
    let packet = game.public().taken_cards();
    let true_discards = game.full().discards() & packet;
    assert!(
        !true_discards.is_empty(),
        "the case needs a packet card put down"
    );
    let seat = Seat::ALL[0];
    assert_ne!(seat, declarer);
    let mut r = Redrawer::new(&game, seat);
    // Per card of the packet that may be put down: kept, put down.
    let free = packet - CardSet::TAROKS - tarok_engine::talon::NEVER_DISCARDED;
    assert!(free.len() >= 2, "{free:?}");
    let mut counts = [[0u32; 2]; 54];
    for i in 0..400 {
        let g = r.draw(i).unwrap().game;
        for card in free {
            let down = !g.full().hand(declarer).contains(card);
            if down {
                assert!(
                    g.full().discards().contains(card),
                    "{card:?} left the declarer"
                );
            }
            counts[card.index() as usize][usize::from(down)] += 1;
        }
    }
    for card in free {
        let [kept, down] = counts[card.index() as usize];
        assert!(
            kept > 50 && down > 50,
            "{card:?}: kept {kept}, put down {down}"
        );
    }
}

#[test]
fn c02_the_redraw_is_fair_before_the_first_trick() {
    // In the bidding every hidden card lies in each other seat with chance
    // 12/42 and in the talon with 6/42. Seat to act, one position.
    let game = position(331_000, 1);
    let seat = game.to_act().unwrap();
    let hide = CardSet::FULL - game.private(seat).hand();
    assert_eq!(hide.len(), 42);
    let talon_slots: CardSet = game.full().talon().into_iter().collect();
    assert_eq!((hide & talon_slots).len(), 6);
    let n = 40_000u64;
    let mut counts = [[0u32; 5]; 54];
    let mut r = Redrawer::new(&game, seat);
    for i in 0..n {
        let new = r.draw(i).unwrap().game;
        for s in Seat::ALL {
            for card in new.full().hand(s) & hide {
                counts[card.index() as usize][s.index()] += 1;
            }
        }
        for card in new.full().talon() {
            counts[card.index() as usize][4] += 1;
        }
    }
    for card in hide {
        for place in 0..5 {
            if place == seat.index() {
                continue;
            }
            let want = if place == 4 { 6.0 / 42.0 } else { 12.0 / 42.0 };
            let share = f64::from(counts[card.index() as usize][place]) / n as f64;
            assert!(
                (share - want).abs() < 0.01,
                "{card:?} in {place}: {share:.4}"
            );
        }
    }
}

#[test]
fn c02_ten_thousand_early_positions_share_by_counting() {
    // Criterion 2 as written: 10,000 positions before the talon is turned
    // up. There every hidden card may lie in every hidden
    // place, so by counting it lies in a place with chance room / hidden.
    // Per card and seat, the summed indicator against the summed chance.
    let mut seen = [[0f64; 4]; 54];
    let mut want = [[0f64; 4]; 54];
    let mut weight = [0f64; 54];
    let mut count = 0;
    for seed in 0..20_000u64 {
        let game = position(360_000 + seed, (seed % 9) as usize);
        if !matches!(
            game.phase(),
            Phase::Bidding | Phase::ContractChoice | Phase::KingCall
        ) {
            continue;
        }
        count += 1;
        let seat = game.to_act().unwrap();
        let hide = hidden(&game, seat);
        // Four redraws per position: with one, a cell's standard error is
        // about half a point, and 216 cells would cross 1 point by chance.
        let mut r = Redrawer::new(&game, seat);
        for j in 0..4 {
            let new = r.draw(seed * 4 + j).unwrap().game;
            for card in hide {
                weight[card.index() as usize] += 1.0;
                for s in Seat::ALL {
                    let room = (game.full().hand(s) & hide).len();
                    want[card.index() as usize][s.index()] +=
                        f64::from(room) / f64::from(hide.len());
                    if new.full().hand(s).contains(card) {
                        seen[card.index() as usize][s.index()] += 1.0;
                    }
                }
            }
        }
        if count == 10_000 {
            break;
        }
    }
    assert_eq!(count, 10_000);
    for card in Card::all() {
        let w = weight[card.index() as usize];
        for s in 0..4 {
            let d = (seen[card.index() as usize][s] - want[card.index() as usize][s]) / w;
            assert!(d.abs() < 0.01, "{card:?} seat {s}: {d:+.4}");
        }
    }
}

/// Per (card, place): the share in `n` draws of the sampler against `n`
/// draws of the rejection reference, within 5 standard errors.
fn agrees_with_rejection(game: &Game, n: u32) {
    let seat = game.to_act().unwrap();
    let hide = hidden(game, seat);
    let declarer = game.public().declarer();
    let place = |g: &Game, card: Card| -> usize {
        Seat::ALL
            .iter()
            .position(|&s| g.full().hand(s).contains(card))
            .unwrap_or(if g.full().discards().contains(card) {
                4
            } else {
                5
            })
    };
    let mut a = vec![[0u32; 6]; 54];
    let mut b = vec![[0u32; 6]; 54];
    let mut r = Redrawer::new(game, seat);
    for i in 0..n {
        let g = r.draw(u64::from(i)).unwrap().game;
        for card in hide {
            a[card.index() as usize][place(&g, card)] += 1;
        }
        let g = redraw_by_rejection(game, seat, u64::from(i), 1_000_000)
            .unwrap()
            .game;
        for card in hide {
            b[card.index() as usize][place(&g, card)] += 1;
        }
    }
    let n = f64::from(n);
    for card in hide {
        for p in 0..6 {
            let pa = f64::from(a[card.index() as usize][p]) / n;
            let pb = f64::from(b[card.index() as usize][p]) / n;
            let pm = (pa + pb) / 2.0;
            let se = (2.0 * pm * (1.0 - pm) / n).sqrt().max(1.0 / n);
            assert!(
                (pa - pb).abs() <= 5.0 * se,
                "{card:?} place {p} (declarer {declarer:?}): {pa:.3} against {pb:.3}"
            );
        }
    }
}

#[test]
fn c02_the_draw_matches_the_rejection_reference_after_the_talon() {
    // Positions in the round of announcements seen by an opponent, with
    // packet cards hidden: the split between the declarer's hand and the
    // discards must come out as the engine's own rejection gives it.
    let mut done = 0;
    for seed in 0..400u64 {
        // The first turn in the round of announcements that is not the
        // declarer's and has a packet card hidden.
        let Some(game) = (10..40).map(|n| position(370_000 + seed, n)).find(|g| {
            g.phase() == Phase::Announcements
                && !(hidden(g, g.to_act().unwrap()) & g.public().taken_cards()).is_empty()
        }) else {
            continue;
        };
        agrees_with_rejection(&game, 1_500);
        done += 1;
        if done == 4 {
            break;
        }
    }
    assert_eq!(done, 4);
}

#[test]
fn c03_the_draw_matches_the_rejection_reference_late_in_the_play() {
    // The positions where the first version's fallback was biased by up to
    // 21 percentage points: several seats with shown voids.
    for (seed, steps) in [(330_060u64, 29usize), (330_101, 45), (330_003, 45)] {
        let game = position(seed, steps);
        assert_eq!(game.phase(), Phase::Play, "{seed}");
        agrees_with_rejection(&game, 1_500);
    }
}

#[test]
fn c03_a_seat_known_void_in_a_suit_never_gets_it() {
    let mut checked = 0;
    for seed in 0..400u64 {
        for steps in [40usize, 55, 70] {
            let game = position(332_000 + seed, steps);
            if game.phase() != Phase::Play {
                continue;
            }
            let seat = game.to_act().unwrap();
            let voids = shown_voids(&game);
            if !(0..4).any(|s| s != seat.index() && voids[s].iter().any(|&x| x)) {
                continue;
            }
            let mut r = Redrawer::new(&game, seat);
            for i in 0..20 {
                let new = r.draw(seed * 100 + i).unwrap().game;
                for s in Seat::ALL {
                    if s == seat {
                        continue;
                    }
                    for k in 0..5 {
                        if voids[s.index()][k] {
                            let held = new.full().hand(s) & suit_cards(k);
                            assert!(held.is_empty(), "{s:?} void {k} holds {held:?}");
                        }
                    }
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 1_000, "{checked} redraws with a known void");
}

#[test]
fn c01_the_same_stream_gives_the_same_draw() {
    let game = position(333_000, 40);
    let seat = game.to_act().unwrap();
    let a = redraw(&game, seat, 77).unwrap().deal;
    let b = redraw(&game, seat, 77).unwrap().deal;
    let c = redraw(&game, seat, 78).unwrap().deal;
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn c01_every_seat_redraws_along_whole_deals_of_every_contract() {
    // Found by the second review pass: in klop and berač the duty to beat
    // and the pagat rule rule out cards, and without them late positions ran
    // out of tries. Every seat: at every step of klop and berač play, at
    // every sixth step otherwise. 1,500 random deals.
    let extra = Rules {
        extra_contracts: true,
        ..Rules::DEFAULT
    };
    let mut redraws = 0u64;
    let mut most = 0;
    let mut negative = 0u64;
    for seed in 0..1_500u64 {
        let rules = if seed % 2 == 0 { Rules::DEFAULT } else { extra };
        let mut steps = 0;
        loop {
            let game = position_with(BotKind::Random, rules, 610_000 + seed, steps);
            if game.phase() == Phase::Over {
                break;
            }
            let neg = game.public().contract().is_some_and(|c| c.is_negative())
                && game.phase() == Phase::Play;
            if !neg && steps % 6 != 0 {
                steps += 1;
                continue;
            }
            for seat in Seat::ALL {
                let r = Redrawer::new(&game, seat)
                    .draw(seed * 1_000 + steps as u64)
                    .unwrap_or_else(|_| panic!("no draw: seed {seed}, step {steps}, {seat:?}"));
                most = most.max(r.tries);
                redraws += 1;
                negative += u64::from(neg);
            }
            steps += 1;
        }
    }
    eprintln!("{redraws} redraws, {negative} in klop or berač play, most tries {most}");
    assert!(negative > 2_000, "{negative}");
    assert!(most <= 20, "{most} tries");
}

/// FNV-1a over the redrawn deals: each hand's bits and the talon's cards
/// in order.
fn fnv(hash: &mut u64, x: u64) {
    for b in x.to_le_bytes() {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
}

/// The draws of the positions of [`positions`]: the seat to act with
/// stream i, and every fifth position one more seat with stream i + 7.
fn fingerprint_of_draws() -> (u64, usize) {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    let mut n = 0;
    for (i, game) in positions().iter().enumerate() {
        let mut seats = vec![(game.to_act().unwrap(), i as u64)];
        if i % 5 == 0 {
            seats.push((Seat::ALL[(i / 5) % 4], i as u64 + 7));
        }
        for (seat, stream) in seats {
            let deal = Redrawer::new(game, seat).draw(stream).expect("a draw").deal;
            for hand in deal.hands() {
                fnv(&mut hash, hand.bits());
            }
            for card in deal.talon() {
                fnv(&mut hash, u64::from(card.index()));
            }
            n += 1;
        }
    }
    (hash, n)
}

/// Spec 033, criterion 16 (the playout bot redraws from its own view): the
/// redraw was rebuilt to read only the seat's public and private views.
/// The draws must stay the same as those of the first version, so the
/// results of E7 and spec 038 part 1 are reproduced. The fingerprint was
/// taken from the first version before the change.
#[test]
fn c16_the_redraw_from_the_view_keeps_the_draws_of_the_first_version() {
    let (hash, n) = fingerprint_of_draws();
    eprintln!("{n} draws, fingerprint {hash:#018x}");
    assert!(n >= 12_000, "{n}");
    assert_eq!(hash, FIRST_VERSION_FINGERPRINT, "{n} draws");
}

const FIRST_VERSION_FINGERPRINT: u64 = 0x8996_daa3_c0f8_1b04;

/// Spec 033, criterion 16: the playout bot redraws from its own view. Two
/// true games that look the same to the seat (two cards it cannot see
/// swapped in the deal) give the same draws from the seat's views.
#[cfg(feature = "arena")]
#[test]
fn c16_the_redraw_from_a_view_does_not_depend_on_cards_the_seat_cannot_see() {
    use tarok_bots::team_play::start_deal;
    let mut compared = 0;
    let mut phases = BTreeSet::new();
    for (i, game) in positions().iter().enumerate().step_by(3) {
        let seat = Seat::ALL[i % 4];
        let deal = start_deal(game);
        let hide: Vec<Card> = hidden(game, seat).iter().collect();
        if hide.len() < 2 {
            continue;
        }
        let x = hide[i % hide.len()];
        let y = hide[(i / 7 + 1 + i % (hide.len() - 1)) % hide.len()];
        if x == y {
            continue;
        }
        let swap = |c: Card| {
            if c == x {
                y
            } else if c == y {
                x
            } else {
                c
            }
        };
        let hands = deal
            .hands()
            .map(|h| h.iter().map(swap).collect::<CardSet>());
        let Ok(other_deal) = Deal::new(hands, deal.talon().map(swap)) else {
            continue;
        };
        let p = game.public();
        let mut other = Game::with_rules(&other_deal, p.dealer(), p.radelci(), p.rules());
        let replayed = game.full().actions().all(|a| other.apply(a).is_ok());
        if !replayed
            || other.public().events() != p.events()
            || other.private(seat).hand() != game.private(seat).hand()
            || other.private(seat).discards() != game.private(seat).discards()
        {
            continue;
        }
        let mut a = Redrawer::from_view(game.public(), game.private(seat));
        let mut b = Redrawer::from_view(other.public(), other.private(seat));
        for stream in [i as u64, i as u64 + 1_000_003] {
            let (ra, rb) = (a.draw(stream), b.draw(stream));
            assert_eq!(
                ra.as_ref().map(|r| r.deal).ok(),
                rb.as_ref().map(|r| r.deal).ok(),
                "position {i}: swapping {x} and {y} changed the draw"
            );
            if let (Ok(ra), Ok(rb)) = (ra, rb) {
                assert_eq!(ra.game.public().events(), rb.game.public().events());
            }
        }
        phases.insert(format!("{:?}", game.phase()));
        compared += 1;
    }
    eprintln!("{compared} positions compared, phases {phases:?}");
    assert!(compared >= 2_000, "{compared}");
    assert!(phases.len() >= 6, "{phases:?}");
}
