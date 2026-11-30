//! Spec 011, criteria 6, 9 and 15 to 21: the arena.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use tarok_bots::arena::{
    self, ArenaError, Maker, SEATINGS, Statistics, deal_of, letters, play_seating, statistics,
};
use tarok_bots::{Bot, BotKind, BotView, Choice, Key, Letter};
use tarok_engine::record::Record;
use tarok_engine::vecenv::VecEnv;
use tarok_engine::{Action, Seat};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tarok-bots-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A bot that plays one illegal action: the "done" of the round outside the
/// round, or a pass when it is not legal.
struct Illegal;

impl Bot for Illegal {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let action = [Action::Done, Action::Pass, Action::BarvniValat]
            .into_iter()
            .find(|&a| !view.legal().contains(a))
            .unwrap();
        Choice { action, line: None }
    }
}

struct MakeIllegal;

impl Maker for MakeIllegal {
    fn name(&self) -> String {
        "illegal".into()
    }
    fn make(&self, _: Key) -> Box<dyn Bot> {
        Box::new(Illegal)
    }
}

/// Criterion 6: an illegal action stops the arena with an error that names
/// the deal, the seating, the seat, the bot and the slot.
#[test]
fn c06_an_illegal_action_stops_the_arena_and_is_named() {
    let err: ArenaError = play_seating(77, 5, 6, [&BotKind::Random, &MakeIllegal]).unwrap_err();
    // Seating 6: B ("illegal") alone in seat 2, A in the other three.
    assert_eq!(err.deal, 5);
    assert_eq!(err.seating, 6);
    assert_eq!(err.bot, "illegal");
    assert_eq!(err.seat, Seat::ALL[2]);
    let text = err.to_string();
    for part in [
        "deal 5",
        "seating 6",
        "seat 2",
        "illegal",
        &format!("slot {}", err.slot),
    ] {
        assert!(text.contains(part), "{text}");
    }
    assert!(arena::run(&BotKind::Random, &MakeIllegal, 77, 20, 2).is_err());
}

/// The seatings of D25: A alone in seat k (0 to 3), B alone in seat k - 4.
#[test]
fn c16_the_eight_seatings() {
    use Letter::{A, B};
    assert_eq!(letters(0), [A, B, B, B]);
    assert_eq!(letters(3), [B, B, B, A]);
    assert_eq!(letters(4), [B, A, A, A]);
    assert_eq!(letters(6), [A, A, B, A]);
    assert_eq!(SEATINGS, 8);
}

/// Records the keys the arena makes bots with.
struct Recorder {
    keys: Mutex<Vec<(u64, usize, Key)>>,
    current: Mutex<(u64, usize)>,
}

impl Maker for Recorder {
    fn name(&self) -> String {
        "random".into()
    }
    fn make(&self, key: Key) -> Box<dyn Bot> {
        let (d, seating) = *self.current.lock().unwrap();
        self.keys.lock().unwrap().push((d, seating, key));
        BotKind::Random.make(key)
    }
}

/// Criterion 9: in the arena, a random bot in seat k gets the same key, so
/// the same numbers, in every seating where it sits in seat k.
#[test]
fn c09_a_random_seat_draws_the_same_numbers_in_every_seating() {
    let rec = Recorder {
        keys: Mutex::new(Vec::new()),
        current: Mutex::new((0, 0)),
    };
    for d in 0..5u64 {
        for seating in 0..SEATINGS {
            *rec.current.lock().unwrap() = (d, seating);
            play_seating(31, d, seating, [&rec, &rec]).unwrap();
        }
    }
    let keys = rec.keys.lock().unwrap();
    assert_eq!(keys.len(), 5 * 8 * 4);
    for &(d, seating, key) in keys.iter() {
        let seat = key.seat as usize;
        assert_eq!(key.seed, 31);
        assert_eq!(key.deal, d);
        assert_eq!(key.letter, letters(seating)[seat], "seating {seating}");
    }
    // The same (deal, seat, letter) has one key in every seating.
    for &(_, _, k1) in keys.iter() {
        for &(_, _, k2) in keys.iter() {
            if (k1.deal, k1.seat, k1.letter) == (k2.deal, k2.seat, k2.letter) {
                assert_eq!(k1, k2);
            }
        }
    }
}

/// Criterion 15: deal d has the cards and the dealer of the first deal at
/// table d of a `VecEnv` with base seed S, and zero radelci.
#[test]
fn c15_the_deals_are_those_of_the_vecenv() {
    let env = VecEnv::new(100, 1501, 1).unwrap();
    for d in 0..100u64 {
        let (_, deal, dealer) = deal_of(1501, d);
        let game = env.game(d as usize).unwrap();
        assert_eq!(game.full().hands(), deal.hands(), "deal {d}");
        assert_eq!(game.full().talon(), deal.talon(), "deal {d}");
        assert_eq!(game.public().dealer(), dealer, "deal {d}");
        let played = play_seating(1501, d, 0, [&BotKind::RuleV0, &BotKind::Random]).unwrap();
        assert_eq!(played.game.public().radelci(), [0; 4]);
        assert_eq!(played.game.public().dealer(), dealer);
    }
}

/// Criterion 16: each deal is played in the eight seatings, from the same
/// four hands.
#[test]
fn c16_each_deal_in_eight_seatings_from_the_same_hands() {
    let t = arena::run(&BotKind::RuleV0, &BotKind::Random, 1601, 30, 2).unwrap();
    for deal in &t.deals {
        assert_eq!(deal.seatings.len(), 8);
        let (_, cards, _) = deal_of(1601, deal.deal);
        for (seating, s) in deal.seatings.iter().enumerate() {
            assert_eq!(s.letters, letters(seating));
            assert_eq!(s.hands, cards.hands());
        }
    }
}

/// Criterion 17: the statistics on three deals worked out by hand.
#[test]
fn c17_the_statistics_of_three_deals() {
    // a = (1, 2, 3), b = (0, 2, 1): h = (0.5, 0, 1), s = (0.5, 2, 2).
    let st: Statistics = statistics(&[1.0, 2.0, 3.0], &[0.0, 2.0, 1.0]);
    let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-12, "{x} against {y}");
    close(st.h.mean, 0.5);
    // sd of h: deviations -0, -0.5, 0.5 -> var 0.25, sd 0.5; se 0.5/sqrt 3.
    close(st.h.sd, 0.5);
    let se = 0.5 / 3f64.sqrt();
    close(st.h.low, 0.5 - 1.96 * se);
    close(st.h.high, 0.5 + 1.96 * se);
    close(st.t, 0.5 / se);
    close(st.s.mean, 1.5);
    close(st.a.mean, 2.0);
    close(st.b.mean, 1.0);
    // a sd 1, b sd 1; cov = ((-1)(-1) + 0 + (1)(0)) / 2 = 0.5: corr 0.5.
    close(st.correlation, 0.5);
    assert_eq!(st.words, "no difference shown");
    let ahead = statistics(&[1.0, 1.1, 0.9, 1.0], &[0.0, 0.1, -0.1, 0.0]);
    assert_eq!(ahead.words, "A is ahead of B");
    let behind = statistics(&[0.0, 0.1, -0.1, 0.0], &[1.0, 1.1, 0.9, 1.0]);
    assert_eq!(behind.words, "A is behind B");
}

/// Criterion 18: the rule bot against itself gives h = 0 in every deal.
#[test]
fn c18_rule_bot_against_itself_gives_zero() {
    let t = arena::run(&BotKind::RuleV0, &BotKind::RuleV0, 1801, 1000, 4).unwrap();
    let (a, b) = t.per_deal();
    for d in 0..1000 {
        assert_eq!((a[d] - b[d]) / 2.0, 0.0, "deal {d}");
    }
}

fn without_time(text: &str) -> String {
    let mut value: serde_json::Value = serde_json::from_str(text).unwrap();
    if let Some(map) = value.as_object_mut() {
        for key in ["threads", "seconds", "games_per_second"] {
            map.remove(key);
        }
    }
    serde_json::to_string_pretty(&value).unwrap()
}

/// Criterion 19: 1 and 6 threads give the same files, apart from the time
/// tags and the number of threads.
#[test]
fn c19_the_files_do_not_depend_on_the_threads() {
    let dir = temp("c19");
    let mut texts = Vec::new();
    for threads in [1, 6] {
        let t = arena::run(&BotKind::RuleV0, &BotKind::SilentRandom, 1901, 300, threads).unwrap();
        let out = dir.join(format!("run-{threads}"));
        t.write(&out, false).unwrap();
        let summary = fs::read_to_string(out.with_extension("json")).unwrap();
        let deals = fs::read_to_string(dir.join(format!("run-{threads}-deals.json"))).unwrap();
        texts.push((without_time(&summary), deals));
    }
    assert_eq!(texts[0].0, texts[1].0);
    assert_eq!(texts[0].1, texts[1].1);
}

/// Criterion 20: what the two files hold; an existing file is refused
/// unless overwrite is asked.
#[test]
fn c20_the_summary_and_the_deals_file() {
    let dir = temp("c20");
    let t = arena::run(&BotKind::RuleV0, &BotKind::Random, 2001, 40, 2).unwrap();
    let out = dir.join("x");
    t.write(&out, false).unwrap();
    let summary: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("x.json")).unwrap()).unwrap();
    for key in [
        "seed",
        "deals",
        "a",
        "b",
        "bots_version",
        "engine_version",
        "threads",
        "seconds",
        "statistics",
        "words",
        "behaviour",
        "spread",
        "records_exported",
        "records_replayed_equal",
    ] {
        assert!(summary.get(key).is_some(), "{key} missing: {summary}");
    }
    assert_eq!(summary["seed"], 2001);
    assert_eq!(summary["deals"], 40);
    assert_eq!(summary["a"], "rule-v0");
    assert_eq!(summary["b"], "random");
    for part in ["a", "b", "h", "s"] {
        for field in ["mean", "low", "high"] {
            assert!(
                summary["statistics"][part][field].is_number(),
                "{part}.{field}"
            );
        }
    }
    assert!(summary["statistics"]["correlation"].is_number());
    assert!(summary["statistics"]["t"].is_number());
    let deals: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("x-deals.json")).unwrap()).unwrap();
    let rows = deals["deals"].as_array().unwrap();
    assert_eq!(rows.len(), 40);
    let (seed0, _, dealer0) = deal_of(2001, 0);
    assert_eq!(rows[0]["d"], 0);
    assert_eq!(rows[0]["deal_seed"], seed0.to_string());
    assert_eq!(rows[0]["dealer"], dealer0.index());
    let seatings = rows[0]["seatings"].as_array().unwrap();
    assert_eq!(seatings.len(), 8);
    for s in seatings {
        assert!(s["contract"].is_string());
        assert_eq!(s["rewards"].as_array().unwrap().len(), 4);
        assert_eq!(s["entries"].as_array().unwrap().len(), 4);
        assert!(s.get("declarer").is_some());
    }
    // Refused, then allowed with overwrite.
    assert!(t.write(&out, false).is_err());
    t.write(&out, true).unwrap();
}

/// Criterion 21: the first 10 deals of each seating as game records; each
/// replays to the same entries.
#[test]
fn c21_the_records_replay() {
    let dir = temp("c21");
    let t = arena::run(&BotKind::RuleV0, &BotKind::Random, 2101, 25, 2).unwrap();
    let out = dir.join("r");
    let written = t.write(&out, false).unwrap();
    assert_eq!(written.records_exported, 80);
    assert_eq!(written.records_replayed_equal, 80);
    let folder = dir.join("r-records");
    let files: Vec<_> = fs::read_dir(&folder).unwrap().collect();
    assert_eq!(files.len(), 80);
    for d in 0..10u64 {
        for seating in 0..SEATINGS {
            let path = folder.join(format!("deal-{d:04}-seating-{seating}.json"));
            let record = Record::from_json(&fs::read_to_string(&path).unwrap()).unwrap();
            let game = record.replay().unwrap();
            assert_eq!(game.score().unwrap().entries(), record.entries);
            // The record is of that seating's game.
            let played =
                play_seating(2101, d, seating, [&BotKind::RuleV0, &BotKind::Random]).unwrap();
            let chosen: Vec<u8> = record.decisions.iter().map(|x| x.chosen as u8).collect();
            assert_eq!(played.game.full().action_slots(), &chosen[..], "{path:?}");
        }
    }
}
