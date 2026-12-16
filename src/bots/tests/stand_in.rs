//! Spec 029, criteria 2 to 5: the stand-in deal of an entered deal. Written
//! from the criteria before the code (D73).
//!
//! A true deal is played by bots. What one seat sees of it is turned into
//! entries, card by card, and entered. The network's input at each of that
//! seat's decisions must be the same, bit for bit, as on the true deal.

use std::collections::{BTreeMap, BTreeSet};

use tarok_bots::redraw::{Redrawer, hidden};
use tarok_bots::stand_in::{Entry, Refusal, StandIn, Turn};
use tarok_bots::{BotKind, Key, Letter, view::BotView};
use tarok_engine::encode::inference::suit_cards;
use tarok_engine::encode::observe;
use tarok_engine::record::Record;
use tarok_engine::{Action, Card, CardSet, Contract, Deal, EventKind, Game, Phase, Rules, Seat};

/// A finished deal by four bots, and its start.
fn played(kind: BotKind, rules: Rules, radelci: [u8; 4], seed: u64) -> (Game, Game) {
    let deal = Deal::from_seed(seed);
    let dealer = Seat::ALL[(seed % 4) as usize];
    let start = Game::with_rules(&deal, dealer, radelci, rules);
    let mut game = start.clone();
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
    while let Some(seat) = game.to_act() {
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let action = bots[seat.index()].act(&view).action;
        game.apply(action).unwrap();
    }
    (start, game)
}

/// SplitMix64, for the choices below.
fn next(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Random play that ends in the contract `wanted` (klop: all pass), so that
/// every contract is there about as often.
fn steered(
    deal: &Deal,
    rules: Rules,
    radelci: [u8; 4],
    seed: u64,
    wanted: Contract,
) -> (Game, Game) {
    let dealer = Seat::ALL[(seed % 4) as usize];
    let start = Game::with_rules(deal, dealer, radelci, rules);
    let mut game = start.clone();
    let mut x = seed;
    let raise = wanted == Contract::BarvniValat;
    let wanted = if raise { Contract::SoloTri } else { wanted };
    while game.phase() != Phase::Over {
        let legal: Vec<Action> = game
            .legal_actions()
            .iter()
            .filter(|a| !matches!(a, Action::Bid(c) if *c > wanted))
            .collect();
        let pick = |x: &mut u64| legal[(next(x) % legal.len() as u64) as usize];
        let mut action = pick(&mut x);
        if game.phase() == Phase::ContractChoice {
            action = Action::Bid(wanted);
        }
        if game.phase() == Phase::Announcements {
            // Mostly quiet, or the round takes long.
            if !next(&mut x).is_multiple_of(4) {
                action = Action::Done;
            }
            if raise && legal.contains(&Action::BarvniValat) {
                action = Action::BarvniValat;
            }
        }
        game.apply(action).unwrap();
    }
    (start, game)
}

/// A deal whose seat 0 has taroks and kings only: under S14 b it has to put
/// taroks down.
fn all_taroks(seed: u64) -> Deal {
    let deck = tarok_engine::shuffled_deck(seed);
    let free = |c: &Card| c.is_tarok() || tarok_engine::talon::KINGS.contains(*c);
    let strong: Vec<Card> = deck.iter().copied().filter(free).take(12).collect();
    let mut rest = deck.into_iter().filter(|c| !strong.contains(c));
    let mut hands = [strong.iter().copied().collect::<CardSet>(); 4];
    for hand in &mut hands[1..] {
        *hand = rest.by_ref().take(12).collect();
    }
    let talon: Vec<Card> = rest.collect();
    Deal::new(hands, talon.try_into().unwrap()).unwrap()
}

/// 1,000 deals: rule bots, and random play over every contract; four sets
/// of rules with the switch for the extra contracts; radelci. One in ten
/// has a declarer of taroks and kings only.
fn deals() -> Vec<(Game, Game)> {
    (0..1_000u64)
        .map(|n| {
            let name = Rules::PRESETS[(n / 13 % 4) as usize];
            let radelci = if n % 3 == 0 { [0; 4] } else { [1, 0, 2, 1] };
            let seed = 910_000 + n;
            if n % 10 == 0 {
                // Seat 0 is forehand: the dealer is seat 3.
                let rules = Rules::preset("majority").unwrap();
                let low = [Contract::Tri, Contract::Dve, Contract::Ena];
                return steered(
                    &all_taroks(seed),
                    rules,
                    radelci,
                    seed / 4 * 4 + 3,
                    low[(n / 10 % 3) as usize],
                );
            }
            let mut rules = Rules::preset(name).unwrap();
            if n % 4 == 1 {
                return played(BotKind::RuleV0, rules, radelci, seed);
            }
            let wanted = Contract::ALL[(n / 2 % Contract::ALL.len() as u64) as usize];
            rules.extra_contracts |=
                matches!(wanted, Contract::OdprtiBerac | Contract::BarvniValat);
            steered(&Deal::from_seed(seed), rules, radelci, seed, wanted)
        })
        .collect()
}

/// What `me` sees after the true game went from `before` to `after` by
/// `action`: the entries, in order.
fn entries(before: &Game, action: Action, after: &Game, me: Seat) -> Vec<Entry> {
    let seat = before.to_act().unwrap();
    let mut out = Vec::new();
    match action {
        Action::Discard(card) if seat != me => {
            if card.is_tarok() {
                out.push(Entry::Shown(card));
            }
            if after.phase() != Phase::Discard {
                let shown = after.public().shown_discards().len() as usize;
                if shown < after.public().discards_made() {
                    out.push(Entry::NoMoreShown);
                }
            }
        }
        _ => out.push(Entry::Act { seat, action }),
    }
    for event in &after.public().events()[before.public().events().len()..] {
        match event.kind {
            EventKind::TalonShown(card) | EventKind::KlopTalon(card) => {
                out.push(Entry::Talon(card))
            }
            EventKind::HandShown if event.seat != Some(me) => {
                out.extend(after.public().shown_hand().unwrap().iter().map(Entry::Open));
            }
            _ => {}
        }
    }
    out
}

fn stand_in(start: &Game, me: Seat) -> StandIn {
    let p = start.public();
    StandIn::new(
        me,
        p.dealer(),
        start.private(me).hand(),
        p.radelci(),
        p.rules(),
    )
    .unwrap()
}

/// Enters `end` as `me` saw it. `at` is called before each action of the
/// true game, with the true game and the stand-in at the same point.
fn enter_all(
    start: &Game,
    end: &Game,
    me: Seat,
    mut at: impl FnMut(&Game, Action, &mut StandIn),
) -> StandIn {
    let mut own = stand_in(start, me);
    let mut game = start.clone();
    for action in end.full().actions() {
        at(&game, action, &mut own);
        let before = game.clone();
        game.apply(action).unwrap();
        for entry in entries(&before, action, &game, me) {
            own.enter(entry).unwrap_or_else(|e| {
                panic!("{entry:?} of {me:?} refused: {e:?}\n{:?}", own.entries())
            });
        }
    }
    assert_eq!(own.turn(), Turn::Over);
    own
}

#[test]
fn c02_the_encoding_is_that_of_the_true_deal_at_every_own_decision() {
    let mut contracts: BTreeMap<String, u32> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let (mut decisions, mut most) = (0u64, 0);
    for (n, (start, end)) in deals().iter().enumerate() {
        *contracts
            .entry(end.public().contract().unwrap().to_string())
            .or_default() += 1;
        let rules = end.public().rules();
        if end
            .public()
            .events()
            .iter()
            .any(|e| matches!(e.kind, EventKind::Kontra(_)))
        {
            seen.insert("kontra");
        }
        if !end.public().shown_discards().is_empty() {
            seen.insert(if rules.letter("S14") == Some('a') {
                "S14 a"
            } else {
                "S14 b"
            });
        }
        for me in Seat::ALL {
            let own = enter_all(start, end, me, |game, _, own| {
                if game.to_act() != Some(me) {
                    return;
                }
                assert_eq!(own.turn(), Turn::Act(me));
                let (a, b) = (observe(own.game(), me), observe(game, me));
                assert!(
                    a.tokens == b.tokens && a.state == b.state && a.mask == b.mask,
                    "deal {n}, {me:?}, {:?}",
                    game.phase()
                );
                decisions += 1;
            });
            most = most.max(own.most_tries());
            // Criterion 13: the score is the engine's on the true deal.
            let (a, b) = (own.game().score().unwrap(), end.score().unwrap());
            for s in Seat::ALL {
                assert_eq!(a.parts(s), b.parts(s), "deal {n}, {me:?}");
            }
            assert_eq!(
                (a.radelci_after(), a.declarer_won()),
                (b.radelci_after(), b.declarer_won())
            );
            // Criterion 14: the record replays, and the cards not marked as
            // unseen lie where they truly lay.
            let record = Record::of_entered(own.deal(), me, own.unseen(), own.game()).unwrap();
            assert_eq!(&record.replay().unwrap(), own.game());
            let truth = start.full().hands();
            for s in Seat::ALL {
                for card in own.deal().hand(s) - own.unseen() {
                    assert!(
                        truth[s.index()].contains(card),
                        "deal {n}, {me:?}: {card:?}"
                    );
                }
            }
            // A deal that ended early leaves cards nobody saw. Then only the
            // card points differ, and they count for nothing (D163).
            if end.public().tricks().len() == 12 {
                assert_eq!(a, b, "deal {n}, {me:?}");
            }
        }
    }
    eprintln!("{decisions} decisions, most tries {most}, {contracts:?}, {seen:?}");
    for c in Contract::ALL {
        assert!(contracts.contains_key(&c.to_string()), "no {c}");
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
    // Every rule is counted, so a drawn deal always replays.
    assert_eq!(most, 1);
}

#[test]
fn c03_an_entry_no_deal_fits_is_refused_and_names_the_others() {
    let (mut follows, mut twice, mut turns) = (0, 0, 0);
    for (start, end) in deals().iter().take(300) {
        let me = Seat::ALL[1];
        enter_all(start, end, me, |game, action, own| {
            let Turn::Act(seat) = own.turn() else { return };
            let before = own.clone();
            // Out of turn.
            if game.phase() == Phase::Bidding {
                let other = seat.next();
                let refused = own
                    .enter(Entry::Act {
                        seat: other,
                        action,
                    })
                    .unwrap_err();
                assert_eq!(refused, Refusal::OutOfTurn { next: seat });
                turns += 1;
            }
            if seat == me || game.phase() != Phase::Play {
                return;
            }
            // A card already played.
            let first = own.entries().iter().position(|e| {
                matches!(
                    e,
                    Entry::Act {
                        action: Action::Play(_),
                        ..
                    }
                )
            });
            if let Some(i) = first {
                let Entry::Act { action: again, .. } = own.entries()[i] else {
                    unreachable!()
                };
                match own
                    .enter(Entry::Act {
                        seat,
                        action: again,
                    })
                    .unwrap_err()
                {
                    Refusal::Contradicts { entries, .. } => {
                        assert!(entries.contains(&i), "{entries:?}")
                    }
                    e => panic!("{e:?}"),
                }
                twice += 1;
            }
            // A card of my own hand.
            let mine = game.private(me).hand().iter().next();
            if let Some(card) = mine {
                match own
                    .enter(Entry::Act {
                        seat,
                        action: Action::Play(card),
                    })
                    .unwrap_err()
                {
                    Refusal::Contradicts { own_hand, .. } => assert!(own_hand),
                    e => panic!("{e:?}"),
                }
            }
            // A seat that showed a void holds no card of the suit.
            for (i, entry) in before.entries().iter().enumerate() {
                let Entry::Act {
                    seat: s,
                    action: Action::Play(card),
                } = *entry
                else {
                    continue;
                };
                let led = led_of(before.entries(), i);
                let Some(suit) = led.and_then(Card::suit) else {
                    continue;
                };
                if s != seat || card.suit() == Some(suit) {
                    continue;
                }
                let gone = hidden(game, me);
                let Some(x) = (suit_cards(suit.index() as usize) & gone).iter().next() else {
                    continue;
                };
                match own
                    .enter(Entry::Act {
                        seat,
                        action: Action::Play(x),
                    })
                    .unwrap_err()
                {
                    Refusal::Contradicts { entries, .. } => {
                        assert!(
                            entries
                                .iter()
                                .any(|&e| plays_off(before.entries(), e, seat, x)
                                    || matches!(before.entries()[e], Entry::Open(_))),
                            "{entries:?}"
                        );
                    }
                    e => panic!("{e:?}"),
                }
                follows += 1;
            }
            // Nothing refused leaves a trace.
            assert_eq!(own.entries(), before.entries());
            assert_eq!(own.game(), before.game());
        });
    }
    eprintln!("{follows} void seats that follow, {twice} cards twice, {turns} bids out of turn");
    assert!(follows > 200 && twice > 1_000 && turns > 500);
}

/// The card led in the trick of entry `i`.
fn led_of(entries: &[Entry], i: usize) -> Option<Card> {
    let plays: Vec<(usize, Card)> = entries
        .iter()
        .enumerate()
        .filter_map(|(k, e)| match e {
            Entry::Act {
                action: Action::Play(card),
                ..
            } => Some((k, *card)),
            _ => None,
        })
        .collect();
    let at = plays.iter().position(|&(k, _)| k == i)?;
    (at % 4 != 0).then(|| plays[at - at % 4].1)
}

/// Entry `e` is a play of `seat` that shows it without `x`.
fn plays_off(entries: &[Entry], e: usize, seat: Seat, x: Card) -> bool {
    matches!(entries[e], Entry::Act { seat: s, action: Action::Play(_) } if s == seat)
        && led_of(entries, e).is_some_and(|led| led.suit() == x.suit() || x.is_tarok())
}

/// A suit with cards still out while every other seat is void in it: the
/// last void cannot be, and the answer names the two before it.
#[test]
fn c03_a_suit_still_out_while_all_are_void() {
    let (mut found, mut named) = (0, 0);
    for (start, end) in deals() {
        // No talon to hide a card in: the six normal contracts with the
        // talon shown, where I am the declarer and know the discards.
        let Some(me) = end.public().declarer() else {
            continue;
        };
        if !end.public().contract().unwrap().is_normal() {
            continue;
        }
        enter_all(&start, &end, me, |game, _, own| {
            let Turn::Act(seat) = own.turn() else { return };
            if game.phase() != Phase::Play || seat == me {
                return;
            }
            let trick = game.public().current_trick();
            let Some(suit) = trick.first().and_then(|c| c.suit()) else {
                return;
            };
            let out = suit_cards(suit.index() as usize) & hidden(game, me);
            if out.is_empty() {
                return;
            }
            let voids = tarok_engine::encode::inference::shown_voids(game);
            // A seat without cards left has no room for one.
            let left = |s: Seat| game.public().hand_size(s) > 0;
            let others = Seat::ALL
                .into_iter()
                .filter(|&s| s != me && s != seat && left(s));
            if !others
                .clone()
                .all(|s| voids[s.index()][suit.index() as usize])
            {
                return;
            }
            // `seat` now plays a tarok, so nobody is left for the suit.
            let Some(tarok) = (CardSet::TAROKS & hidden(game, me)).iter().next() else {
                return;
            };
            match own.enter(Entry::Act {
                seat,
                action: Action::Play(tarok),
            }) {
                Err(Refusal::Contradicts { entries, .. }) => {
                    assert!(!entries.is_empty());
                    // As a rule both voids are named. The set is a smallest
                    // one, so a seat whose cards are all known otherwise is
                    // left out.
                    let names = |s| {
                        entries.iter().any(
                            |&e| matches!(own.entries()[e], Entry::Act { seat: x, .. } if x == s),
                        )
                    };
                    named += u32::from(others.clone().all(names));
                    found += 1;
                }
                r => panic!("{r:?}"),
            }
        });
    }
    eprintln!("{found} suits left over, {named} with every void named");
    assert!(found >= 10 && named * 4 >= found * 3);
}

#[test]
fn c04_the_possible_cards_are_those_of_some_fitting_deal() {
    let (mut lists, mut cards) = (0u64, 0u64);
    for (n, (start, end)) in deals().iter().enumerate().take(250) {
        let me = Seat::ALL[n % 4];
        let mut step = 0;
        enter_all(start, end, me, |game, action, own| {
            let Turn::Act(seat) = own.turn() else { return };
            step += 1;
            if seat == me {
                return;
            }
            let possible = own.possible();
            assert!(possible.actions.contains(action), "{action:?} not offered");
            if game.phase() != Phase::Play {
                return;
            }
            let list: CardSet = possible
                .actions
                .iter()
                .filter_map(|a| match a {
                    Action::Play(card) => Some(card),
                    _ => None,
                })
                .collect();
            // None of what cannot be in that hand.
            assert!((list & (game.private(me).hand() | game.private(me).discards())).is_empty());
            for event in game.public().events() {
                if let EventKind::Play(card) | EventKind::DiscardShown(card) = event.kind {
                    assert!(!list.contains(card));
                }
            }
            if let Some(talon) = game.public().talon() {
                let left = talon.into_iter().collect::<CardSet>() - game.public().taken_cards();
                assert!((list & left).is_empty());
            }
            // Every card legal in a fitting deal, drawn without this module.
            // (That redraw does not model a tarok put down under S14 b.)
            let mut r = Redrawer::new(game, me);
            let forced = !game.public().shown_discards().is_empty()
                && game.public().rules().letter("S14") == Some('b');
            for i in 0..if forced { 0 } else { 30 } {
                let g = r.draw(i).unwrap().game;
                for a in g.legal_actions().iter() {
                    let Action::Play(card) = a else {
                        unreachable!()
                    };
                    assert!(
                        list.contains(card),
                        "deal {n}: {card:?} is legal in a fitting deal"
                    );
                }
            }
            // And no other: the list is what an entry accepts.
            if step % 5 == 0 {
                for card in Card::all() {
                    let mut copy = own.clone();
                    let ok = copy
                        .enter(Entry::Act {
                            seat,
                            action: Action::Play(card),
                        })
                        .is_ok();
                    assert_eq!(ok, list.contains(card), "deal {n}: {card:?}");
                }
            }
            lists += 1;
            cards += u64::from(list.len());
        });
    }
    eprintln!(
        "{lists} lists, {:.1} cards each",
        cards as f64 / lists as f64
    );
    assert!(lists > 5_000);
}

#[test]
fn c04_the_cards_to_enter_outside_the_play_are_offered() {
    // The talon, the shown discards, the open hand: the true card is in the
    // list, and the list is what an entry accepts.
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    for (n, (start, end)) in deals().iter().enumerate() {
        let me = Seat::ALL[n % 4];
        let mut own = stand_in(start, me);
        let mut game = start.clone();
        for action in end.full().actions() {
            let before = game.clone();
            game.apply(action).unwrap();
            for entry in entries(&before, action, &game, me) {
                let possible = own.possible();
                let (kind, card) = match entry {
                    Entry::Talon(c) => ("talon", Some(c)),
                    Entry::Shown(c) => ("shown", Some(c)),
                    Entry::Open(c) => ("open", Some(c)),
                    Entry::NoMoreShown => ("no more", None),
                    Entry::Act { .. } => ("", None),
                };
                if let Some(card) = card {
                    assert!(possible.cards.contains(card), "deal {n}: {entry:?}");
                    if n % 7 == 0 {
                        for x in Card::all() {
                            let other = match entry {
                                Entry::Talon(_) => Entry::Talon(x),
                                Entry::Shown(_) => Entry::Shown(x),
                                _ => Entry::Open(x),
                            };
                            let ok = own.clone().enter(other).is_ok();
                            assert_eq!(ok, possible.cards.contains(x), "deal {n}: {other:?}");
                        }
                    }
                }
                if kind == "no more" {
                    assert!(possible.no_more_shown);
                }
                *kinds.entry(kind).or_default() += 1;
                own.enter(entry).unwrap();
            }
        }
    }
    eprintln!("{kinds:?}");
    assert!(
        kinds["talon"] > 1_000
            && kinds["shown"] > 20
            && kinds["open"] > 50
            && kinds["no more"] > 50
    );
}

#[test]
fn c05_undo_steps_back_one_entry_at_a_time() {
    for (n, (start, end)) in deals().iter().enumerate().take(200) {
        let me = Seat::ALL[n % 4];
        let mut own = stand_in(start, me);
        let mut game = start.clone();
        let mut states = Vec::new();
        for action in end.full().actions() {
            let before = game.clone();
            game.apply(action).unwrap();
            for entry in entries(&before, action, &game, me) {
                states.push((own.game().clone(), own.turn(), own.entries().len()));
                own.enter(entry).unwrap();
            }
        }
        let all = own.entries().to_vec();
        while let Some((game, turn, len)) = states.pop() {
            assert_eq!(own.undo(), Some(all[len]));
            assert_eq!(
                (own.game(), own.turn(), own.entries().len()),
                (&game, turn, len)
            );
        }
        assert_eq!(own.undo(), None);
        // The same entries again give the same stand-in (a reload).
        for entry in all {
            own.enter(entry).unwrap();
        }
        assert_eq!(own.turn(), Turn::Over);
    }
}

#[test]
fn c01_a_hand_is_twelve_cards() {
    let start = Game::from_seed(1, Seat::ALL[0]);
    let p = start.public();
    let mut hand = start.private(Seat::ALL[0]).hand();
    let card = hand.iter().next().unwrap();
    hand.remove(card);
    assert!(StandIn::new(Seat::ALL[0], p.dealer(), hand, [0; 4], Rules::DEFAULT).is_none());
}
