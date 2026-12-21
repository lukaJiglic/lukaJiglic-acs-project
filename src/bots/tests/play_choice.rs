//! Spec 040: the agent's card. Criteria 1, 2, 3, 6 and 8, and part 2 (the
//! called suit read as pik).

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::view_of;
use tarok_bots::net::{ChoiceRule, NetBot};
use tarok_bots::play_choice::{
    Decider, PlayChoice, REDRAWS, SURE, choose_card, choose_card_with, points_card, view_stream,
};
use tarok_bots::redraw::Redrawer;
use tarok_bots::search::{draw_stream, rule_playout};
use tarok_bots::{Bot, Key, Letter, Model, OneDecision, RandomBot, RuleBot};
use tarok_engine::encode::N_ACTIONS;
use tarok_engine::encode::suits::all_orders;
use tarok_engine::{Action, Card, CardSet, Contract, Deal, Game, Phase, Rank, Rules, Seat, Suit};

/// `tarok-c4`, as the app loads it.
fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c4/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
    }))
}

fn key(deal: u64, seat: Seat) -> Key {
    Key {
        seed: 40,
        deal,
        seat: seat.index() as u8,
        letter: Letter::A,
    }
}

fn bots(deal: u64) -> Vec<Box<dyn Bot>> {
    Seat::ALL
        .iter()
        .map(|&s| {
            Box::new(NetBot::with_rule(model(), key(deal, s), ChoiceRule::Search)) as Box<dyn Bot>
        })
        .collect()
}

/// Plays a deal with the agent in all seats and shows every position.
fn walk(deal: &Deal, n: u64, rules: Rules, mut at: impl FnMut(&Game, Action)) -> Game {
    let dealer = Seat::ALL[(n % 4) as usize];
    let mut game = Game::with_rules(deal, dealer, [0; 4], rules);
    let mut seats = bots(n);
    while game.phase() != Phase::Over {
        let action = seats[game.to_act().unwrap().index()]
            .act(&view_of(&game))
            .action;
        assert!(game.legal_actions().contains(action), "illegal {action:?}");
        at(&game, action);
        game.apply(action).unwrap();
    }
    game
}

fn chosen(game: &Game) -> Option<PlayChoice> {
    let view = view_of(game);
    choose_card(&OneDecision::whole(&model(), &view).unwrap(), &view)
}

/// Criterion 1: other hidden cards behind the same view change nothing.
/// Criterion 2: asked again, from a new cache, the answer is the same, and
/// it is the bot's card.
#[test]
fn c01_c02_the_choice_reads_the_view_only_and_repeats() {
    let mut compared = 0;
    for n in 0..6 {
        walk(
            &Deal::from_seed(40_100 + n),
            n,
            Rules::DEFAULT,
            |game, action| {
                let Some(choice) = chosen(game) else {
                    assert!(game.phase() != Phase::Play || game.legal_actions().len() == 1);
                    return;
                };
                assert_eq!(choice.action, action, "the bot plays the choice");
                assert_eq!(chosen(game), Some(choice.clone()));
                let seat = game.to_act().unwrap();
                let mut redrawer = Redrawer::from_view(game.public(), game.private(seat));
                let Ok(other) = redrawer.draw(7) else { return };
                if other.game.full().hands() == game.full().hands() {
                    return;
                }
                assert_eq!(chosen(&other.game), Some(choice));
                compared += 1;
            },
        );
    }
    assert!(compared > 100, "{compared}");
}

/// The points rule, written a second time from the words of the spec.
fn rule_by_hand(game: &Game) -> Option<Card> {
    let public = game.public();
    let contract = public.contract()?;
    if !contract.is_normal() && contract != Contract::SoloBrez {
        return None;
    }
    let trick = public.current_trick();
    if trick.len() != 3 {
        return None;
    }
    let mut legal: Vec<Card> = game
        .legal_actions()
        .iter()
        .map(|a| match a {
            Action::Play(c) => c,
            _ => unreachable!(),
        })
        .collect();
    legal.sort_by_key(|c| c.index());
    let suit = legal[0].suit()?;
    if legal.len() < 2 || legal.iter().any(|c| c.suit() != Some(suit)) {
        return None;
    }
    // No legal card takes the trick: a tarok lies there, or the seat does
    // not follow the led suit, or a higher card of the suit lies there.
    let tarok = trick.iter().any(|c| c.suit().is_none());
    let led = trick[0].suit();
    let top = trick
        .iter()
        .filter(|c| c.suit() == led)
        .map(|c| c.index())
        .max()?;
    if !tarok && led == Some(suit) && legal.iter().any(|c| c.index() > top) {
        return None;
    }
    let strongest = if tarok {
        // The trula trick is left to the engine's own tests.
        let trula = [Card::PAGAT, Card::MOND, Card::SKIS];
        if trula.iter().all(|c| trick.contains(c)) {
            return None;
        }
        trick.iter().position(|c| {
            c.suit().is_none()
                && trick
                    .iter()
                    .all(|o| o.suit().is_some() || o.index() <= c.index())
        })?
    } else {
        trick.iter().position(|c| c.index() == top)?
    };
    let seat = game.to_act().unwrap();
    let winner = public.leader()?.plus(strongest);
    let own = game.private(seat);
    let same = own.knows_side_of(winner)? == own.knows_side_of(seat)?;
    if same {
        legal.last().copied()
    } else {
        legal.first().copied()
    }
}

/// Criterion 3: in the spots of the points rule its card is played, unless
/// another is better on the same draws by more than two standard errors.
/// Elsewhere the rule says nothing: partner not known, klop, berač, and a
/// trick a legal card can still take.
#[test]
fn c03_the_points_rule_and_what_overrules_it() {
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    for n in 0..60 {
        walk(
            &Deal::from_seed(40_300 + n),
            n,
            Rules::DEFAULT,
            |game, action| {
                if game.phase() != Phase::Play {
                    return;
                }
                let view = view_of(game);
                let card = points_card(&view);
                let trula = game.public().current_trick().len() == 3
                    && [Card::PAGAT, Card::MOND, Card::SKIS]
                        .iter()
                        .all(|c| game.public().current_trick().contains(c));
                if !trula {
                    assert_eq!(card, rule_by_hand(game));
                }
                let Some(card) = card else {
                    *seen.entry("no rule").or_default() += 1;
                    return;
                };
                let choice = chosen(game).unwrap();
                assert_eq!(choice.action, action);
                if action == Action::Play(card) {
                    assert_ne!(choice.decider, Decider::Search);
                    *seen.entry("rule").or_default() += 1;
                } else {
                    // `loss` of the rule's card: what it gives away.
                    let base = choice
                        .cards
                        .iter()
                        .find(|c| c.action == Action::Play(card))
                        .unwrap();
                    assert!(
                        base.loss > 0.0 && base.loss > SURE * base.error,
                        "{choice:?}"
                    );
                    *seen.entry("overruled").or_default() += 1;
                }
            },
        );
    }
    assert!(seen["rule"] > 40, "{seen:?}");
    assert!(seen["no rule"] > 1_000, "{seen:?}");
    println!("{seen:?}");
}

/// Criterion 3, over the contracts: the points rule speaks in the normal
/// games and in solo brez, and never in klop, berač, odprti berač, barvni
/// valat and valat. In each deal one contract is bid and nothing else.
#[test]
fn c03_the_points_rule_keeps_to_the_contracts_that_count_points() {
    let rules = Rules {
        extra_contracts: true,
        ..Rules::DEFAULT
    };
    // Per contract: cards looked at, cards of the points rule.
    let mut seen: BTreeMap<u8, (u32, u32)> = BTreeMap::new();
    for n in 0..1_200u64 {
        // Barvni valat is no bid: the declarer of solo tri raises to it.
        let target = match Contract::ALL[(n % 12) as usize] {
            Contract::BarvniValat => Contract::SoloTri,
            contract => contract,
        };
        let raise = n % 12 == u64::from(Contract::BarvniValat.index() as u8);
        let mut game = Game::with_rules(
            &Deal::from_seed(45_000 + n),
            Seat::ALL[(n % 4) as usize],
            [0; 4],
            rules,
        );
        let mut bot = RuleBot::new();
        while game.phase() != Phase::Over {
            let legal = game.legal_actions();
            let mut action = bot.act(&view_of(&game)).action;
            if matches!(game.phase(), Phase::Bidding | Phase::ContractChoice) {
                let bid = Action::Bid(target);
                let free = game.public().contract().is_none_or(|c| c != target);
                action = if free && legal.contains(bid) {
                    bid
                } else if legal.contains(Action::Pass) {
                    Action::Pass
                } else {
                    legal.iter().next().unwrap()
                };
            }
            if raise && legal.contains(Action::BarvniValat) {
                action = Action::BarvniValat;
            }
            if game.phase() == Phase::Play {
                let contract = game.public().contract().unwrap();
                let counts = seen.entry(contract.index() as u8).or_default();
                counts.0 += 1;
                counts.1 += u32::from(points_card(&view_of(&game)).is_some());
            }
            game.apply(action).unwrap();
        }
    }
    println!("{seen:?}");
    for contract in [
        Contract::Klop,
        Contract::Berac,
        Contract::OdprtiBerac,
        Contract::BarvniValat,
        Contract::Valat,
    ] {
        let (cards, ruled) = seen[&(contract.index() as u8)];
        assert!(cards > 100, "{contract:?}: {cards}");
        assert_eq!(ruled, 0, "{contract:?}");
    }
    for contract in [
        Contract::Tri,
        Contract::Dve,
        Contract::Ena,
        Contract::SoloTri,
        Contract::SoloDve,
        Contract::SoloEna,
        Contract::SoloBrez,
    ] {
        assert!(seen[&(contract.index() as u8)].1 > 0, "{contract:?}");
    }
}

/// The numbers the app shows ("better on 5, worse on 4") and the losses the
/// coach judges by, counted a second time from the playouts themselves.
#[test]
fn the_counts_and_the_losses_are_those_of_the_draws() {
    let mut compared = 0;
    walk(&Deal::from_seed(40_200), 0, Rules::DEFAULT, |game, _| {
        let Some(choice) = chosen(game) else { return };
        let view = view_of(game);
        let mut redrawer = Redrawer::from_view(view.public(), view.own());
        let (mut draws, mut tries) = (Vec::new(), 0);
        while draws.len() < REDRAWS && tries < 4 * REDRAWS as u64 {
            let drawn = redrawer.draw(draw_stream(view_stream(&view), tries));
            tries += 1;
            if let Ok(drawn) = drawn {
                draws.push(drawn.game);
            }
        }
        assert_eq!(draws.len(), choice.draws);
        let seat = view.seat();
        let results = |action: Action| -> Vec<f64> {
            draws
                .iter()
                .map(|g| {
                    let mut g = g.clone();
                    g.apply(action).unwrap();
                    rule_playout(&g, seat)
                })
                .collect()
        };
        let chosen = results(choice.action);
        let network = results(choice.network);
        let (mut better, mut worse) = (0, 0);
        for (a, b) in chosen.iter().zip(&network) {
            better += usize::from(a > b);
            worse += usize::from(a < b);
        }
        assert_eq!((better, worse), (choice.better, choice.worse));
        for c in &choice.cards {
            let other = results(c.action);
            let n = other.len() as f64;
            let sum = |v: &[f64]| v.iter().sum::<f64>();
            assert!((c.loss - (sum(&chosen) - sum(&other)) / n).abs() < 1e-9);
        }
        compared += 1;
    });
    assert!(compared > 20, "{compared}");
}

/// D343: the app searches with 128 draws. A fixed number has its own name,
/// and the bot plays by that number.
#[test]
fn d343_the_number_of_draws() {
    assert_eq!(REDRAWS, 128);
    let fixed = ChoiceRule::SearchWith(32);
    assert_eq!(fixed.name(), "search-32");
    for name in ["search-32", "search:32"] {
        assert_eq!(ChoiceRule::from_name(name), Some(fixed));
    }
    for wrong in [
        "search-0",
        "search-",
        "search-032",
        "search-+5",
        "search-70000",
    ] {
        assert_eq!(ChoiceRule::from_name(wrong), None, "{wrong}");
    }
    assert_eq!(ChoiceRule::from_name("search"), Some(ChoiceRule::Search));
    let (mut compared, mut differ) = (0, 0);
    for n in 0..4 {
        let deal = Deal::from_seed(40_600 + n);
        let mut seats: Vec<NetBot> = Seat::ALL
            .iter()
            .map(|&s| NetBot::with_rule(model(), key(n, s), fixed))
            .collect();
        let mut game = Game::new(&deal, Seat::ALL[n as usize]);
        while let Some(seat) = game.to_act() {
            let view = view_of(&game);
            let action = seats[seat.index()].act(&view).action;
            let decision = OneDecision::whole(&model(), &view).unwrap();
            if let Some(choice) = choose_card_with(&decision, &view, 32) {
                assert_eq!(choice.action, action);
                assert!(choice.draws <= 32);
                compared += 1;
                let more = choose_card(&decision, &view).unwrap();
                assert!(more.draws <= 128 && more.draws >= choice.draws);
                differ += usize::from(more.draws > 32);
            }
            game.apply(action).unwrap();
        }
    }
    assert!(compared > 60 && differ > 60, "{compared}, {differ}");
}

/// Criterion 3 and the review of the prototype: the called king is not
/// given to the partner in trick 11 when that loses kralj ultimo for sure.
#[test]
fn c03_a_sure_loss_overrules_the_rule() {
    let mut found = 0;
    for n in 0..3_000u64 {
        // Random card play reaches the spot often and costs little.
        let deal = Deal::from_seed(41_000 + n);
        let mut game = Game::new(&deal, Seat::ALL[(n % 4) as usize]);
        let mut seats: Vec<Box<dyn Bot>> = bots(n);
        while game.phase() != Phase::Over && game.phase() != Phase::Play {
            let action = seats[game.to_act().unwrap().index()]
                .act(&view_of(&game))
                .action;
            game.apply(action).unwrap();
        }
        let mut random = RandomBot::silent(key(n, Seat::ALL[0]));
        while game.phase() == Phase::Play {
            let view = view_of(&game);
            if game.public().tricks().len() == 10
                && let Some(card) = points_card(&view)
                && Some(card) == game.public().called_king()
            {
                let choice = chosen(&game).unwrap();
                let base = choice
                    .cards
                    .iter()
                    .find(|c| c.action == Action::Play(card))
                    .unwrap();
                if base.error == 0.0 && base.loss > 0.0 {
                    assert_ne!(choice.action, Action::Play(card), "{choice:?}");
                    found += 1;
                }
                // Whatever is played, the king never goes for a sure loss.
                for c in &choice.cards {
                    assert!(
                        choice.action != Action::Play(card)
                            || c.loss >= 0.0
                            || -c.loss <= SURE * c.error,
                        "{choice:?}"
                    );
                }
            }
            let action = random.act(&view).action;
            game.apply(action).unwrap();
        }
        if found >= 2 {
            return;
        }
    }
    panic!("the spot did not come up");
}

/// Criterion 8: no rule set of the app breaks the choice.
#[test]
#[ignore = "800 deals; run by hand and in the spec's results"]
fn c08_every_preset() {
    for name in Rules::PRESETS {
        let rules = Rules::preset(name).unwrap();
        for n in 0..200 {
            walk(&Deal::from_seed(42_000 + n), n, rules, |_, _| {});
        }
    }
}

/// The short form of criterion 8 that runs every time.
#[test]
fn c08_every_preset_in_short() {
    for name in Rules::PRESETS {
        let rules = Rules::preset(name).unwrap();
        for n in 0..6 {
            walk(&Deal::from_seed(42_000 + n), n, rules, |_, _| {});
        }
    }
}

fn king(suit: Suit) -> Card {
    Card::court(suit, Rank::Kralj)
}

fn to_king_call(deal: &Deal, n: u64) -> Option<Game> {
    let mut game = Game::new(deal, Seat::ALL[(n % 4) as usize]);
    let mut seats = bots(n);
    while !matches!(game.phase(), Phase::KingCall | Phase::Play | Phase::Over) {
        let action = seats[game.to_act().unwrap().index()]
            .act(&view_of(&game))
            .action;
        game.apply(action).unwrap();
    }
    (game.phase() == Phase::KingCall).then_some(game)
}

/// Part 2: no suit is called for its name. At the same king call with the
/// suits of every hidden and own card moved, in each of the 24 orders, the
/// moved king is called with the same share and has the same estimate.
#[test]
fn p2_the_king_call_does_not_know_the_suits_by_name() {
    let mut compared = 0;
    for n in 0..60 {
        let deal = Deal::from_seed(43_500 + n);
        let Some(game) = to_king_call(&deal, n) else {
            continue;
        };
        let answer = OneDecision::whole(&model(), &view_of(&game)).unwrap();
        for order in all_orders() {
            let hands = deal.hands().map(|h| order.cards(h));
            let moved = Deal::new(hands, deal.talon().map(|c| order.card(c))).unwrap();
            let mut other = Game::new(&moved, Seat::ALL[(n % 4) as usize]);
            for action in game.full().actions() {
                other.apply(action).unwrap();
            }
            let there = OneDecision::whole(&model(), &view_of(&other)).unwrap();
            let shares = there.probabilities();
            for (action, share) in answer.probabilities() {
                let action_there = order.action(action);
                let p = shares.iter().find(|(a, _)| *a == action_there).unwrap().1;
                // The sum of the shares is taken in another order: the last bit.
                assert!(
                    (p - share).abs() < 1e-12,
                    "deal {n}, {action:?}: {p} {share}"
                );
                assert_eq!(
                    there.outputs()[N_ACTIONS + action_there.slot()],
                    answer.outputs()[N_ACTIONS + action.slot()]
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 2_000, "{compared}");
}

/// Part 2: over many deals no king is called nearly always.
#[test]
fn p2_every_king_is_called() {
    let mut calls = BTreeMap::new();
    let mut n_calls = 0;
    for n in 0..160 {
        let deal = Deal::from_seed(43_000 + n);
        let Some(game) = to_king_call(&deal, n) else {
            continue;
        };
        let answer = OneDecision::whole(&model(), &view_of(&game)).unwrap();
        let Action::CallKing(suit) = answer.most_likely() else {
            panic!("a king")
        };
        *calls.entry(suit.index()).or_insert(0) += 1;
        n_calls += 1;
        let sum: f64 = answer.probabilities().iter().map(|p| p.1).sum();
        assert!((sum - 1.0).abs() < 1e-9);
        let out = answer.outputs();
        for a in game.legal_actions().iter() {
            assert!(out[a.slot()].is_finite() && out[N_ACTIONS + a.slot()].is_finite());
        }
    }
    println!("{n_calls} calls: {calls:?}");
    // tarok-c4 by itself calls pik in 92% of its calls.
    for suit in Suit::ALL {
        let share = f64::from(*calls.get(&suit.index()).unwrap_or(&0)) / f64::from(n_calls);
        assert!((0.10..0.45).contains(&share), "{suit:?}: {share}");
    }
}

/// Part 2: after the call the network reads the called suit as pik, so two
/// deals that differ by a swap of pik and the called suit look the same to
/// it, and the swapped card is the likeliest.
#[test]
fn p2_the_called_suit_is_read_as_pik() {
    let mut compared = 0;
    for n in 0..30 {
        let deal = Deal::from_seed(44_000 + n);
        let Some(game) = to_king_call(&deal, n) else {
            continue;
        };
        let declarer = game.to_act().unwrap();
        for suit in [Suit::Srce, Suit::Karo, Suit::Kriz] {
            let order = tarok_bots::one_decision::home(suit);
            let hands = deal.hands().map(|h| order.cards(h));
            let swapped = Deal::new(hands, deal.talon().map(|c| order.card(c))).unwrap();
            let mut a = Game::new(&deal, Seat::ALL[(n % 4) as usize]);
            let mut b = Game::new(&swapped, Seat::ALL[(n % 4) as usize]);
            for action in game.full().actions() {
                a.apply(action).unwrap();
                b.apply(action).unwrap();
            }
            if !a.legal_actions().contains(Action::CallKing(suit))
                || deal.hand(declarer).contains(king(suit))
            {
                continue;
            }
            a.apply(Action::CallKing(suit)).unwrap();
            b.apply(Action::CallKing(Suit::Pik)).unwrap();
            let mut steps = 0;
            while a.phase() != Phase::Over && steps < 24 {
                let x = OneDecision::whole(&model(), &view_of(&a)).unwrap();
                let y = OneDecision::whole(&model(), &view_of(&b)).unwrap();
                assert_eq!(order.action(x.most_likely()), y.most_likely());
                a.apply(x.most_likely()).unwrap();
                b.apply(y.most_likely()).unwrap();
                steps += 1;
                compared += 1;
            }
        }
    }
    assert!(compared > 400, "{compared}");
    assert_eq!(all_orders().len(), 24);
    let _ = CardSet::EMPTY;
}
