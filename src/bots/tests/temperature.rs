//! Spec 032 part 1b, criteria 23 to 25: the temperature in card play
//! (D217 to D221). Written before the code. The network is the release
//! `models/tarok-c1`.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::arena::deal_of;
use tarok_bots::net::{
    ChoiceRule, MAX_TEMPERATURE_HUNDREDTHS, Model, NetBot, choose, draw_tempered, most_likely,
    tempered_probabilities, uniform,
};
use tarok_bots::{Bot, BotView, Key, Letter};
use tarok_engine::encode::N_ACTIONS;
use tarok_engine::{Action, ActionSet, Game, Phase};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/tarok-c1/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).expect("the release loads"))
    }))
}

fn key(seed: u64, deal: u64, seat: u8) -> Key {
    Key {
        seed,
        deal,
        seat,
        letter: Letter::A,
    }
}

fn legal(slots: &[usize]) -> ActionSet {
    let mut set = ActionSet::EMPTY;
    for &s in slots {
        set.insert(Action::from_slot(s).expect("a slot"));
    }
    set
}

/// Logits on the given slots; every other slot is far below.
fn logits_on(slots: &[usize], values: &[f32]) -> Vec<f32> {
    let mut logits = vec![-30.0f32; N_ACTIONS];
    for (&s, &v) in slots.iter().zip(values) {
        logits[s] = v;
    }
    logits
}

/// The softmax of logits / T over the legal slots, with the standard
/// library's `exp`: the reference for criterion 24.
fn reference(values: &[f32], t: f64) -> Vec<f64> {
    let max = values
        .iter()
        .map(|&v| f64::from(v))
        .fold(f64::NEG_INFINITY, f64::max);
    let w: Vec<f64> = values
        .iter()
        .map(|&v| ((f64::from(v) - max) / t).exp())
        .collect();
    let total: f64 = w.iter().sum();
    w.iter().map(|x| x / total).collect()
}

fn entropy(p: &[(usize, f64)]) -> f64 {
    p.iter()
        .filter(|x| x.1 > 0.0)
        .map(|&(_, q)| -q * q.ln())
        .sum()
}

const PHASES_BEFORE_PLAY: [Phase; 6] = [
    Phase::Bidding,
    Phase::ContractChoice,
    Phase::KingCall,
    Phase::TalonPick,
    Phase::Discard,
    Phase::Announcements,
];

/// The slots of one whole deal with four bots of one rule.
fn deal_slots(m: &Arc<Model>, seed: u64, d: u64, rule: ChoiceRule) -> Vec<usize> {
    let (_, deal, dealer) = deal_of(seed, d);
    let mut game = Game::new(&deal, dealer);
    let mut bots: Vec<NetBot> = (0..4)
        .map(|s| NetBot::with_rule(Arc::clone(m), key(seed, d, s), rule))
        .collect();
    let mut slots = Vec::new();
    while game.phase() != Phase::Over {
        let seat = game.to_act().expect("a seat to act");
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        let c = bots[seat.index()].act(&view);
        slots.push(c.action.slot());
        game.apply(c.action).expect("legal");
    }
    slots
}

/// Criterion 24, first item: T = 0 plays as `LikelyEverywhere` and T = 1
/// as `LikelyBeforePlay`, at every decision of the stored deals of
/// criterion 2 (seeds 32001 and 32002), same stream. The bots are
/// deterministic, so equal slot lists mean equal choices at every decision.
#[test]
fn c24_t0_is_likely_everywhere_and_t1_is_likely_before_play() {
    let m = model();
    let mut differ = 0u32;
    for (seed, deals) in [(32_001u64, 3u64), (32_002, 12)] {
        for d in 0..deals {
            let t0 = deal_slots(&m, seed, d, ChoiceRule::Tempered(0));
            assert_eq!(
                t0,
                deal_slots(&m, seed, d, ChoiceRule::LikelyEverywhere),
                "seed {seed}, deal {d}, T = 0"
            );
            let t1 = deal_slots(&m, seed, d, ChoiceRule::Tempered(100));
            assert_eq!(
                t1,
                deal_slots(&m, seed, d, ChoiceRule::LikelyBeforePlay),
                "seed {seed}, deal {d}, T = 1"
            );
            if t0 != t1 {
                differ += 1;
            }
        }
    }
    // The two rules are not the same rule: card play differs in most deals.
    assert!(
        differ >= 5,
        "T = 0 and T = 1 differ in {differ} of 15 deals"
    );
}

/// Criterion 24, second item: the probabilities are the softmax of
/// logits / T, within 1e-12, for T = 0.5 and T = 2. A planted inversion
/// (logits × T) fails here.
#[test]
fn c24_the_probabilities_are_the_softmax_of_logits_over_t() {
    let slots = [96, 101, 117, 130];
    let values = [1.0f32, 0.0, -1.0, 2.5];
    let l = logits_on(&slots, &values);
    for (hundredths, t) in [(50u16, 0.5), (200, 2.0), (100, 1.0), (300, 3.0)] {
        let p = tempered_probabilities(&l, legal(&slots), hundredths);
        let want = reference(&values, t);
        assert_eq!(p.len(), 4);
        for ((&(slot, q), &w), &s) in p.iter().zip(&want).zip(&slots) {
            assert_eq!(slot, s);
            assert!((q - w).abs() < 1e-12, "T = {t}, slot {s}: {q} against {w}");
        }
    }
}

/// Criterion 24, second item: a draw with a known uniform number returns
/// the slot whose cumulative interval holds it. The numbers are the
/// midpoints of the intervals, so rounding cannot move them.
#[test]
fn c24_a_draw_with_a_known_number_returns_the_expected_slot() {
    let slots = [96, 101, 117, 130];
    let values = [1.0f32, 0.0, -1.0, 2.5];
    let l = logits_on(&slots, &values);
    for (hundredths, t) in [(50u16, 0.5), (200, 2.0)] {
        let want = reference(&values, t);
        let mut low = 0.0;
        for (i, &w) in want.iter().enumerate() {
            let u = low + w / 2.0;
            assert_eq!(
                draw_tempered(&l, legal(&slots), u, hundredths),
                slots[i],
                "T = {t}, u = {u}"
            );
            low += w;
        }
    }
}

/// Criterion 24, third item: a higher T gives a flatter distribution.
#[test]
fn c24_the_entropy_rises_with_t() {
    let slots = [90, 95, 100, 105, 110, 115];
    let l = logits_on(&slots, &[3.0, 1.5, 0.0, -0.5, -2.0, 0.7]);
    let h: Vec<f64> = [25u16, 50, 100, 200, 300]
        .iter()
        .map(|&t| entropy(&tempered_probabilities(&l, legal(&slots), t)))
        .collect();
    for pair in h.windows(2) {
        assert!(pair[0] < pair[1], "entropies {h:?}");
    }
    // Never above the entropy of an even choice.
    assert!(h[4] < (slots.len() as f64).ln());
}

/// Criterion 24, fourth item: at T = 0 a tie goes to the lowest slot, as
/// `most_likely`.
#[test]
fn c24_at_t0_a_tie_goes_to_the_lowest_slot() {
    let slots = [93, 104, 120];
    let l = logits_on(&slots, &[0.5, 1.25, 1.25]);
    for i in 0..50u64 {
        let u = uniform(41, i);
        assert_eq!(
            choose(ChoiceRule::Tempered(0), Phase::Play, &l, legal(&slots), u),
            104
        );
    }
    assert_eq!(most_likely(&l, legal(&slots)), 104);
}

/// Criterion 24, fourth item: the smallest T, 0.01, with a large logit
/// spread gives no NaN; the weights of far slots are 0, not NaN.
#[test]
fn c24_the_smallest_t_gives_no_nan() {
    let slots = [91, 99, 108, 126];
    let l = logits_on(&slots, &[30.0, -30.0, 0.0, 29.99]);
    let p = tempered_probabilities(&l, legal(&slots), 1);
    assert!(p.iter().all(|x| x.1.is_finite()), "{p:?}");
    let total: f64 = p.iter().map(|x| x.1).sum();
    assert!((total - 1.0).abs() < 1e-12, "{p:?}");
    assert_eq!(p[1].1, 0.0);
    assert_eq!(p[2].1, 0.0);
    // 0.01 / 0.01 = 1: the two top slots keep about e : 1.
    assert!(
        (p[0].1 / p[3].1 - std::f64::consts::E).abs() < 1e-3,
        "{p:?}"
    );
    for i in 0..200u64 {
        let s = draw_tempered(&l, legal(&slots), uniform(43, i), 1);
        assert!(s == 91 || s == 126, "{s}");
    }
}

/// Criterion 23 and reading 5: before Play every temperature takes the
/// most likely slot. A planted fault that applies T before Play fails here.
#[test]
fn c24_before_play_every_temperature_takes_the_most_likely() {
    let slots = [10, 20, 30];
    let l = logits_on(&slots, &[-1.2, -0.5, -1.0]);
    let set = legal(&slots);
    for t in [0u16, 1, 50, 100, 300, MAX_TEMPERATURE_HUNDREDTHS] {
        for i in 0..100u64 {
            let u = uniform(19, i);
            for phase in PHASES_BEFORE_PLAY {
                assert_eq!(
                    choose(ChoiceRule::Tempered(t), phase, &l, set, u),
                    20,
                    "T = {t} hundredths, {phase:?}"
                );
            }
        }
    }
    // In Play a high T does draw the other slots.
    let seen: std::collections::BTreeSet<usize> = (0..300u64)
        .map(|i| {
            choose(
                ChoiceRule::Tempered(300),
                Phase::Play,
                &l,
                set,
                uniform(19, i),
            )
        })
        .collect();
    assert_eq!(seen.len(), 3, "{seen:?}");
}

/// Criterion 23: in Play, T = 1 draws exactly as `draw` (the same weights
/// and the same loop), and T = 0 takes the most likely slot.
#[test]
fn c24_in_play_t1_is_the_draw_and_t0_the_most_likely() {
    let slots = [10, 20, 30];
    let l = logits_on(&slots, &[-1.2, -0.5, -1.0]);
    let set = legal(&slots);
    for i in 0..500u64 {
        let u = uniform(23, i);
        assert_eq!(
            choose(ChoiceRule::Tempered(100), Phase::Play, &l, set, u),
            choose(ChoiceRule::Draw, Phase::Play, &l, set, u)
        );
        assert_eq!(choose(ChoiceRule::Tempered(0), Phase::Play, &l, set, u), 20);
    }
}

/// Criterion 23 and 24, last item: names. One T has one name; the command
/// line's `tempered:T` and the file name's `tempered-T` both parse; a value
/// that is not 0 to 10 with at most two decimals is refused.
#[test]
fn c23_names_of_the_tempered_rule() {
    assert!(!ChoiceRule::ALL.contains(&ChoiceRule::Tempered(100)));
    assert_eq!(MAX_TEMPERATURE_HUNDREDTHS, 1_000);
    for (name, hundredths) in [
        ("tempered:0.5", 50u16),
        ("tempered:0.50", 50),
        ("tempered-0.5", 50),
        ("tempered:0", 0),
        ("tempered:1", 100),
        ("tempered:1.0", 100),
        ("tempered:2.05", 205),
        ("tempered:10", 1_000),
        ("tempered:10.00", 1_000),
        ("tempered:0.01", 1),
    ] {
        assert_eq!(
            ChoiceRule::from_name(name),
            Some(ChoiceRule::Tempered(hundredths)),
            "{name}"
        );
    }
    for (hundredths, name) in [
        (0u16, "tempered-0"),
        (1, "tempered-0.01"),
        (50, "tempered-0.5"),
        (100, "tempered-1"),
        (150, "tempered-1.5"),
        (205, "tempered-2.05"),
        (1_000, "tempered-10"),
    ] {
        let rule = ChoiceRule::Tempered(hundredths);
        assert_eq!(rule.name(), name);
        assert_eq!(ChoiceRule::from_name(&rule.name()), Some(rule));
    }
    for bad in [
        "tempered:-1",
        "tempered:nan",
        "tempered:NaN",
        "tempered:inf",
        "tempered:10.01",
        "tempered:11",
        "tempered:0.005",
        "tempered:",
        "tempered:.5",
        "tempered:1.",
        "tempered:1e1",
        "tempered:+1",
        "tempered: 1",
        "tempered:0x1",
        "tempered",
        "tempered:1:2",
    ] {
        assert_eq!(ChoiceRule::from_name(bad), None, "{bad}");
    }
    // The four rules of part 1 keep their names.
    assert_eq!(
        ChoiceRule::from_name("likely-before-play"),
        Some(ChoiceRule::LikelyBeforePlay)
    );
}

/// Criterion 25: the arena takes `tempered:T` for a net bot, writes
/// `:tempered-T` into the bot's name, and refuses a T out of range.
#[test]
fn c25_the_arena_takes_a_temperature() {
    let dir = std::env::temp_dir().join(format!("temperature-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temp folder");
    let out = dir.join("m");
    let model =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c1/model.safetensors");
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_arena"))
        .args([
            "--a",
            "net",
            "--b",
            "net",
            "--deals",
            "2",
            "--seed",
            "32005",
            "--threads",
            "2",
        ])
        .args(["--a-choice", "tempered:0.50", "--b-choice", "tempered:2"])
        .arg("--model")
        .arg(&model)
        .arg("--out")
        .arg(&out)
        .arg("--overwrite")
        .status()
        .expect("the arena runs");
    assert!(status.success());
    let text = std::fs::read_to_string(dir.join("m.json")).expect("the summary");
    let name = |field: &str| {
        text.split(&format!("\"{field}\":"))
            .nth(1)
            .expect("the field")
            .split('"')
            .nth(1)
            .expect("a name")
            .to_string()
    };
    assert!(name("a").ends_with(":tempered-0.5"), "{}", name("a"));
    assert!(name("b").ends_with(":tempered-2"), "{}", name("b"));
    for bad in ["tempered:11", "tempered:0.005"] {
        let status = std::process::Command::new(env!("CARGO_BIN_EXE_arena"))
            .args([
                "--a", "net", "--b", "rule-v0", "--deals", "1", "--seed", "1",
            ])
            .args(["--a-choice", bad])
            .arg("--model")
            .arg(&model)
            .arg("--out")
            .arg(&out)
            .status()
            .expect("the arena runs");
        assert_eq!(status.code(), Some(2), "{bad}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Criterion 23: the maker of the arena carries a tempered rule. Two seats
/// of the same key, one from the maker and one direct, play the same deal.
#[test]
fn c23_a_tempered_bot_from_the_maker_equals_a_direct_one() {
    let m = model();
    let maker = tarok_bots::NetMaker {
        model: Arc::clone(&m),
        name: "net:test:tempered-1.5".into(),
        rule: ChoiceRule::Tempered(150),
    };
    for d in 0..2u64 {
        let (_, deal, dealer) = deal_of(32_006, d);
        let mut game = Game::new(&deal, dealer);
        let mut from_maker: Vec<Box<dyn Bot>> =
            (0..4).map(|s| maker.make(key(32_006, d, s))).collect();
        let mut direct: Vec<NetBot> = (0..4)
            .map(|s| {
                NetBot::with_rule(Arc::clone(&m), key(32_006, d, s), ChoiceRule::Tempered(150))
            })
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().expect("a seat to act");
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let a = from_maker[seat.index()].act(&view).action;
            let b = direct[seat.index()].act(&view).action;
            assert_eq!(a, b, "deal {d}");
            game.apply(a).expect("legal");
        }
    }
}
