//! Spec 022, criteria 1 and 3 to 7: the encoder from a seat's views and the
//! network bot `net`. The network is the release `models/tarok-c1`.

mod common;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::arena::deal_of;
use tarok_bots::net::{self, Model, NetBot, draw, exp_neg, observe, probabilities, uniform};
use tarok_bots::{Bot, BotKind, BotView, Key, Letter};
use tarok_engine::encode::{self, MAX_TOKENS, N_ACTIONS, STATE_FEATURES, TOKEN_FIELDS};
use tarok_engine::{ActionSet, Game, Phase, Seat};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c1/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("the release loads"))
    }))
}

fn key(seed: u64, deal: u64, seat: usize, letter: Letter) -> Key {
    Key {
        seed,
        deal,
        seat: seat as u8,
        letter,
    }
}

/// The view of `seat` now: its legal set when it is to act, else empty.
fn view_for(game: &Game, seat: Seat) -> BotView<'_> {
    let legal = if game.to_act() == Some(seat) {
        game.legal_actions()
    } else {
        ActionSet::EMPTY
    };
    BotView::new(game.public(), game.private(seat), legal)
}

/// Criterion 1: on every decision of 2,000 deals played by `random` and
/// 2,000 played by `rule-v0`, the encoder from the views writes, for all
/// four seats, what the encoder from the game writes.
#[test]
fn c01_the_encoder_from_the_views_writes_what_the_game_encoder_writes() {
    let mut phases = std::collections::BTreeSet::new();
    let mut checked = 0u64;
    for kind in [BotKind::Random, BotKind::RuleV0] {
        for d in 0..2_000u64 {
            let (_, deal, dealer) = deal_of(22_001, d);
            let mut game = Game::new(&deal, dealer);
            let mut bots: Vec<_> = (0..4)
                .map(|s| kind.make(key(22_001, d, s, Letter::A)))
                .collect();
            loop {
                for seat in Seat::ALL {
                    let mut tokens = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
                    let n = encode::write_tokens(&game, seat, &mut tokens);
                    let mut state = vec![0f32; STATE_FEATURES];
                    encode::write_state(&game, seat, &mut state);
                    let mut mask = vec![false; N_ACTIONS];
                    encode::write_mask(&game, seat, &mut mask);
                    let o = net::observe_views(
                        game.public(),
                        game.private(seat),
                        view_for(&game, seat).legal(),
                    );
                    assert_eq!(o.n_tokens, n, "{kind:?} deal {d}");
                    assert_eq!(o.tokens, tokens, "{kind:?} deal {d}");
                    // Bit for bit: the same arithmetic on the same inputs.
                    let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                    assert_eq!(bits(&o.state), bits(&state), "{kind:?} deal {d}");
                    assert_eq!(o.mask, mask, "{kind:?} deal {d}");
                    checked += 1;
                }
                if game.phase() == Phase::Over {
                    break;
                }
                phases.insert(format!("{:?}", game.phase()));
                let seat = game.to_act().unwrap();
                let choice = bots[seat.index()].act(&view_for(&game, seat));
                game.apply(choice.action).unwrap();
            }
        }
    }
    // Every phase with a decision occurs.
    for phase in [
        "Bidding",
        "KingCall",
        "TalonPick",
        "Discard",
        "Announcements",
        "Play",
    ] {
        assert!(phases.contains(phase), "{phase} never occurred: {phases:?}");
    }
    assert!(checked > 400_000, "{checked}");
}

/// Criterion 4: the net bot's stream uses letter indexes 2 (as A) and 3
/// (as B); the streams of letters A and B are as before spec 022 (values
/// from the formula of spec 011, computed outside Rust).
#[test]
fn c04_the_letters_a_and_b_keep_their_streams_and_net_has_its_own() {
    assert_eq!(
        key(12_345, 67, 2, Letter::A).stream(),
        0xea50_6c5e_0cc8_ab55
    );
    assert_eq!(
        key(12_345, 67, 2, Letter::B).stream(),
        0xcd25_c9db_3e9c_5163
    );
    let a = key(12_345, 67, 2, Letter::A);
    let b = key(12_345, 67, 2, Letter::B);
    assert_eq!(net::net_letter_index(a), 2);
    assert_eq!(net::net_letter_index(b), 3);
    let streams = [
        a.stream(),
        b.stream(),
        a.stream_with_letter(2),
        a.stream_with_letter(3),
    ];
    for i in 0..4 {
        for j in i + 1..4 {
            assert_ne!(streams[i], streams[j]);
        }
    }
    // A net bot draws on its own letter, not on the random bots' A or B.
    let m = model();
    let na = NetBot::new(Arc::clone(&m), a);
    let nb = NetBot::new(Arc::clone(&m), b);
    assert_eq!(na.stream(), a.stream_with_letter(2));
    assert_eq!(nb.stream(), b.stream_with_letter(3));
    assert_ne!(na.stream(), a.stream());
    assert_ne!(nb.stream(), b.stream());
}

/// Criterion 4: only legal slots are drawn, for every u in [0, 1).
#[test]
fn c04_only_legal_slots_are_drawn() {
    // Four actions spread over the slots.
    let slots: Vec<usize> = [3usize, 40, 91, 140]
        .into_iter()
        .map(|from| {
            (from..N_ACTIONS)
                .find(|&s| tarok_engine::Action::from_slot(s).is_some())
                .unwrap()
        })
        .collect();
    let legal: ActionSet = slots
        .iter()
        .map(|&s| tarok_engine::Action::from_slot(s).unwrap())
        .collect();
    let mut logits = vec![f32::NEG_INFINITY; N_ACTIONS];
    for (i, &s) in slots.iter().enumerate() {
        logits[s] = i as f32 - 1.0;
    }
    // A large logit at an illegal slot is never drawn.
    let illegal = (0..N_ACTIONS).find(|s| !slots.contains(s)).unwrap();
    logits[illegal] = 50.0;
    for u in [0.0, 1e-12, 0.25, 0.5, 0.999_999, 1.0 - f64::EPSILON] {
        let slot = draw(&logits, legal, u);
        assert!(slots.contains(&slot), "{u}: {slot}");
    }
}

/// The exponential of the draw: within 2e-15 of the platform's `exp`.
#[test]
fn c04_exp_neg_is_exact_enough() {
    let mut x = 0.0f64;
    while x > -700.0 {
        let want = x.exp();
        let got = exp_neg(x);
        assert!(
            ((got - want) / want).abs() < 2e-15,
            "x {x}: {got} vs {want}"
        );
        x -= 0.013_7;
    }
    assert_eq!(exp_neg(0.0), 1.0);
    assert_eq!(exp_neg(-800.0), 0.0);
}

/// Plays deal `d` with the net bot in seats 1 to 3 and `rule-v0` in seat
/// 0. Returns the actions and, per net decision, the cached logits, the
/// prefix logits and the tokens in the cache after the step.
struct Played {
    actions: Vec<usize>,
    cached_vs_prefix: Vec<(Vec<u32>, Vec<u32>)>,
    cache_lengths: Vec<(usize, usize)>,
}

fn play_net(seed: u64, d: u64) -> Played {
    let (_, deal, dealer) = deal_of(seed, d);
    let mut game = Game::new(&deal, dealer);
    let m = model();
    let mut rule = BotKind::RuleV0.make(key(seed, d, 0, Letter::A));
    let mut nets: Vec<NetBot> = (1..4)
        .map(|s| NetBot::new(Arc::clone(&m), key(seed, d, s, Letter::A)))
        .collect();
    for n in &nets {
        assert_eq!(n.cached(), 0, "a new deal starts with an empty cache");
    }
    // Shadows of the three bots: the same keys, stepped at every decision of
    // their seat, so their caches grow step by step as the bots' do. Their
    // outputs are compared with the prefix path (review of spec 022).
    let mut shadows: Vec<NetBot> = (1..4)
        .map(|s| NetBot::new(Arc::clone(&m), key(seed, d, s, Letter::A)))
        .collect();
    let mut played = Played {
        actions: Vec::new(),
        cached_vs_prefix: Vec::new(),
        cache_lengths: Vec::new(),
    };
    let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    while game.phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let view = view_for(&game, seat);
        let choice = if seat.index() == 0 {
            rule.act(&view)
        } else {
            let bot = &mut nets[seat.index() - 1];
            let cached = shadows[seat.index() - 1].outputs(&view).unwrap();
            if played.cached_vs_prefix.len() < 40 {
                let o = observe(&view);
                let prefix = m.prefix(&o.tokens, o.n_tokens, &o.state, &o.mask).unwrap();
                played
                    .cached_vs_prefix
                    .push((bits(&cached[..N_ACTIONS]), bits(&prefix[..N_ACTIONS])));
            }
            let c = bot.act(&view);
            played
                .cache_lengths
                .push((bot.cached(), observe(&view).n_tokens));
            c
        };
        played.actions.push(choice.action.slot());
        game.apply(choice.action).unwrap();
    }
    played
}

/// Criteria 3 and 5: the same key and the same decisions before give the
/// same action; a bot rebuilt by replaying the deal draws the same; the
/// cached path equals the prefix path bit for bit.
#[test]
fn c03_c05_the_same_key_and_decisions_give_the_same_actions() {
    for d in 0..6 {
        let first = play_net(22_005, d);
        let again = play_net(22_005, d);
        assert_eq!(first.actions, again.actions, "deal {d}");
        for (cached, prefix) in &first.cached_vs_prefix {
            assert_eq!(cached, prefix, "deal {d}");
        }
    }
    // Another seed gives other games.
    assert_ne!(play_net(22_005, 0).actions, play_net(22_006, 0).actions);
}

/// Criterion 7: after each step the cache holds exactly the seat's tokens.
#[test]
fn c07_the_cache_holds_the_seats_tokens() {
    for d in 0..4 {
        let p = play_net(22_007, d);
        assert!(!p.cache_lengths.is_empty());
        for (cached, tokens) in p.cache_lengths {
            assert_eq!(cached, tokens, "deal {d}");
        }
    }
}

/// The critical value of chi-square with `df` degrees of freedom at 0.1%
/// (Wilson and Hilferty; z = 3.0902).
fn chi_square_critical(df: usize) -> f64 {
    let k = df as f64;
    let a = 2.0 / (9.0 * k);
    k * (1.0 - a + 3.0902 * a.sqrt()).powi(3)
}

/// The chi-square statistic and its degrees of freedom, with the rarest
/// actions pooled until each expected count is at least 5.
fn chi_square(counts: &[(f64, u64)], n: u64) -> (f64, usize) {
    let mut cells: Vec<(f64, u64)> = counts.iter().map(|&(p, c)| (p * n as f64, c)).collect();
    cells.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut pooled = Vec::new();
    let (mut e, mut c) = (0.0, 0u64);
    for (expected, count) in cells {
        e += expected;
        c += count;
        if e >= 5.0 {
            pooled.push((e, c));
            e = 0.0;
            c = 0;
        }
    }
    if e > 0.0 {
        match pooled.last_mut() {
            Some(last) => {
                last.0 += e;
                last.1 += c;
            }
            None => pooled.push((e, c)),
        }
    }
    let stat = pooled
        .iter()
        .map(|&(e, c)| (c as f64 - e).powi(2) / e)
        .sum();
    (stat, pooled.len().saturating_sub(1))
}

/// 20 states with at least three legal actions, from a deal series played
/// by `rule-v0`: the logits and the legal set of each.
fn fixed_states() -> Vec<(Vec<f32>, ActionSet)> {
    let m = model();
    let mut out = Vec::new();
    let mut d = 0;
    while out.len() < 20 {
        let (_, deal, dealer) = deal_of(22_006, d);
        let mut game = Game::new(&deal, dealer);
        let mut bots: Vec<_> = (0..4)
            .map(|s| BotKind::RuleV0.make(key(22_006, d, s, Letter::A)))
            .collect();
        let mut taken = 0;
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            let view = view_for(&game, seat);
            if view.legal().len() >= 3 && taken < 3 && out.len() < 20 {
                let o = observe(&view);
                let p = m.prefix(&o.tokens, o.n_tokens, &o.state, &o.mask).unwrap();
                out.push((p[..N_ACTIONS].to_vec(), view.legal()));
                taken += 1;
            }
            let c = bots[seat.index()].act(&view);
            game.apply(c.action).unwrap();
        }
        d += 1;
    }
    out
}

/// Draws 20,000 times on each state with stream `stream`, with `pick`.
fn draws_pass(pick: impl Fn(&[f32], ActionSet, f64) -> usize) -> Vec<(f64, f64, usize)> {
    let mut results = Vec::new();
    for (i, (logits, legal)) in fixed_states().iter().enumerate() {
        let p = probabilities(logits, *legal);
        let mut counts = vec![0u64; N_ACTIONS];
        let stream = key(22_006, i as u64, 1, Letter::A).stream_with_letter(2);
        for n in 0..20_000u64 {
            counts[pick(logits, *legal, uniform(stream, n))] += 1;
        }
        let cells: Vec<(f64, u64)> = p.iter().map(|&(s, q)| (q, counts[s])).collect();
        let (stat, df) = chi_square(&cells, 20_000);
        results.push((stat, chi_square_critical(df.max(1)), df));
    }
    results
}

/// Criterion 6: on 20 fixed states, 20,000 draws each with a fixed seed,
/// the counts pass a chi-square test at 0.1% (rare actions pooled).
#[test]
fn c06_the_draws_follow_the_policy() {
    let results = draws_pass(draw);
    let mut with_choice = 0;
    for (i, (stat, critical, df)) in results.iter().enumerate() {
        if *df > 0 {
            with_choice += 1;
            assert!(
                stat <= critical,
                "state {i}: chi-square {stat:.1} > {critical:.1} (df {df})"
            );
        }
    }
    // The test has power: most states give the network a real choice.
    assert!(with_choice >= 10, "{with_choice} states with a choice");
}

/// Criterion 6 catches argmax: the most likely action every time fails.
#[test]
fn c06_argmax_fails_the_test() {
    let argmax = |logits: &[f32], legal: ActionSet, _u: f64| {
        legal
            .iter()
            .map(|a| a.slot())
            .max_by(|&a, &b| logits[a].partial_cmp(&logits[b]).unwrap())
            .unwrap()
    };
    let results = draws_pass(argmax);
    assert!(
        results
            .iter()
            .any(|(stat, critical, df)| *df > 0 && stat > critical),
        "argmax passed the test"
    );
}

/// Criterion 9 (reported, not gated): the native decision time of the net
/// bot on one thread. Run with
/// `cargo test --release --test net_bot -- --ignored --nocapture`.
#[test]
#[ignore]
fn c09_native_decision_time() {
    let m = model();
    let mut times = Vec::new();
    for d in 0..40 {
        let (_, deal, dealer) = deal_of(22_009, d);
        let mut game = Game::new(&deal, dealer);
        let mut bots: Vec<NetBot> = (0..4)
            .map(|s| NetBot::new(Arc::clone(&m), key(22_009, d, s, Letter::A)))
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            let view = view_for(&game, seat);
            let start = std::time::Instant::now();
            let c = bots[seat.index()].act(&view);
            times.push(start.elapsed().as_secs_f64() * 1e3);
            game.apply(c.action).unwrap();
        }
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize];
    println!(
        "net bot, native, one thread: {} decisions, median {:.2} ms, p95 {:.2} ms",
        times.len(),
        at(0.5),
        at(0.95)
    );
}
