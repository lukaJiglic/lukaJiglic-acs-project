//! Spec 022, criteria 10 to 14 (native half): the level "net" in the
//! session, its snapshot and its restore. Spec 032 part 1b, criteria 29 to
//! 31: the temperature of the level "net" in card play (D218). The model is the release
//! `models/tarok-c6`. The Node test (`src/app/tests/unit/net-level.test.ts`)
//! plays the sessions of `golden/net-parity.json` in the WASM build.
//!
//! Write the file again after a deliberate change (cmd):
//!     set TAROK_WRITE_GOLDEN=1
//!     cargo test --release --test net_level

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use tarok_engine::{Phase, Rules};

use serde::{Deserialize, Serialize};
use tarok_bots::net::{ChoiceRule, MAX_TEMPERATURE_HUNDREDTHS};
use tarok_bots::{Bot, BotView, Key, Letter, Model, NetBot};
use tarok_wasm::parity::{Digest, Picker};
use tarok_wasm::table::DEFAULT_TEMPERATURE;
use tarok_wasm::{Level, LoadedModel, ModelRef, Session, SessionError, Snapshot, USER};

/// The SHA-256 of `models/tarok-c6/model.safetensors` (its MODEL.md). The
/// Node test checks it against the file's bytes.
const SHA: &str = "983dde41d28d2a8b6bff7f666c93d0dd0332d33a93f5a4a4f379cc26dfd31428";

/// Sessions of the parity file at the default step, T = 0 (D219).
const NET_SESSIONS: u64 = 200;
/// Sessions of the parity file at T = 1.5, so the draw of card play keeps
/// its native-to-WASM check (spec 032, criterion 31). 1.5 is a coverage
/// value, not a step.
const NET_SESSIONS_DRAWN: u64 = 50;
const T_DRAWN: u16 = 150;

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        // As `NetModel` loads it in the module.
        Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
    }))
}

fn loaded() -> LoadedModel {
    LoadedModel {
        model: model(),
        name: "tarok-c6".into(),
        sha256: SHA.into(),
    }
}

/// Plays the current deal to its end; the user takes the picker's slot.
fn play_out(s: &mut Session, pick: &mut Picker) {
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
}

/// Plays until `n` actions are taken or the deal ends.
fn play_some(s: &mut Session, pick: &mut Picker, n: usize) {
    while !s.table().is_over() && s.table().actions().len() < n {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
}

/// Criterion 10: the level "net" needs a model; the other levels keep none.
#[test]
fn c10_the_level_net_needs_a_model() {
    assert_eq!(Level::from_name("net"), Some(Level::Net));
    assert_eq!(Level::Net.name(), "net");
    assert!(matches!(
        Session::new_with(1, Level::Net, None, DEFAULT_TEMPERATURE),
        Err(SessionError::NoModel)
    ));
    let s = Session::new_with(1, Level::Net, Some(loaded()), DEFAULT_TEMPERATURE).unwrap();
    assert_eq!(s.model().unwrap().sha256, SHA);
    for level in [Level::Random, Level::Rules] {
        let s = Session::new_with(1, level, Some(loaded()), DEFAULT_TEMPERATURE).unwrap();
        assert!(s.model().is_none(), "{level:?} keeps no model");
    }
}

/// Criterion 11: version 3 (spec 032, criterion 30) with the model and the
/// temperature for "net"; version 1, with neither field, for the other
/// levels; both restore. These formats hold the Default of before S41
/// (spec 041); other rules are in versions 4 and 5 (tests/rules.rs).
#[test]
fn c11_snapshot_versions() {
    let mut pick = Picker::new(11);
    let old = Rules::DEFAULT.before_s41();
    let mut net = Session::new_under(11, Level::Net, Some(loaded()), T_DRAWN, old).unwrap();
    play_some(&mut net, &mut pick, 20);
    let snap = net.snapshot();
    assert_eq!(snap.snapshot_version, 3);
    assert_eq!(snap.temperature, Some(T_DRAWN));
    assert_eq!(
        snap.model,
        Some(ModelRef {
            name: "tarok-c6".into(),
            sha256: SHA.into()
        })
    );
    let back = Session::restore_with(
        &Snapshot::from_json(&snap.to_json()).unwrap(),
        Some(&loaded()),
    )
    .unwrap();
    assert_eq!(back.table().actions(), net.table().actions());

    let mut rules = Session::new_under(12, Level::Rules, None, 0, old).unwrap();
    play_some(&mut rules, &mut Picker::new(12), 20);
    let json = rules.snapshot().to_json();
    assert!(json.contains("\"snapshot_version\":1"), "{json}");
    assert!(!json.contains("model"), "{json}");
    assert!(!json.contains("temperature"), "{json}");
    let back = Session::restore(&Snapshot::from_json(&json).unwrap()).unwrap();
    assert_eq!(back.table().actions(), rules.table().actions());
    // A version-1 snapshot also restores when a model is loaded.
    let back =
        Session::restore_with(&Snapshot::from_json(&json).unwrap(), Some(&loaded())).unwrap();
    assert_eq!(back.table().actions(), rules.table().actions());

    // Mixed versions are refused.
    let mut wrong = rules.snapshot();
    wrong.snapshot_version = 2;
    assert!(matches!(
        Session::restore(&wrong),
        Err(SessionError::Snapshot(_))
    ));
    let mut wrong = snap.clone();
    wrong.snapshot_version = 1;
    assert!(matches!(
        Session::restore_with(&wrong, Some(&loaded())),
        Err(SessionError::Snapshot(_))
    ));
    let mut wrong = snap.clone();
    wrong.model = None;
    assert!(matches!(
        Session::restore_with(&wrong, Some(&loaded())),
        Err(SessionError::Snapshot(_))
    ));
    // Spec 032, criterion 30: version 3 needs its temperature, version 2
    // has none, version 1 has none, and T is at most 10.
    let mut wrong = snap.clone();
    wrong.temperature = None;
    assert!(matches!(
        Session::restore_with(&wrong, Some(&loaded())),
        Err(SessionError::Snapshot(_))
    ));
    let mut wrong = snap.clone();
    wrong.snapshot_version = 2;
    assert!(matches!(
        Session::restore_with(&wrong, Some(&loaded())),
        Err(SessionError::Snapshot(_))
    ));
    let mut wrong = snap.clone();
    wrong.temperature = Some(MAX_TEMPERATURE_HUNDREDTHS + 1);
    assert!(matches!(
        Session::restore_with(&wrong, Some(&loaded())),
        Err(SessionError::Snapshot(_))
    ));
    let mut wrong = rules.snapshot();
    wrong.temperature = Some(0);
    assert!(matches!(
        Session::restore(&wrong),
        Err(SessionError::Snapshot(_))
    ));
}

/// Criteria 12 and 13: another model is refused as such; no model makes
/// the session wait, it is not refused as unreadable.
#[test]
fn c12_c13_restore_needs_the_same_model() {
    let mut s = Session::new_with(13, Level::Net, Some(loaded()), DEFAULT_TEMPERATURE).unwrap();
    play_some(&mut s, &mut Picker::new(13), 30);
    let snap = s.snapshot();
    assert!(matches!(
        Session::restore(&snap),
        Err(SessionError::NoModel)
    ));
    assert!(matches!(
        Session::restore_with(&snap, None),
        Err(SessionError::NoModel)
    ));
    let other = LoadedModel {
        sha256: "0".repeat(64),
        ..loaded()
    };
    match Session::restore_with(&snap, Some(&other)) {
        Err(SessionError::OtherModel { found, loaded }) => {
            assert_eq!(found.sha256, SHA);
            assert_eq!(loaded.sha256, "0".repeat(64));
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
    // The same file under another name resumes: the hash decides.
    let renamed = LoadedModel {
        name: "tarok-c6-copy".into(),
        ..loaded()
    };
    let back = Session::restore_with(&snap, Some(&renamed)).unwrap();
    assert_eq!(back.table().actions(), s.table().actions());
}

/// Criteria 5 and 12: a restored session goes on as the session that was
/// not restored: the replay rebuilds the net bots' caches and streams. At
/// T = 1.5, so card play draws (spec 032, reading 6: T comes from the
/// snapshot).
#[test]
fn c12_a_restored_session_goes_on_as_without_the_reload() {
    for seed in 0..4u64 {
        let mut whole = Session::new_with(100 + seed, Level::Net, Some(loaded()), T_DRAWN).unwrap();
        let mut pick = Picker::new(seed);
        play_out(&mut whole, &mut pick);

        let mut part = Session::new_with(100 + seed, Level::Net, Some(loaded()), T_DRAWN).unwrap();
        let mut pick2 = Picker::new(seed);
        play_some(&mut part, &mut pick2, 25);
        let snap = part.snapshot().to_json();
        let mut back =
            Session::restore_with(&Snapshot::from_json(&snap).unwrap(), Some(&loaded())).unwrap();
        play_out(&mut back, &mut pick2);
        assert_eq!(
            back.table().actions(),
            whole.table().actions(),
            "seed {seed}"
        );
    }
}

/// Criterion 14, native half.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct NetDeal {
    seed: u64,
    /// The temperature of the session, in hundredths (spec 032).
    temperature: u16,
    /// Digest of every action of deal 1, bots and user.
    actions: String,
    n_actions: u32,
    entries: [i32; 4],
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct NetGolden {
    engine_version: String,
    model_sha256: String,
    deals: Vec<NetDeal>,
}

fn net_deal(i: u64, temperature: u16) -> NetDeal {
    net_deal_of(loaded(), 22_014_000 + i, temperature)
}

fn net_deal_of(agent: LoadedModel, seed: u64, temperature: u16) -> NetDeal {
    let mut s = Session::new_with(seed, Level::Net, Some(agent), temperature).unwrap();
    play_out(&mut s, &mut Picker::new(seed));
    deal_of(&s, seed, temperature)
}

fn deal_of(s: &Session, seed: u64, temperature: u16) -> NetDeal {
    let actions = s.table().actions();
    let mut d = Digest::default();
    d.extend(&actions);
    NetDeal {
        seed,
        temperature,
        actions: d.hex(),
        n_actions: actions.len() as u32,
        entries: s.table().result().unwrap().entries,
    }
}

fn path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join("net-parity.json")
}

#[test]
fn c14_native_net_sessions_match_the_parity_file() {
    let now = NetGolden {
        engine_version: tarok_engine::VERSION.to_string(),
        model_sha256: SHA.to_string(),
        deals: (0..NET_SESSIONS)
            .map(|i| net_deal(i, DEFAULT_TEMPERATURE))
            .chain((0..NET_SESSIONS_DRAWN).map(|i| net_deal(NET_SESSIONS + i, T_DRAWN)))
            .collect(),
    };
    if std::env::var_os("TAROK_WRITE_GOLDEN").is_some() {
        let mut text = serde_json::to_string(&now).unwrap();
        text.push('\n');
        std::fs::write(path(), text).unwrap();
        eprintln!("wrote {}", path().display());
        return;
    }
    let text = std::fs::read_to_string(path())
        .expect("golden/net-parity.json is missing: write it with TAROK_WRITE_GOLDEN=1");
    let stored: NetGolden = serde_json::from_str(&text).unwrap();
    for (a, b) in stored.deals.iter().zip(&now.deals) {
        assert_eq!(a, b);
    }
    assert_eq!(stored, now);
}

/// Spec 054, criterion 2: the agent with a belief network, the small
/// untrained one of the bots' tests, as `file` holds it.
fn loaded_with_belief(file: &str) -> LoadedModel {
    let at =
        |path: &str| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
    let with = Model::from_bytes(&at("../../../models/tarok-c6/model.safetensors"))
        .unwrap()
        .with_home_suits()
        .with_belief(&at(&format!("../../bots/tests/data/belief/{file}")))
        .unwrap();
    LoadedModel {
        model: Arc::new(with),
        name: "tarok-c6".into(),
        sha256: format!("{SHA}+belief"),
    }
}

/// The deals of the two golden files below, played at T = 0 with it. The user
/// passes where that is legal, so that a bot declares and searches at the
/// talon and the discards (spec 047); else it takes the picker's slot. Only
/// deals played to the last trick count.
const BELIEF_SESSIONS: usize = 16;

/// A deal of the golden files, and how often a bot chose at the talon or the
/// discards.
fn belief_deal(agent: LoadedModel, seed: u64) -> (NetDeal, usize) {
    let mut s = Session::new_with(seed, Level::Net, Some(agent), DEFAULT_TEMPERATURE).unwrap();
    let (mut pick, mut ahead) = (Picker::new(seed), 0);
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            let pass = legal.contains(&0);
            let slot = if pass {
                0
            } else {
                legal[pick.index(legal.len())]
            };
            s.apply_user(slot).unwrap();
        } else {
            let phase = s.table().game().phase();
            ahead += usize::from(matches!(phase, Phase::TalonPick | Phase::Discard));
            s.bot_step().unwrap();
        }
    }
    (deal_of(&s, seed, DEFAULT_TEMPERATURE), ahead)
}

#[test]
fn s054_c2_the_belief_network_plays_as_in_the_parity_file() {
    belief_parity("net.safetensors", "belief-parity.json");
}

/// The same network with 8 bits a weight (spec 044): the file a release has.
#[test]
fn s054_c2_the_packed_belief_network_plays_as_in_its_parity_file() {
    belief_parity("packed.safetensors", "belief-packed-parity.json");
}

fn belief_parity(file: &str, golden: &str) {
    let with = loaded_with_belief(file);
    let without: Vec<NetDeal> = (22_054_000..)
        .map(|seed| belief_deal(loaded(), seed))
        .filter(|(deal, ahead)| deal.n_actions > 48 && *ahead > 0)
        .map(|(deal, _)| deal)
        .take(BELIEF_SESSIONS)
        .collect();
    let now: Vec<NetDeal> = without
        .iter()
        .map(|deal| belief_deal(with.clone(), deal.seed).0)
        .collect();
    let other = now.iter().zip(&without).filter(|(a, b)| a != b).count();
    assert!(
        other >= 4,
        "only {other} deals are played otherwise: is it used?"
    );
    let path = path().with_file_name(golden);
    if std::env::var_os("TAROK_WRITE_GOLDEN").is_some() {
        std::fs::write(&path, serde_json::to_string(&now).unwrap() + "\n").unwrap();
        return;
    }
    let text = std::fs::read_to_string(&path)
        .expect("a golden file is missing: write it with TAROK_WRITE_GOLDEN=1");
    assert_eq!(serde_json::from_str::<Vec<NetDeal>>(&text).unwrap(), now);
}

/// Spec 032, criterion 29 (D219): the default step is the strongest,
/// T = 0.
#[test]
fn s032_c29_the_default_temperature_is_zero() {
    assert_eq!(DEFAULT_TEMPERATURE, 0);
}

/// The net bots of a table, built as the bots crate builds them: key
/// (session seed, deal, seat, letter A), rule `Tempered(T)`.
fn shadows(seed: u64, deal: u64, t: u16) -> Vec<NetBot> {
    (0..4u8)
        .map(|seat| {
            NetBot::with_rule(
                model(),
                Key {
                    seed,
                    deal,
                    seat,
                    letter: Letter::A,
                },
                // Spec 040: the strongest step searches in card play.
                if t == 0 {
                    ChoiceRule::AGENT
                } else {
                    ChoiceRule::Tempered(t)
                },
            )
        })
        .collect()
}

/// Spec 032, criterion 31, first item: a session at T plays the moves of
/// the bots crate's `Tempered(T)`, at T = 0 of `AGENT`, in deal 1 and, after "next deal", in
/// deal 2 with the same T. T = 0 and T = 1.5 play differently. A planted
/// fault where the table ignores the session's T fails here.
#[test]
fn s032_c31_a_session_at_t_plays_as_the_tempered_bots() {
    let mut differ = false;
    for seed in 0..3u64 {
        let seed = 32_310 + seed;
        let mut played = Vec::new();
        for t in [0u16, T_DRAWN] {
            let mut s = Session::new_with(seed, Level::Net, Some(loaded()), t).unwrap();
            assert_eq!(s.temperature(), Some(t));
            let mut pick = Picker::new(seed);
            for deal in 1..=2u64 {
                if deal == 2 {
                    s.next_deal().unwrap();
                }
                assert_eq!(s.table().temperature(), Some(t), "deal {deal}");
                let mut bots = shadows(seed, deal, t);
                while !s.table().is_over() {
                    let seat = s.table().to_act().unwrap();
                    let game = s.table().game();
                    let view =
                        BotView::new(game.public(), game.private(seat), game.legal_actions());
                    if seat == USER {
                        // The user's seat has no bot; the shadow is not asked.
                        let legal = s.table().legal();
                        s.apply_user(legal[pick.index(legal.len())]).unwrap();
                    } else {
                        let want = bots[seat.index()].act(&view).action.slot();
                        let got = usize::from(s.bot_step().unwrap().slot);
                        assert_eq!(got, want, "seed {seed}, T {t}, deal {deal}");
                    }
                }
            }
            played.push(s.table().actions());
        }
        differ |= played[0] != played[1];
    }
    assert!(differ, "T = 0 and T = 1.5 play differently in some deal");
}

/// Spec 032, criterion 30 and reading 6: the snapshot keeps the session's
/// T and the restore takes it from there.
#[test]
fn s032_c30_the_restore_takes_t_from_the_snapshot() {
    let mut s = Session::new_with(32_320, Level::Net, Some(loaded()), T_DRAWN).unwrap();
    play_some(&mut s, &mut Picker::new(32_320), 30);
    let snap = Snapshot::from_json(&s.snapshot().to_json()).unwrap();
    let back = Session::restore_with(&snap, Some(&loaded())).unwrap();
    assert_eq!(back.temperature(), Some(T_DRAWN));
    assert_eq!(back.table().temperature(), Some(T_DRAWN));
    assert_eq!(back.snapshot(), s.snapshot());
}

/// Spec 032, criterion 30 and reading 7: a version-2 snapshot of the level
/// "net" is read as T = 1, and is written again as version 3 with T = 1.
#[test]
fn s032_c30_a_version_2_snapshot_is_read_as_t1() {
    let rules = Rules::DEFAULT.before_s41();
    let mut s = Session::new_under(32_330, Level::Net, Some(loaded()), 100, rules).unwrap();
    play_some(&mut s, &mut Picker::new(32_330), 40);
    let mut old = s.snapshot();
    old.snapshot_version = 2;
    old.temperature = None;
    let json = old.to_json();
    assert!(!json.contains("temperature"), "{json}");
    let back =
        Session::restore_with(&Snapshot::from_json(&json).unwrap(), Some(&loaded())).unwrap();
    assert_eq!(back.temperature(), Some(100));
    assert_eq!(back.table().actions(), s.table().actions());
    let again = back.snapshot();
    assert_eq!(again.snapshot_version, 3);
    assert_eq!(again.temperature, Some(100));
}

/// Spec 032, criterion 23: a session refuses a T above 10; the other
/// levels keep no T.
#[test]
fn s032_c29_a_temperature_out_of_range_is_refused() {
    assert!(matches!(
        Session::new_with(
            1,
            Level::Net,
            Some(loaded()),
            MAX_TEMPERATURE_HUNDREDTHS + 1
        ),
        Err(SessionError::Temperature(_))
    ));
    assert!(Session::new_with(1, Level::Net, Some(loaded()), MAX_TEMPERATURE_HUNDREDTHS).is_ok());
    for level in [Level::Random, Level::Rules] {
        let s = Session::new_with(1, level, Some(loaded()), T_DRAWN).unwrap();
        assert_eq!(s.temperature(), None, "{level:?}");
        assert_eq!(s.snapshot().temperature, None);
    }
}
