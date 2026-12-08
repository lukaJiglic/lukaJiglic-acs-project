//! Spec 022, criteria 10 to 14 (native half): the level "net" in the
//! session, its snapshot and its restore. The model is the release
//! `models/tarok-c1`. The Node test (`src/app/tests/unit/net-level.test.ts`)
//! plays the sessions of `golden/net-parity.json` in the WASM build.
//!
//! Write the file again after a deliberate change (cmd):
//!     set TAROK_WRITE_GOLDEN=1
//!     cargo test --release --test net_level

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use tarok_bots::Model;
use tarok_wasm::parity::{Digest, Picker};
use tarok_wasm::{Level, LoadedModel, ModelRef, Session, SessionError, Snapshot, USER};

/// The SHA-256 of `models/tarok-c1/model.safetensors` (its MODEL.md). The
/// Node test checks it against the file's bytes.
const SHA: &str = "bbeabe40945001e0593516659c923ad98a950592a7dbc5044d92d74d1e8bebd6";

/// Sessions of the parity file.
const NET_SESSIONS: u64 = 200;

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c1/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).unwrap())
    }))
}

fn loaded() -> LoadedModel {
    LoadedModel {
        model: model(),
        name: "tarok-c1".into(),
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
        Session::new_with(1, Level::Net, None),
        Err(SessionError::NoModel)
    ));
    let s = Session::new_with(1, Level::Net, Some(loaded())).unwrap();
    assert_eq!(s.model().unwrap().sha256, SHA);
    for level in [Level::Random, Level::Rules] {
        let s = Session::new_with(1, level, Some(loaded())).unwrap();
        assert!(s.model().is_none(), "{level:?} keeps no model");
    }
}

/// Criterion 11: version 2 with the model for "net"; version 1, with no
/// model field, for the other levels; both restore.
#[test]
fn c11_snapshot_versions() {
    let mut pick = Picker::new(11);
    let mut net = Session::new_with(11, Level::Net, Some(loaded())).unwrap();
    play_some(&mut net, &mut pick, 20);
    let snap = net.snapshot();
    assert_eq!(snap.snapshot_version, 2);
    assert_eq!(
        snap.model,
        Some(ModelRef {
            name: "tarok-c1".into(),
            sha256: SHA.into()
        })
    );
    let back = Session::restore_with(
        &Snapshot::from_json(&snap.to_json()).unwrap(),
        Some(&loaded()),
    )
    .unwrap();
    assert_eq!(back.table().actions(), net.table().actions());

    let mut rules = Session::new(12, Level::Rules);
    play_some(&mut rules, &mut Picker::new(12), 20);
    let json = rules.snapshot().to_json();
    assert!(json.contains("\"snapshot_version\":1"), "{json}");
    assert!(!json.contains("model"), "{json}");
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
}

/// Criteria 12 and 13: another model is refused as such; no model makes
/// the session wait, it is not refused as unreadable.
#[test]
fn c12_c13_restore_needs_the_same_model() {
    let mut s = Session::new_with(13, Level::Net, Some(loaded())).unwrap();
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
        name: "tarok-c1-copy".into(),
        ..loaded()
    };
    let back = Session::restore_with(&snap, Some(&renamed)).unwrap();
    assert_eq!(back.table().actions(), s.table().actions());
}

/// Criteria 5 and 12: a restored session goes on as the session that was
/// not restored: the replay rebuilds the net bots' caches and streams.
#[test]
fn c12_a_restored_session_goes_on_as_without_the_reload() {
    for seed in 0..4u64 {
        let mut whole = Session::new_with(100 + seed, Level::Net, Some(loaded())).unwrap();
        let mut pick = Picker::new(seed);
        play_out(&mut whole, &mut pick);

        let mut part = Session::new_with(100 + seed, Level::Net, Some(loaded())).unwrap();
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

fn net_deal(i: u64) -> NetDeal {
    let seed = 22_014_000 + i;
    let mut s = Session::new_with(seed, Level::Net, Some(loaded())).unwrap();
    play_out(&mut s, &mut Picker::new(seed));
    let actions = s.table().actions();
    let mut d = Digest::default();
    d.extend(&actions);
    NetDeal {
        seed,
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
        deals: (0..NET_SESSIONS).map(net_deal).collect(),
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

/// Spec 032, criterion 4: the level "net" takes the most likely action
/// before the first card and draws in card play (D204).
#[test]
fn s032_c04_the_level_net_uses_likely_before_play() {
    assert_eq!(
        tarok_wasm::table::NET_RULE,
        tarok_bots::net::ChoiceRule::LikelyBeforePlay
    );
}
