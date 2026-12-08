//! Spec 032, criteria 1 to 3: the net bot's choice rule (D204, D209).
//! Written before the code. The network is the release `models/tarok-c1`.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::arena::deal_of;
use tarok_bots::net::{
    ChoiceRule, Model, NetBot, choose, draw, draw_above, most_likely, probabilities, uniform,
};
use tarok_bots::{Bot, BotView, Key, Letter, NetMaker};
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

/// Logits that give the legal slots the probabilities `p` (in slot order).
fn logits_for(slots: &[usize], p: &[f64]) -> Vec<f32> {
    let mut logits = vec![-30.0f32; N_ACTIONS];
    for (&s, &q) in slots.iter().zip(p) {
        logits[s] = q.ln() as f32;
    }
    logits
}

const PHASES_BEFORE_PLAY: [Phase; 6] = [
    Phase::Bidding,
    Phase::ContractChoice,
    Phase::KingCall,
    Phase::TalonPick,
    Phase::Discard,
    Phase::Announcements,
];

#[test]
fn c01_the_rules_have_names_and_draw_is_the_default() {
    assert_eq!(ChoiceRule::default(), ChoiceRule::Draw);
    for rule in ChoiceRule::ALL {
        assert_eq!(ChoiceRule::from_name(&rule.name()), Some(rule));
    }
    let names: Vec<_> = ChoiceRule::ALL.iter().map(|r| r.name()).collect();
    assert_eq!(
        names,
        [
            "draw",
            "likely-before-play",
            "likely-everywhere",
            "drop-under-10"
        ]
    );
    assert_eq!(ChoiceRule::from_name("argmax"), None);
}

#[test]
fn c02_most_likely_takes_the_highest_and_a_tie_goes_to_the_lowest_slot() {
    let slots = [5, 7, 9];
    assert_eq!(
        most_likely(&logits_for(&slots, &[0.2, 0.5, 0.3]), legal(&slots)),
        7
    );
    assert_eq!(
        most_likely(&logits_for(&slots, &[0.2, 0.4, 0.4]), legal(&slots)),
        7
    );
    assert_eq!(
        most_likely(&logits_for(&slots, &[1.0, 1.0, 1.0]), legal(&slots)),
        5
    );
    // An illegal slot with a higher logit is never taken.
    let mut l = logits_for(&slots, &[0.2, 0.5, 0.3]);
    l[6] = 10.0;
    assert_eq!(most_likely(&l, legal(&slots)), 7);
}

#[test]
fn c02_drop_under_10_never_takes_a_slot_under_ten_percent() {
    let slots = [3, 4, 8, 11];
    let l = logits_for(&slots, &[0.05, 0.5, 0.09, 0.36]);
    let mut seen = [0u32; 4];
    for i in 0..2_000u64 {
        let s = draw_above(&l, legal(&slots), uniform(99, i), 0.10);
        let at = slots.iter().position(|&x| x == s).expect("a legal slot");
        seen[at] += 1;
    }
    assert_eq!(seen[0], 0, "slot 3 (5%) dropped");
    assert_eq!(seen[2], 0, "slot 8 (9%) dropped");
    // The rest are drawn in proportion: 0.5 / 0.86 and 0.36 / 0.86.
    let share = f64::from(seen[1]) / 2_000.0;
    assert!(
        (share - 0.5 / 0.86).abs() < 0.04,
        "share of slot 4: {share}"
    );
    assert!(seen[3] > 0);
}

/// Ten equal slots are exactly 0.10 each: all are kept (`>=`, reading 3).
#[test]
fn c02_drop_under_10_keeps_a_slot_of_exactly_ten_percent() {
    let slots: Vec<usize> = (90..100).collect();
    let l = logits_for(&slots, &[0.1; 10]);
    let mut seen = std::collections::BTreeSet::new();
    for i in 0..500u64 {
        seen.insert(draw_above(&l, legal(&slots), uniform(7, i), 0.10));
    }
    assert_eq!(seen.len(), 10, "{seen:?}");
}

#[test]
fn c02_drop_under_10_with_none_left_takes_the_most_likely() {
    let slots: Vec<usize> = (90..102).collect();
    let mut p = [1.0 / 12.0; 12];
    p[4] += 0.001;
    let total: f64 = p.iter().sum();
    let p: Vec<f64> = p.iter().map(|x| x / total).collect();
    let l = logits_for(&slots, &p);
    for i in 0..50u64 {
        assert_eq!(draw_above(&l, legal(&slots), uniform(5, i), 0.10), 94);
    }
}

#[test]
fn c02_choose_follows_the_rule_and_the_phase() {
    let slots = [10, 20, 30];
    let l = logits_for(&slots, &[0.3, 0.6, 0.1]);
    let set = legal(&slots);
    for i in 0..200u64 {
        let u = uniform(17, i);
        let drawn = draw(&l, set, u);
        for phase in PHASES_BEFORE_PLAY {
            assert_eq!(choose(ChoiceRule::Draw, phase, &l, set, u), drawn);
            assert_eq!(choose(ChoiceRule::LikelyBeforePlay, phase, &l, set, u), 20);
            assert_eq!(choose(ChoiceRule::LikelyEverywhere, phase, &l, set, u), 20);
            assert_ne!(choose(ChoiceRule::DropUnder10, phase, &l, set, u), 30);
        }
        assert_eq!(choose(ChoiceRule::Draw, Phase::Play, &l, set, u), drawn);
        assert_eq!(
            choose(ChoiceRule::LikelyBeforePlay, Phase::Play, &l, set, u),
            drawn
        );
        assert_eq!(
            choose(ChoiceRule::LikelyEverywhere, Phase::Play, &l, set, u),
            20
        );
        assert_ne!(choose(ChoiceRule::DropUnder10, Phase::Play, &l, set, u), 30);
    }
}

/// Criterion 2, first item: in whole deals, a `LikelyBeforePlay` bot takes
/// the most likely slot before Play and, in Play, the slot a `Draw` bot of
/// the same key draws at the same decision index. Two shadows of the same
/// key see the same views: one gives the outputs, one is a `Draw` bot.
#[test]
fn c02_in_whole_deals_likely_before_play_is_argmax_then_the_same_draws() {
    let m = model();
    let mut before = 0u32;
    let mut play = 0u32;
    for d in 0..12u64 {
        let (_, deal, dealer) = deal_of(32_002, d);
        let mut game = Game::new(&deal, dealer);
        let mut bots: Vec<NetBot> = (0..4)
            .map(|s| {
                NetBot::with_rule(
                    Arc::clone(&m),
                    key(32_002, d, s),
                    ChoiceRule::LikelyBeforePlay,
                )
            })
            .collect();
        let mut shadows: Vec<NetBot> = (0..4)
            .map(|s| NetBot::new(Arc::clone(&m), key(32_002, d, s)))
            .collect();
        let mut drawers: Vec<NetBot> = (0..4)
            .map(|s| NetBot::new(Arc::clone(&m), key(32_002, d, s)))
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().expect("a seat to act");
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let out = shadows[seat.index()].outputs(&view).expect("runs");
            let p = probabilities(&out[..N_ACTIONS], view.legal());
            let best = p.iter().fold(p[0], |b, &x| if x.1 > b.1 { x } else { b }).0;
            let shadow_draw = drawers[seat.index()].act(&view).action.slot();
            let chosen = bots[seat.index()].act(&view).action;
            if game.phase() == Phase::Play {
                assert_eq!(chosen.slot(), shadow_draw, "deal {d}, play");
                play += 1;
            } else {
                assert_eq!(chosen.slot(), best, "deal {d}, {:?}", game.phase());
                before += 1;
            }
            game.apply(chosen).expect("legal");
        }
    }
    assert!(before > 100 && play > 400, "before {before}, play {play}");
}

/// Criterion 2, last item: `Draw` plays what the net bot played before
/// the change. The slots were written by the code of `6d4ce3b`.
#[test]
fn c02_draw_gives_the_same_actions_as_before() {
    const GOLDEN: [&[usize]; 3] = [
        &[
            0, 3, 4, 4, 0, 0, 5, 18, 59, 74, 66, 88, 88, 88, 88, 97, 90, 110, 94, 130, 91, 103,
            128, 143, 137, 138, 142, 119, 117, 113, 114, 112, 118, 96, 116, 122, 127, 121, 124,
            140, 136, 92, 139, 131, 135, 99, 95, 125, 111, 123, 120, 115, 101, 104, 102, 134, 98,
            109, 132, 108, 107, 106, 105,
        ],
        &[
            4, 0, 0, 0, 4, 15, 20, 70, 88, 88, 88, 88, 135, 133, 131, 92, 121, 126, 127, 122, 104,
            100, 108, 101, 120, 124, 91, 96, 136, 142, 143, 139, 95, 106, 94, 110, 93, 130, 102,
            90, 98, 116, 109, 138, 115, 112, 119, 117, 128, 132, 105, 129, 125, 141, 103, 140, 113,
            118, 114, 134,
        ],
        &[
            4, 0, 0, 0, 4, 15, 18, 59, 88, 82, 88, 88, 88, 88, 90, 102, 110, 97, 115, 95, 113, 112,
            127, 124, 92, 99, 114, 107, 117, 109, 101, 91, 104, 106, 143, 139, 140, 136, 137, 142,
            98, 138, 116, 103, 118, 108, 96, 94, 133, 100, 141, 135, 111, 121, 134, 132, 123, 128,
            131, 122, 125, 130,
        ],
    ];
    let m = model();
    for (d, golden) in GOLDEN.iter().enumerate() {
        let d = d as u64;
        let (_, deal, dealer) = deal_of(32_001, d);
        let mut game = Game::new(&deal, dealer);
        let mut bots: Vec<NetBot> = (0..4)
            .map(|s| NetBot::with_rule(Arc::clone(&m), key(32_001, d, s), ChoiceRule::Draw))
            .collect();
        let mut slots = Vec::new();
        while game.phase() != Phase::Over {
            let seat = game.to_act().expect("a seat to act");
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let c = bots[seat.index()].act(&view);
            slots.push(c.action.slot());
            game.apply(c.action).expect("legal");
        }
        assert_eq!(&slots[..], *golden, "deal {d}");
    }
}

/// Criterion 3: the arena takes a choice rule for each net bot and writes
/// it into the bot's name.
#[test]
fn c03_the_arena_takes_a_choice_for_each_net_bot() {
    let dir = std::env::temp_dir().join(format!("choice-rule-{}", std::process::id()));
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
            "32003",
            "--threads",
            "2",
        ])
        .args([
            "--a-choice",
            "likely-before-play",
            "--b-choice",
            "drop-under-10",
        ])
        .arg("--model")
        .arg(&model)
        .arg("--out")
        .arg(&out)
        .arg("--overwrite")
        .status()
        .expect("the arena runs");
    assert!(status.success());
    let text = std::fs::read_to_string(dir.join("m.json")).expect("the summary");
    let a = text
        .split("\"a\":")
        .nth(1)
        .expect("a")
        .split('"')
        .nth(1)
        .expect("a's name");
    let b = text
        .split("\"b\":")
        .nth(1)
        .expect("b")
        .split('"')
        .nth(1)
        .expect("b's name");
    assert!(a.ends_with(":likely-before-play"), "{a}");
    assert!(b.ends_with(":drop-under-10"), "{b}");
    // A wrong rule name is refused.
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_arena"))
        .args([
            "--a",
            "net",
            "--b",
            "rule-v0",
            "--deals",
            "1",
            "--seed",
            "1",
            "--a-choice",
            "argmax",
        ])
        .arg("--model")
        .arg(&model)
        .arg("--out")
        .arg(&out)
        .status()
        .expect("the arena runs");
    assert_eq!(status.code(), Some(2));
    // A choice rule on a bot that is not a net is refused.
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_arena"))
        .args([
            "--a", "rule-v0", "--b", "random", "--deals", "1", "--seed", "1",
        ])
        .args(["--a-choice", "likely-before-play"])
        .arg("--out")
        .arg(&out)
        .status()
        .expect("the arena runs");
    assert_eq!(status.code(), Some(2));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Criterion 3: the arena's maker gives bots of its rule. One deal under
/// `LikelyEverywhere` from the maker equals one from `NetBot::with_rule`.
#[test]
fn c03_the_maker_makes_bots_of_its_rule() {
    let m = model();
    let play = |bots: &mut Vec<Box<dyn Bot>>, d: u64| {
        let (_, deal, dealer) = deal_of(32_004, d);
        let mut game = Game::new(&deal, dealer);
        let mut slots = Vec::new();
        while game.phase() != Phase::Over {
            let seat = game.to_act().expect("a seat to act");
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let c = bots[seat.index()].act(&view);
            slots.push(c.action.slot());
            game.apply(c.action).expect("legal");
        }
        slots
    };
    let maker = NetMaker {
        model: Arc::clone(&m),
        name: "net:test".into(),
        rule: ChoiceRule::LikelyEverywhere,
    };
    for d in 0..2u64 {
        let mut from_maker: Vec<Box<dyn Bot>> =
            (0..4).map(|s| maker.make(key(32_004, d, s))).collect();
        let mut direct: Vec<Box<dyn Bot>> = (0..4)
            .map(|s| {
                Box::new(NetBot::with_rule(
                    Arc::clone(&m),
                    key(32_004, d, s),
                    ChoiceRule::LikelyEverywhere,
                )) as Box<dyn Bot>
            })
            .collect();
        let mut drawn: Vec<Box<dyn Bot>> = (0..4)
            .map(|s| Box::new(NetBot::new(Arc::clone(&m), key(32_004, d, s))) as Box<dyn Bot>)
            .collect();
        let a = play(&mut from_maker, d);
        assert_eq!(a, play(&mut direct, d), "deal {d}");
        assert_ne!(
            a,
            play(&mut drawn, d),
            "deal {d}: the rule makes a difference"
        );
    }
}

/// Spec 032, criterion 18: `--b-model` gives B its own weight file; it is
/// refused when B is not a net.
#[test]
fn the_arena_takes_a_second_model_for_b() {
    let dir = std::env::temp_dir().join(format!("b-model-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temp folder");
    let model =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c1/model.safetensors");
    let other = dir.join("other.safetensors");
    std::fs::copy(&model, &other).expect("a copy of the weights");
    let run = |b: &str, out: &str| {
        std::process::Command::new(env!("CARGO_BIN_EXE_arena"))
            .args(["--a", "net", "--b", b, "--deals", "2", "--seed", "32006"])
            .args(["--threads", "2", "--a-choice", "likely-before-play"])
            .arg("--model")
            .arg(&model)
            .arg("--b-model")
            .arg(&other)
            .arg("--out")
            .arg(dir.join(out))
            .arg("--overwrite")
            .status()
            .expect("the arena runs")
    };
    assert!(run("net", "m").success());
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
    assert!(name("a").contains("tarok-c1"), "{}", name("a"));
    assert!(name("a").ends_with(":likely-before-play"), "{}", name("a"));
    assert!(name("b").contains("other.safetensors"), "{}", name("b"));
    assert_eq!(run("rule-v0", "n").code(), Some(2));
    let _ = std::fs::remove_dir_all(&dir);
}
