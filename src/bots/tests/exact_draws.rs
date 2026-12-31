//! Spec 046, criterion 1: hands drawn straight from the guess, with no pool.

mod common;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use common::view_of;
use tarok_bots::attribution::agent_action;
use tarok_bots::exact_draws::ExactDraws;
use tarok_bots::likely_hands::Guess;
use tarok_bots::net::{ChoiceRule, NetBot, exp_neg, uniform};
use tarok_bots::play_choice::{
    AHEAD, agent_ahead, agent_card, agent_choice, choose_ahead, choose_card, choose_card_exact,
    view_stream,
};
use tarok_bots::random::{Key, Letter};
use tarok_bots::redraw::{PLACES, Redrawer};
use tarok_bots::search::{draw_stream, evaluate_exact, rule_playout};
use tarok_bots::{Bot, Model, OneDecision};
use tarok_engine::{Action, Card, CardSet, Contract, Deal, Game, Phase, Rules, Seat};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
    }))
}

/// A deal in which the first seat that may plays `contract`.
fn contract_game(seed: u64, contract: Contract) -> Game {
    let mut game = Game::new(&Deal::from_seed(seed), Seat::ALL[0]);
    while game.phase() == Phase::Bidding || game.phase() == Phase::ContractChoice {
        let bid = Action::Bid(contract);
        let action = if game.legal_actions().contains(bid) {
            bid
        } else {
            Action::Pass
        };
        game.apply(action).unwrap();
    }
    assert_eq!(game.public().contract(), Some(contract));
    game
}

/// Shows the card decisions of deal `n` with two or more legal cards, played
/// by the network's likeliest actions, outside klop and berač.
fn cards(n: u64, mut at: impl FnMut(&Game, &OneDecision)) {
    let deal = Deal::from_seed(4_409_400 + n);
    let mut game = Game::with_rules(&deal, Seat::ALL[(n % 4) as usize], [0; 4], Rules::DEFAULT);
    while game.phase() != Phase::Over {
        let decision = OneDecision::whole(&model(), &view_of(&game)).unwrap();
        let negative = |c: Contract| c.is_negative();
        if game.phase() == Phase::Play
            && game.legal_actions().len() > 1
            && !game.public().contract().is_some_and(negative)
        {
            at(&game, &decision);
        }
        game.apply(decision.most_likely()).unwrap();
    }
}

/// Every filling of a small position, with its weight.
fn all(weights: &[(Card, [f64; PLACES])], room: [u8; PLACES]) -> HashMap<Vec<u8>, f64> {
    let mut out = vec![(Vec::new(), room, 1.0)];
    for (_, w) in weights {
        out = out
            .into_iter()
            .flat_map(|(places, room, x)| {
                (0..PLACES)
                    .filter(move |&p| room[p] > 0 && w[p] > 0.0)
                    .map(move |p| {
                        let (mut places, mut room): (Vec<u8>, _) = (places.clone(), room);
                        places.push(p as u8);
                        room[p] -= 1;
                        (places, room, x * w[p])
                    })
            })
            .collect();
    }
    out.into_iter().map(|(p, _, w)| (p, w)).collect()
}

/// The table's sum is the sum over all fillings, and each filling comes up as
/// often as its weight says.
#[test]
fn c01_a_small_position_is_drawn_exactly() {
    let room = [0, 3, 2, 2, 1, 0];
    let weights: Vec<(Card, [f64; PLACES])> = Card::all()
        .take(8)
        .enumerate()
        .map(|(i, card)| {
            let mut w: [f64; PLACES] =
                std::array::from_fn(|p| 0.05 + uniform(7, (i * PLACES + p) as u64));
            if i % 3 == 0 {
                w[1 + i % 2] = 0.0; // a ban
            }
            (card, w)
        })
        .collect();
    let every = all(&weights, room);
    let sum: f64 = every.values().sum();
    let draws = ExactDraws::new(weights, room).expect("fits");
    assert!((draws.total() / sum - 1.0).abs() < 1e-12);
    let n = 400_000u64;
    let mut k = 0;
    let mut seen: HashMap<Vec<u8>, f64> = HashMap::new();
    for _ in 0..n {
        let places = draws.draw(|| {
            k += 1;
            uniform(11, k)
        });
        *seen.entry(places).or_default() += 1.0;
    }
    assert!(seen.keys().all(|p| every.contains_key(p)));
    // Chi-square over the fillings that are expected at least five times.
    let (mut chi, mut cells) = (0.0, 0.0);
    for (places, w) in &every {
        let want = w / sum * n as f64;
        if want >= 5.0 {
            let got = seen.get(places).copied().unwrap_or(0.0);
            chi += (got - want) * (got - want) / want;
            cells += 1.0;
        }
    }
    let z = (chi - cells) / (2.0f64 * cells).sqrt();
    println!(
        "{} fillings, chi-square {chi:.0} on {cells} cells",
        every.len()
    );
    assert!(cells > 400.0 && z.abs() < 4.0, "{chi} on {cells}");
}

/// Cards that fit nowhere, and a room of another size.
#[test]
fn c01_what_does_not_fit_gives_no_draws() {
    let card = Card::all().next().unwrap();
    assert!(ExactDraws::new(vec![(card, [0.0; PLACES])], [0, 1, 0, 0, 0, 0]).is_none());
    assert!(ExactDraws::new(vec![(card, [1.0; PLACES])], [0, 1, 1, 0, 0, 0]).is_none());
    let none = ExactDraws::new(Vec::new(), [0; PLACES]).expect("nothing to place");
    assert!(none.draw(|| 0.5).is_empty());
}

fn shares(hands: impl Iterator<Item = ([CardSet; 4], f64)>) -> Vec<f64> {
    let (mut at, mut sum) = (vec![0.0; 4 * 54], 0.0);
    for (hands, w) in hands {
        sum += w;
        for (s, hand) in hands.iter().enumerate() {
            for card in *hand {
                at[4 * usize::from(card.index()) + s] += w;
            }
        }
    }
    at.iter().map(|x| x / sum).collect()
}

/// The largest difference, in standard errors, between where the exact draws
/// put a card and where a very large pool of even draws puts it by weight, at
/// a = 0, 0.5 and 1.
fn against_a_large_pool(game: &Game, decision: &OneDecision) -> f64 {
    let mut worst: f64 = 0.0;
    let view = view_of(game);
    let mut redrawer = Redrawer::from_view(game.public(), game.private(view.seat()));
    let guess = Guess::new(decision, &view);
    let pool: Vec<([CardSet; 4], f64)> = (0..40_000)
        .filter_map(|t| redrawer.draw(draw_stream(1, t)).ok())
        .map(|r| r.game.full().hands())
        .map(|h| (h, guess.ln_weight(&h)))
        .collect();
    for a in [0.0, 0.5, 1.0] {
        let top = pool
            .iter()
            .map(|x| a * x.1)
            .fold(f64::NEG_INFINITY, f64::max);
        let w: Vec<f64> = pool.iter().map(|x| exp_neg(a * x.1 - top)).collect();
        let effective = w.iter().sum::<f64>().powi(2) / w.iter().map(|x| x * x).sum::<f64>();
        let by_pool = shares(pool.iter().zip(&w).map(|(x, &w)| (x.0, w)));
        let draws = redrawer
            .exact(|card, p| exp_neg(a * guess.ln_at(card, p)))
            .expect("a real position");
        let m = 4_000u64;
        let exact = shares((0..m).map(|t| {
            let (r, places) = redrawer.draw_exact(&draws, draw_stream(2, t)).unwrap();
            assert_eq!(places.len(), draws.cards().len());
            assert_eq!(r.game.public().events(), game.public().events());
            (r.game.full().hands(), 1.0)
        }));
        for (p, q) in by_pool.iter().zip(&exact) {
            let v = (p * (1.0 - p)).max(1e-4) * (1.0 / effective + 1.0 / m as f64);
            worst = worst.max((p - q).abs() / v.sqrt());
        }
    }
    worst
}

#[test]
fn c01_the_exact_draws_agree_with_a_large_pool() {
    let mut worst: f64 = 0.0;
    let mut positions = 0;
    for n in 0..4 {
        let mut k = 0;
        cards(n, |game, decision| {
            k += 1;
            if k % 9 == 5 {
                positions += 1;
                worst = worst.max(against_a_large_pool(game, decision));
            }
        });
    }
    println!("{positions} positions, the largest difference is {worst:.1} standard errors");
    assert!(positions >= 12);
    // The largest of some 5,000 comparisons.
    assert!(worst < 6.0, "{worst}");
}

/// The same where the talon stays hidden to the end, so a card may lie there.
#[test]
fn c01_the_exact_draws_agree_with_a_hidden_talon() {
    let mut worst: f64 = 0.0;
    let mut positions = 0;
    let mut game = contract_game(4_409_501, Contract::SoloBrez);
    while game.phase() != Phase::Over {
        let decision = OneDecision::whole(&model(), &view_of(&game)).unwrap();
        if game.phase() == Phase::Play && game.legal_actions().len() > 1 && positions < 4 {
            assert!(game.public().talon().is_none(), "the talon is hidden");
            positions += 1;
            worst = worst.max(against_a_large_pool(&game, &decision));
        }
        game.apply(decision.most_likely()).unwrap();
    }
    println!("hidden talon, {positions} positions: {worst:.1} standard errors");
    assert!(positions == 4 && worst < 6.0, "{positions} {worst}");
}

/// The same view gives the same card; the drawn hands never read the true
/// ones; the repeated hands count as often as they were drawn.
#[test]
fn c01_the_choice_is_fixed_and_reads_the_view_only() {
    let (mut n, mut late, mut repeated) = (0, 0, 0);
    for deal in 0..3 {
        cards(deal, |game, decision| {
            let view = view_of(game);
            let choice = choose_card_exact(decision, &view, 64, 0.5, 2.0).expect("a search");
            assert_eq!(choice.draws, 64);
            assert!(choice.pool == 0 && choice.guessed);
            assert_eq!(
                Some(&choice),
                choose_card_exact(decision, &view, 64, 0.5, 2.0).as_ref()
            );
            let mut redrawer = Redrawer::from_view(game.public(), game.private(view.seat()));
            let other = redrawer.draw(draw_stream(3, n)).unwrap().game;
            let same = choose_card_exact(decision, &view_of(&other), 64, 0.5, 2.0);
            assert_eq!(Some(&choice), same.as_ref());
            let actions: Vec<Action> = view.legal().iter().collect();
            let eval = evaluate_exact(decision, &view, &actions, 64, view_stream(&view), 0.5);
            // Every hand played out on its own gives the same values: a hand
            // that was drawn again counts again, in its own place.
            let guess = Guess::new(decision, &view);
            let table = redrawer
                .exact(|card, p| exp_neg(0.5 * guess.ln_at(card, p)))
                .expect("a real position");
            let made: Vec<_> = (0..)
                .filter_map(|t| {
                    let stream = draw_stream(view_stream(&view), t);
                    redrawer.draw_exact(&table, stream).ok()
                })
                .take(64)
                .collect();
            for (&action, values) in actions.iter().zip(&eval.values) {
                let alone: Vec<f64> = made
                    .iter()
                    .map(|(r, _)| {
                        let mut g = r.game.clone();
                        g.apply(action).unwrap();
                        rule_playout(&g, view.seat())
                    })
                    .collect();
                assert_eq!(&alone, values);
            }
            let different: HashSet<_> = made.iter().map(|(_, places)| places).collect();
            repeated += u32::from(different.len() < 64);
            late += u32::from(view.public().tricks().len() >= 9);
            n += 1;
        });
    }
    assert!(n > 50 && late > 5 && repeated > 5, "{n} {late} {repeated}");
}

/// Klop and berač keep the search of today, and the name has one form.
#[test]
fn c01_the_rule_and_its_name() {
    let rule = ChoiceRule::from_name("exact-0.5-128-2").expect("a rule");
    assert_eq!(rule.name(), "exact-0.5-128-2");
    assert_eq!(rule.draws(), Some(128));
    for wrong in [
        "exact",
        "exact-0.5",
        "exact-0.5-128",
        "exact-0.50-128-2",
        "exact-1-0-2",
        "exact-1-128-2-1",
    ] {
        assert_eq!(ChoiceRule::from_name(wrong), None, "{wrong}");
    }
    cards(9, |game, decision| {
        let view = view_of(game);
        assert_eq!(
            rule.card(decision, &view),
            choose_card_exact(decision, &view, 128, 0.5, 2.0)
        );
    });
    let mut game = contract_game(4_409_500, Contract::Klop);
    let mut n = 0;
    while game.phase() != Phase::Over {
        let decision = OneDecision::whole(&model(), &view_of(&game)).unwrap();
        let view = view_of(&game);
        if let Some(choice) = rule.card(&decision, &view) {
            assert_eq!(Some(choice), choose_card(&decision, &view));
            n += 1;
        }
        game.apply(decision.most_likely()).unwrap();
    }
    assert!(n > 10, "{n}");
}

/// With a belief network every function that says what the agent does takes
/// the exact draws, and searches at the talon pick and the discards (spec
/// 047); elsewhere, in klop and with one legal card nothing changes.
#[test]
fn c06_an_agent_with_a_belief_network_plays_the_exact_draws() {
    let at = |path: &str| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let with = Model::from_bytes(&at("../../models/tarok-c6/model.safetensors"))
        .expect("loads")
        .with_home_suits()
        .with_belief(&at("tests/data/belief/packed.safetensors"))
        .expect("a belief network");
    let with = Arc::new(with);
    let rule = ChoiceRule::agent_of(&with);
    assert_eq!(rule.name(), "ahead-td-256-1");
    assert_eq!(ChoiceRule::from_name(&rule.name()), Some(rule));
    assert_eq!(ChoiceRule::agent_of(&model()).name(), "likely-512-0.5");
    let (mut seen, mut other) = (0, 0);
    for n in 0..3 {
        cards(n, |game, plain| {
            let view = view_of(game);
            let decision = OneDecision::whole(&with, &view).unwrap();
            let exact = choose_card_exact(&decision, &view, 128, 0.67, 2.0).unwrap();
            assert_eq!(agent_card(&decision, &view), Some(exact.clone()));
            assert_eq!(
                ChoiceRule::AGENT.card(&decision, &view),
                Some(exact.clone())
            );
            assert_eq!(agent_choice(&decision, &view), exact.action);
            assert_eq!(agent_action(&with, &view), exact.action);
            // The network of the fixture is untrained: it guesses otherwise.
            other += u32::from(agent_choice(plain, &view) != exact.action);
            seen += 1;
        });
    }
    assert!(seen > 50 && other > 0, "{seen} {other}");
    // From the first bid on, and in klop. At the talon pick and the discards
    // the agent searches (spec 047).
    let start = Game::new(&Deal::from_seed(4_409_401), Seat::ALL[0]);
    let (mut kept, mut early, mut changed) = (0, 0, 0);
    let declared = (0..8).map(|n| Game::new(&Deal::from_seed(4_409_600 + n), Seat::ALL[0]));
    let games = [start, contract_game(4_409_500, Contract::Klop)];
    for mut game in games.into_iter().chain(declared) {
        while game.phase() != Phase::Over {
            let view = view_of(&game);
            let decision = OneDecision::whole(&with, &view).unwrap();
            if !decision.has_belief() {
                let today = OneDecision::whole(&model(), &view).unwrap();
                assert_eq!(agent_card(&decision, &view), agent_card(&today, &view));
                let action = agent_choice(&decision, &view);
                if matches!(game.phase(), Phase::TalonPick | Phase::Discard) {
                    let searched = choose_ahead(&decision, &view, 0b0110, 256, 1.0);
                    assert_eq!(action, searched.unwrap_or(decision.most_likely()));
                    let numbers = agent_ahead(&decision, &view);
                    assert_eq!(numbers.as_ref().map(|c| c.action), searched);
                    assert_eq!(agent_ahead(&today, &view), None);
                    // The bot at the table does the same.
                    let key = Key {
                        seed: 0,
                        deal: 0,
                        seat: 0,
                        letter: Letter::A,
                    };
                    let mut bot = NetBot::with_rule(Arc::clone(&with), key, ChoiceRule::AGENT);
                    assert_eq!(bot.act(&view).action, action);
                    if let Some(c) = numbers {
                        assert_eq!((c.network, c.draws), (decision.most_likely(), 256));
                        assert_eq!(c.cards.len(), decision.probabilities().len());
                        let own = c.cards.iter().find(|x| x.action == c.action).unwrap();
                        assert_eq!((own.loss, own.better, own.worse), (0.0, 0, 0));
                        let network = c.cards.iter().find(|x| x.action == c.network).unwrap();
                        assert_eq!((network.worse, network.better), (c.better, c.worse));
                    }
                    assert_eq!(agent_choice(&today, &view), today.most_likely());
                    assert_eq!(agent_action(&with, &view), action);
                    early += u32::from(searched.is_some());
                    changed += u32::from(action != decision.most_likely());
                } else {
                    assert_eq!(action, agent_choice(&today, &view));
                }
                kept += 1;
            }
            game.apply(decision.most_likely()).unwrap();
        }
    }
    assert!(
        kept > 60 && early > 3 && changed > 0,
        "{kept} {early} {changed}"
    );
}

/// Spec 047: the search before the first card weighs what the network may
/// choose, is asked in its phases only, and reads the seat's view only.
#[test]
fn s047_the_search_before_the_first_card() {
    let rule = ChoiceRule::from_name("ahead-td-256-1").expect("a rule");
    assert_eq!(rule.name(), "ahead-td-256-1");
    for wrong in [
        "ahead",
        "ahead-td",
        "ahead--256-1",
        "ahead-dt-256-1",
        "ahead-x-256-1",
        "ahead-t-0-1",
    ] {
        assert_eq!(ChoiceRule::from_name(wrong), None, "{wrong}");
    }
    let (mut asked, mut changed) = ([0; 4], 0);
    for n in 0..12u64 {
        let mut game = Game::new(&Deal::from_seed(4_409_600 + n), Seat::ALL[(n % 4) as usize]);
        while game.phase() != Phase::Play {
            let view = view_of(&game);
            let decision = OneDecision::whole(&model(), &view).unwrap();
            assert_eq!(choose_ahead(&decision, &view, 0, 32, 1.0), None);
            let phase = AHEAD.iter().position(|&(_, p)| p == game.phase());
            let found = choose_ahead(&decision, &view, 15, 32, 1.0);
            if let Some(action) = found {
                let phase = phase.expect("a phase of the list");
                asked[phase] += 1;
                assert!(decision.probabilities().iter().any(|&(a, _)| a == action));
                assert_eq!(choose_ahead(&decision, &view, 1 << phase, 32, 1.0), found);
                // So much weight on the network leaves its choice.
                let own = choose_ahead(&decision, &view, 15, 32, 1e9);
                assert_eq!(own, Some(decision.most_likely()));
                let mut redrawer = Redrawer::from_view(game.public(), game.private(view.seat()));
                let other = redrawer.draw(draw_stream(5, n)).unwrap().game;
                assert_eq!(
                    choose_ahead(&decision, &view_of(&other), 15, 32, 1.0),
                    found
                );
                changed += u32::from(action != decision.most_likely());
            }
            game.apply(decision.most_likely()).unwrap();
        }
    }
    assert!(
        asked[0] > 0 && asked[1] > 0 && asked[2] > 0 && changed > 3,
        "{asked:?} {changed}"
    );
}
