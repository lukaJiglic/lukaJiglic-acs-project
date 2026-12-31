//! Spec 044, part 1: the search draws hands that fit the network's guess.
//! Criteria 1 and 2, readings 1 to 3.

mod common;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use common::view_of;
use tarok_bots::attribution::agent_action;
#[cfg(feature = "arena")]
use tarok_bots::lessons::choice_of;
use tarok_bots::likely_hands::{Guess, Likely, POOL, SHARE_FLOOR, effective, resample};
use tarok_bots::net::{ChoiceRule, NetBot};
use tarok_bots::play_choice::{
    PlayChoice, REDRAWS, agent_card, agent_choice, choose_card, choose_card_likely, view_stream,
};
use tarok_bots::redraw::{Redrawer, hidden_from_view};
use tarok_bots::search::{draw_stream, evaluate_likely, rule_playout};
use tarok_bots::{Bot, Key, Letter, Model, OneDecision};
use tarok_engine::encode::inference::knowledge_views;
use tarok_engine::{Action, Card, CardSet, Contract, Deal, Game, Phase, Rules, Seat};

/// `tarok-c5`, as the app loads it.
fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c5/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("loads").with_home_suits())
    }))
}

fn likely(pool: usize, hundredths: u16) -> Likely {
    Likely { pool, hundredths }
}

fn answer(game: &Game) -> OneDecision {
    OneDecision::whole(&model(), &view_of(game)).unwrap()
}

/// Plays deal `n` of `base` with the network's likeliest action in every
/// seat and shows each card decision with two or more legal cards.
fn cards(base: u64, n: u64, mut at: impl FnMut(&Game, &OneDecision)) {
    let deal = Deal::from_seed(base + n);
    let mut game = Game::with_rules(&deal, Seat::ALL[(n % 4) as usize], [0; 4], Rules::DEFAULT);
    while game.phase() != Phase::Over {
        let decision = answer(&game);
        if game.phase() == Phase::Play && game.legal_actions().len() > 1 {
            at(&game, &decision);
        }
        game.apply(decision.most_likely()).unwrap();
    }
}

/// Criterion 1 over `want` decisions: a = 0 and P = 128 give today's choice,
/// with the same counts, losses and errors.
fn same_as_today(want: usize) {
    let (next, seen) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get().min(8)) {
            scope.spawn(|| {
                while seen.load(Ordering::Relaxed) < want {
                    let n = next.fetch_add(1, Ordering::Relaxed) as u64;
                    cards(44_100, n, |game, decision| {
                        // There the two are the same path.
                        if game.public().contract().unwrap().is_negative() {
                            return;
                        }
                        let view = view_of(game);
                        // Only the pool and its mark tell them apart.
                        let today = PlayChoice {
                            pool: REDRAWS,
                            guessed: true,
                            ..choose_card(decision, &view).unwrap()
                        };
                        let even = choose_card_likely(decision, &view, REDRAWS, likely(REDRAWS, 0));
                        assert_eq!(even, Some(today), "deal {n}");
                        seen.fetch_add(1, Ordering::Relaxed);
                    });
                }
            });
        }
    });
    println!("{} decisions", seen.load(Ordering::Relaxed));
}

#[test]
#[ignore = "10,000 decisions; run by hand and in the spec's results"]
fn c01_no_power_is_the_search_of_today() {
    same_as_today(10_000);
}

#[test]
fn c01_no_power_is_the_search_of_today_in_short() {
    same_as_today(400);
}

/// Criterion 2: other hidden cards behind the same view change nothing, and
/// the bot plays the choice.
#[test]
fn c02_the_choice_reads_the_view_only() {
    let plan = likely(256, 50);
    let (mut compared, mut differs) = (0, 0);
    for n in 0..4 {
        cards(44_200, n, |game, decision| {
            let view = view_of(game);
            let choice = choose_card_likely(decision, &view, REDRAWS, plan).unwrap();
            let seat = game.to_act().unwrap();
            let key = Key {
                seed: 44,
                deal: n,
                seat: seat.index() as u8,
                letter: Letter::A,
            };
            let mut bot = NetBot::with_rule(model(), key, ChoiceRule::Likely(256, 50));
            assert_eq!(bot.act(&view).action, choice.action);
            differs += usize::from(choice != choose_card(decision, &view).unwrap());
            let mut redrawer = Redrawer::from_view(game.public(), game.private(seat));
            let Ok(other) = redrawer.draw(7) else { return };
            if other.game.full().hands() == game.full().hands() {
                return;
            }
            let there =
                choose_card_likely(&answer(&other.game), &view_of(&other.game), REDRAWS, plan);
            assert_eq!(there, Some(choice));
            compared += 1;
        });
    }
    assert!(compared > 60, "{compared}");
    assert!(differs > 20, "the weights do something: {differs}");
}

/// Where a card lies on a drawn hand: a seat after the observer, or 0 for
/// out of play.
fn place(hands: &[CardSet; 4], me: Seat, card: Card) -> usize {
    (1..4)
        .find(|&r| hands[me.plus(r).index()].contains(card))
        .unwrap_or(0)
}

/// Reading 2, written a second time from its words: the product over the
/// unseen cards of the share of the place where the draw puts the card.
#[test]
fn r2_the_weight_is_the_product_of_the_shares() {
    let mut compared = 0;
    let mut taken_left_out = 0;
    for n in 0..6 {
        cards(44_300, n, |game, decision| {
            let view = view_of(game);
            let me = view.seat();
            let known = knowledge_views(view.public(), view.own());
            let out = decision.outputs();
            let head = &out[out.len() - 216..];
            let guess = Guess::new(decision, &view);
            let hidden = hidden_from_view(view.public(), view.own());
            taken_left_out += (hidden - known.unseen).len();
            let mut redrawer = Redrawer::from_view(game.public(), game.private(me));
            for t in 0..3 {
                let Ok(drawn) = redrawer.draw(t) else {
                    continue;
                };
                let hands = drawn.game.full().hands();
                let mut product = 0.0;
                for card in known.unseen {
                    let row = &head[4 * card.index() as usize..][..4];
                    // The places that are possible, from what the seat knows.
                    let ok = |p: usize| {
                        if p == 0 {
                            let talon = view.public().talon().is_none();
                            let put_down = view.public().discards_made() as u32
                                > view.public().shown_discards().len()
                                && view.public().declarer() != Some(me)
                                && !card.is_tarok()
                                && !tarok_engine::talon::NEVER_DISCARDED.contains(card);
                            talon || put_down
                        } else {
                            let s = me.plus(p);
                            !known.cannot_hold[s.index()].contains(card)
                                && view.public().hand_size(s) > 0
                        }
                    };
                    let e = |p: usize| if ok(p) { f64::from(row[p]).exp() } else { 0.0 };
                    let sum: f64 = (0..4).map(e).sum();
                    let p = place(&hands, me, card);
                    assert!(ok(p), "a draw keeps to the possible places");
                    let share = e(p) / sum;
                    assert!((guess.share(card, p) - share).abs() < 1e-9);
                    product += share.max(SHARE_FLOOR).ln();
                }
                assert!((guess.ln_weight(&hands) - product).abs() < 1e-6);
                compared += 1;
            }
        });
    }
    assert!(compared > 200, "{compared}");
    assert!(taken_left_out > 0, "the taken packet came up");
}

/// Reading 1: systematic resampling. Each draw is taken its share times
/// `n`, rounded up or down; even weights take each once.
#[test]
fn r1_the_resampling_keeps_the_shares() {
    for n in [1usize, 7, 49, 100, 128] {
        for u in [0.0, 0.3, 0.999_999_999_999] {
            assert_eq!(resample(&vec![-3.0; n], n, u), vec![1; n]);
        }
        assert_eq!(effective(&vec![1; n]), n as f64);
    }
    let shares = [0.5, 0.25, 0.125, 0.1, 0.025];
    let ln: Vec<f64> = shares.iter().map(|x: &f64| x.ln() - 400.0).collect();
    let mut sums = [0u32; 5];
    let steps = 1_000;
    for k in 0..steps {
        let counts = resample(&ln, 16, (f64::from(k) + 0.5) / f64::from(steps));
        assert_eq!(counts.iter().sum::<u32>(), 16);
        for ((s, &c), share) in sums.iter_mut().zip(&counts).zip(shares) {
            assert!((f64::from(c) - 16.0 * share).abs() < 1.0);
            *s += c;
        }
    }
    for (s, share) in sums.iter().zip(shares) {
        assert!((f64::from(*s) / f64::from(steps) - 16.0 * share).abs() < 0.01);
    }
    // 16 / (4 + 1 + 1): neither the draws taken nor the draws made.
    assert_eq!(effective(&[2, 0, 1, 1]), 16.0 / 6.0);
    // One draw holds all the weight: it is one draw, not 128.
    assert_eq!(resample(&[0.0, -900.0, -900.0], 128, 0.5), [128, 0, 0]);
    assert_eq!(effective(&[128, 0, 0]), 1.0);
}

/// The weighted draws put the hidden called king more often where the
/// network thinks it is.
#[test]
fn the_weighted_draws_follow_the_guess() {
    let (mut even, mut weighted, mut said, mut right, mut n_kings) = (0.0, 0.0, 0.0, 0.0, 0);
    for n in 0..12 {
        cards(44_400, n, |game, decision| {
            let view = view_of(game);
            let me = view.seat();
            let Some(king) = view.public().called_king() else {
                return;
            };
            if !knowledge_views(view.public(), view.own())
                .unseen
                .contains(king)
            {
                return;
            }
            let guess = Guess::new(decision, &view);
            let best = (0..4)
                .max_by(|&a, &b| guess.share(king, a).total_cmp(&guess.share(king, b)))
                .unwrap();
            let mut redrawer = Redrawer::from_view(game.public(), game.private(me));
            let hands: Vec<[CardSet; 4]> = (0..256)
                .filter_map(|t| redrawer.draw(draw_stream(view_stream(&view), t)).ok())
                .map(|r| r.game.full().hands())
                .collect();
            let ln: Vec<f64> = hands.iter().map(|h| 0.5 * guess.ln_weight(h)).collect();
            let counts = resample(&ln, 128, 0.5);
            let there = |h: &[CardSet; 4]| f64::from(u8::from(place(h, me, king) == best));
            even += hands.iter().map(there).sum::<f64>() / hands.len() as f64;
            weighted += hands
                .iter()
                .zip(&counts)
                .map(|(h, &c)| there(h) * f64::from(c))
                .sum::<f64>()
                / 128.0;
            said += guess.share(king, best);
            // Judged by the true hands: the places are not mixed up.
            right += there(&game.full().hands());
            n_kings += 1;
        });
    }
    let n = f64::from(n_kings);
    println!(
        "{n_kings}: even {:.3}, weighted {:.3}, the guess {:.3}",
        even / n,
        weighted / n,
        said / n
    );
    assert!(n_kings > 50, "{n_kings}");
    assert!(right > 0.7 * n, "right {right} of {n_kings}");
    assert!(weighted > even + 0.1 * n, "{even} {weighted}");
}

/// Klop and berač keep the even draws (out of the spec's scope).
#[test]
fn klop_and_berac_stay_as_they_are() {
    let mut seen = [0, 0];
    for n in 0..8u64 {
        let mut game = Game::new(&Deal::from_seed(44_500 + n), Seat::ALL[(n % 4) as usize]);
        let target = [Contract::Klop, Contract::Berac][(n % 2) as usize];
        while game.phase() != Phase::Over {
            let legal = game.legal_actions();
            let decision = answer(&game);
            let mut action = decision.most_likely();
            if matches!(game.phase(), Phase::Bidding | Phase::ContractChoice) {
                action = if legal.contains(Action::Bid(target)) {
                    Action::Bid(target)
                } else if legal.contains(Action::Pass) {
                    Action::Pass
                } else {
                    action
                };
            }
            if game.phase() == Phase::Play
                && legal.len() > 1
                && game.public().contract() == Some(target)
            {
                let view = view_of(&game);
                assert_eq!(
                    choose_card_likely(&decision, &view, REDRAWS, likely(POOL, 100)),
                    choose_card(&decision, &view)
                );
                seen[(n % 2) as usize] += 1;
            }
            game.apply(action).unwrap();
        }
    }
    assert!(seen.iter().all(|&s| s > 20), "{seen:?}");
}

/// Spec 046, criterion 1: the free numbers set to today's give today's
/// choice, and the names go both ways.
#[test]
fn the_tuned_rule_with_todays_numbers_is_todays_rule() {
    let rule = |name: &str| ChoiceRule::from_name(name).unwrap();
    for name in ["tuned-512-0.5-128-2", "tuned-2048-1-512-0.25"] {
        assert_eq!(rule(name).name(), name);
    }
    for name in [
        "tuned-512-0.5-128",
        "tuned-512-0.5-0-2",
        "tuned-512-0.5-128-2-1",
        "tuned-128-0.5-512-2",
        "tuned-0-0.5-128-2",
    ] {
        assert_eq!(ChoiceRule::from_name(name), None, "{name}");
    }
    tuned_as_today(0..3, 50);
}

#[test]
#[ignore = "1,000 decisions; run by hand for spec 046"]
fn the_tuned_rule_with_todays_numbers_on_a_thousand_decisions() {
    tuned_as_today(0..34, 1000);
}

fn tuned_as_today(deals: std::ops::Range<u64>, want: usize) {
    let rule = |name: &str| ChoiceRule::from_name(name).unwrap();
    let (mut seen, mut other) = (0, 0);
    for n in deals {
        cards(46_100, n, |game, decision| {
            let view = view_of(game);
            let today = rule("likely-512-0.5").card(decision, &view);
            assert_eq!(rule("tuned-512-0.5-128-2").card(decision, &view), today);
            let more = rule("tuned-512-0.5-256-1").card(decision, &view).unwrap();
            other += usize::from(more.action != today.unwrap().action);
            seen += 1;
        });
    }
    println!("{seen} decisions, {other} other cards with other numbers");
    assert!(seen >= want && other > 0, "{seen} {other}");
}

#[test]
fn the_names_of_the_rule() {
    assert_eq!(POOL, 512);
    let rule = ChoiceRule::Likely(512, 50);
    assert_eq!(rule.name(), "likely-512-0.5");
    for name in ["likely-512-0.5", "likely:512:0.5"] {
        assert_eq!(ChoiceRule::from_name(name), Some(rule), "{name}");
    }
    assert_eq!(rule.draws(), Some(REDRAWS));
    for wrong in [
        "likely",
        "likely-512",
        "likely-0-0.5",
        "likely-0512-0.5",
        "likely-64-0.5",
        "likely-512-0.505",
        "likely-512-0.5-1",
    ] {
        assert_eq!(ChoiceRule::from_name(wrong), None, "{wrong}");
    }
}

/// The coach and the bots ask the rule itself for the card (criterion 18).
#[test]
fn a_rule_gives_the_card_of_its_search() {
    let said = |c: Option<PlayChoice>| c.map(|c| c.guessed);
    let new = ChoiceRule::from_name("likely-512-0.5").unwrap();
    let mut seen = 0;
    cards(4_409_300, 0, |game, decision| {
        let view = view_of(game);
        let card = |rule: ChoiceRule| rule.card(decision, &view);
        assert_eq!(card(ChoiceRule::Search), choose_card(decision, &view));
        let fits = choose_card_likely(decision, &view, REDRAWS, likely(512, 50));
        assert!(fits.is_some());
        assert_eq!(card(new), fits);
        assert_eq!(said(card(new)), Some(true));
        assert_eq!(said(card(ChoiceRule::Search)), Some(false));
        assert_eq!(card(ChoiceRule::LikelyEverywhere), None);
        seen += 1;
    });
    assert!(seen > 20);
}

/// D384: the functions that say what the agent does take the likely search,
/// for an agent with no belief network. The
/// positions hold cards where the old one chooses another card. The changed
/// hands of "Zakaj?" are checked in `attribution.rs`.
#[test]
fn the_agent_plays_the_likely_search_everywhere() {
    assert_eq!(ChoiceRule::agent_of(&model()).name(), "likely-512-0.5");
    let (mut seen, mut other) = (0, 0);
    for n in 0..4 {
        cards(4_409_400, n, |game, decision| {
            let view = view_of(game);
            let new = choose_card_likely(decision, &view, REDRAWS, likely(512, 50)).unwrap();
            assert_eq!(agent_card(decision, &view), Some(new.clone()));
            assert_eq!(agent_choice(decision, &view), new.action);
            assert_eq!(ChoiceRule::AGENT.card(decision, &view), Some(new.clone()));
            let old = choose_card(decision, &view).unwrap().action;
            if old != new.action {
                assert_eq!(agent_action(&model(), &view), new.action);
                #[cfg(feature = "arena")]
                assert_eq!(choice_of(&model(), &view), new.action);
                other += 1;
            }
            seen += 1;
        });
    }
    assert!(seen > 80 && other >= 3, "{seen} cards, {other} others");
}

/// The search takes the draws the weights speak for. Its values and errors
/// are counted a second time: the weight as a product of shares, the error
/// from how often each draw was taken.
#[test]
fn the_search_plays_the_draws_that_were_taken() {
    let (mut compared, mut repeated) = (0, 0);
    for n in 0..2 {
        cards(44_600, n, |game, decision| {
            if game.public().contract().unwrap().is_negative() {
                return;
            }
            let view = view_of(game);
            let me = view.seat();
            let actions: Vec<Action> = view.legal().iter().collect();
            let stream = view_stream(&view);
            let plan = likely(200, 50);
            let (eval, worth, _) = evaluate_likely(decision, &view, &actions, 128, stream, plan);
            let guess = Guess::new(decision, &view);
            let mut redrawer = Redrawer::from_view(game.public(), game.private(me));
            let pool: Vec<Game> = (0..800)
                .filter_map(|t| redrawer.draw(draw_stream(stream, t)).ok())
                .map(|r| r.game)
                .take(200)
                .collect();
            let ln: Vec<f64> =
                pool.iter()
                    .map(|g| {
                        let hands = g.full().hands();
                        let shares = guess.unseen().into_iter().map(|card| {
                            guess.share(card, place(&hands, me, card)).max(SHARE_FLOOR)
                        });
                        shares.product::<f64>().sqrt().ln()
                    })
                    .collect();
            let u = (draw_stream(stream, u64::MAX) >> 11) as f64 / (1u64 << 53) as f64;
            let counts = resample(&ln, 128, u);
            let squares: f64 = counts.iter().map(|&c| f64::from(c * c)).sum();
            assert!((worth - 128.0 * 128.0 / squares).abs() < 1e-9);
            repeated += usize::from(worth < 100.0);
            // By action: how often each draw counts and what it gave.
            let mut results = Vec::new();
            for (values, &action) in eval.values.iter().zip(&actions) {
                let result: Vec<f64> = pool
                    .iter()
                    .map(|g| {
                        let mut g = g.clone();
                        g.apply(action).unwrap();
                        rule_playout(&g, me)
                    })
                    .collect();
                let want: Vec<f64> = result
                    .iter()
                    .zip(&counts)
                    .flat_map(|(&v, &c)| std::iter::repeat_n(v, c as usize))
                    .collect();
                assert_eq!(values, &want);
                results.push(result);
            }
            let choice = choose_card_likely(decision, &view, 128, plan).unwrap();
            let of = |a: Action| &results[actions.iter().position(|&x| x == a).unwrap()];
            for card in &choice.cards {
                let gaps: Vec<(f64, f64)> = of(choice.action)
                    .iter()
                    .zip(of(card.action))
                    .zip(&counts)
                    .map(|((a, b), &c)| (a - b, f64::from(c) / 128.0))
                    .collect();
                let mean: f64 = gaps.iter().map(|(d, w)| d * w).sum();
                let spread: f64 = gaps.iter().map(|(d, w)| w * (d - mean).powi(2)).sum();
                assert!((card.loss - mean).abs() < 1e-9);
                assert!((card.error - (spread / (worth - 1.0)).sqrt()).abs() < 1e-9);
            }
            compared += 1;
        });
    }
    assert!(compared > 20 && repeated > 5, "{compared}, {repeated}");
}
