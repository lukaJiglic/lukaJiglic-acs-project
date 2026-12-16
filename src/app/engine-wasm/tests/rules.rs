//! Spec 036 part 4, criteria 21 and 25 (native half): the session keeps
//! its rules, the snapshot holds them, the review and the records follow
//! them, and the WASM agent reads them as readings 14 to 16 say. Written
//! from the criteria before the code.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::model_rules::SWITCH_SLOTS;
use tarok_bots::{BotKind, Key, Letter, Model};
use tarok_engine::record::Record;
use tarok_engine::{Action, Card, Contract, Face, Phase, Rank, Rules, Seat, Target};
use tarok_wasm::parity::Picker;
use tarok_wasm::session::{SNAPSHOT_VERSION, SNAPSHOT_VERSION_NET_RULES, SNAPSHOT_VERSION_RULES};
use tarok_wasm::{Level, LoadedModel, Session, SessionError, Snapshot, USER, review};

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c4/model.safetensors");
        Arc::new(
            Model::from_bytes(&std::fs::read(path).unwrap())
                .unwrap()
                .with_home_suits(),
        )
    }))
}

fn loaded() -> LoadedModel {
    LoadedModel {
        model: model(),
        name: "tarok-c4".into(),
        sha256: "3d5ecee1b5ba9c0a2d08d8e1e003517de1072d02980a8b482af3457408d82f02".into(),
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

fn pagat() -> Rules {
    Rules::preset("pagat").unwrap()
}

// ---------------------------------------------------------- criterion 21

#[test]
fn c21_a_session_keeps_its_rules_for_every_deal() {
    let rules = Rules::preset("taroknet").unwrap();
    let mut s = Session::new_under(36_210, Level::Rules, None, 0, rules).unwrap();
    let mut pick = Picker::new(36_210);
    for _ in 0..6 {
        assert_eq!(s.table().game().public().rules(), rules);
        assert_eq!(s.rules(), rules);
        play_out(&mut s, &mut pick);
        s.next_deal().unwrap();
    }
    // Every booked deal's record holds the rules and replays under them.
    for row in s.rows() {
        let record = Record::from_json(&row.record).unwrap();
        assert_eq!(record.replay().unwrap().public().rules(), rules);
        assert_eq!(record.preset, "taroknet");
    }
}

#[test]
fn c21_the_snapshot_holds_the_rules_and_a_restore_plays_on_under_them() {
    let mut s = Session::new_under(36_211, Level::Random, None, 0, pagat()).unwrap();
    let mut pick = Picker::new(36_211);
    play_out(&mut s, &mut pick);
    s.next_deal().unwrap();
    for _ in 0..7 {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
    let snap = s.snapshot();
    assert_eq!(snap.snapshot_version, SNAPSHOT_VERSION_RULES);
    assert_eq!(snap.rules.as_deref(), Some(pagat().to_string().as_str()));
    let json = snap.to_json();
    let back = Session::restore(&Snapshot::from_json(&json).unwrap()).unwrap();
    assert_eq!(back.rules(), pagat());
    assert_eq!(back.table().game().public().rules(), pagat());
    assert_eq!(back.table().view(), s.table().view());
    assert_eq!(back.snapshot(), snap);
}

#[test]
fn c21_the_old_format_is_the_default_of_before_s41() {
    let old = Rules::DEFAULT.before_s41();
    let s = Session::new_under(36_212, Level::Rules, None, 0, old).unwrap();
    let snap = s.snapshot();
    assert_eq!(snap.snapshot_version, SNAPSHOT_VERSION);
    assert!(!snap.to_json().contains("\"rules\":"), "{}", snap.to_json());
    // The snapshot of before spec 036 is the same text: it reads as the
    // Default of that time.
    let back = Session::restore(&snap).unwrap();
    assert_eq!(back.rules(), old);
}

/// Spec 041, criterion 5: a stored session keeps the pagat ultimo it was
/// played with, also into its next deals; a new one writes its rules down.
#[test]
fn s041_c5_a_stored_session_keeps_its_pagat_ultimo() {
    let new = Session::new_under(41_005, Level::Rules, None, 0, Rules::DEFAULT).unwrap();
    let snap = new.snapshot();
    assert_eq!(snap.snapshot_version, SNAPSHOT_VERSION_RULES);
    assert!(snap.rules.as_deref().unwrap().ends_with("S41=b"));
    assert_eq!(Session::restore(&snap).unwrap().rules(), Rules::DEFAULT);

    // Sessions of engine 0.6.0: the Default without a rule text, pagat.com
    // with one of thirteen switches.
    for (rules, text) in [
        (Rules::DEFAULT.before_s41(), None),
        (pagat(), Some(pagat().to_string().replace(",S41=a", ""))),
    ] {
        let mut s = Session::new_under(41_006, Level::Random, None, 0, rules).unwrap();
        let mut snap = s.snapshot();
        snap.engine_version = "0.6.0".into();
        snap.rules = text.clone();
        let mut back = Session::restore(&snap).unwrap();
        assert_eq!(back.rules(), rules);
        let (mut a, mut b) = (Picker::new(41_006), Picker::new(41_006));
        for _ in 0..3 {
            play_out(&mut s, &mut a);
            play_out(&mut back, &mut b);
            assert_eq!(back.totals(), s.totals());
            s.next_deal().unwrap();
            back.next_deal().unwrap();
        }
        assert_eq!(back.table().game().public().rules(), rules);
    }
}

#[test]
fn c21_a_snapshot_with_rules_that_do_not_fit_is_refused() {
    let s = Session::new_under(36_213, Level::Rules, None, 0, pagat()).unwrap();
    let good = s.snapshot();
    // Version 4 without rules; version 1 with rules; rules that do not read.
    let mut a = good.clone();
    a.rules = None;
    let mut b = good.clone();
    b.snapshot_version = SNAPSHOT_VERSION;
    let mut c = good.clone();
    c.rules = Some("S99=a".into());
    for bad in [a, b, c] {
        assert!(matches!(
            Session::restore(&bad),
            Err(SessionError::Snapshot(_))
        ));
    }
}

#[test]
fn c21_the_level_net_keeps_rules_model_and_temperature() {
    let mut s = Session::new_under(36_214, Level::Net, Some(loaded()), 150, pagat()).unwrap();
    let mut pick = Picker::new(36_214);
    for _ in 0..5 {
        s.bot_step().ok();
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        }
    }
    let snap = s.snapshot();
    assert_eq!(snap.snapshot_version, SNAPSHOT_VERSION_NET_RULES);
    let back = Session::restore_with(&snap, Some(&loaded())).unwrap();
    assert_eq!((back.rules(), back.temperature()), (pagat(), Some(150)));
    assert_eq!(back.table().view(), s.table().view());
}

#[test]
fn c21_the_review_replays_a_deal_under_its_records_rules() {
    let rules = Rules::parse("S25=b,S28=a,S29=b").unwrap();
    let mut s = Session::new_under(36_215, Level::Rules, None, 0, rules).unwrap();
    let mut pick = Picker::new(36_215);
    for _ in 0..4 {
        play_out(&mut s, &mut pick);
        let result = s.table().result().unwrap();
        let r = review(&result.record).unwrap();
        assert_eq!(r.result.entries, result.entries);
        assert_eq!(r.result.parts, result.parts);
        s.next_deal().unwrap();
    }
}

/// The first deal of a session has no radelc, so no entry is doubled. A
/// "plain" score taken under the Default instead of the record's rules
/// would differ under S25 b (no rounding) and mark seats as doubled
/// (review of part 4).
#[test]
fn c21_the_doubled_mark_reads_the_deals_rules() {
    let rules = Rules::parse("S25=b,S28=a,S29=b").unwrap();
    let mut unrounded = 0;
    for seed in 36_230..36_242u64 {
        let mut s = Session::new_under(seed, Level::Rules, None, 0, rules).unwrap();
        let mut pick = Picker::new(seed);
        play_out(&mut s, &mut pick);
        let result = s.table().result().unwrap();
        assert_eq!(result.doubled, [false; 4], "seed {seed}");
        unrounded += usize::from(result.entries.iter().any(|e| e % 5 != 0));
    }
    assert!(unrounded >= 3, "S25 b left {unrounded} deals unrounded");
}

#[test]
fn c21_the_level_net_never_takes_slots_10_and_89_and_plays_legally() {
    // tarok-c4 was not trained with the switch (reading 16).
    let switch = Rules::DEFAULT.with("S6", 'a').unwrap();
    let mut s = Session::new_under(36_216, Level::Net, Some(loaded()), 0, switch).unwrap();
    let mut pick = Picker::new(36_216);
    let mut offered = 0;
    for _ in 0..30 {
        while !s.table().is_over() {
            let legal = s.table().game().legal_actions();
            offered += usize::from(legal.iter().any(|a| SWITCH_SLOTS.contains(&a.slot())));
            if s.table().to_act() == Some(USER) {
                let legal = s.table().legal();
                s.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                let mv = s.bot_step().unwrap();
                assert!(
                    !SWITCH_SLOTS.contains(&usize::from(mv.slot)),
                    "slot {}",
                    mv.slot
                );
            }
        }
        s.next_deal().unwrap();
    }
    assert!(offered > 10, "slots 10 and 89 legal at {offered} decisions");
}

// ---------------------------------------------------------- criterion 25

/// Deals of a session under `rules` whose three bots are random bots that
/// speak (not the silent ones of the level "random"), with the user
/// random too. `check` sees the game before every action.
fn random_deals(rules: Rules, seed: u64, deals: u64, mut check: impl FnMut(&tarok_engine::Game)) {
    let mut s = Session::new_under(seed, Level::Random, None, 0, rules).unwrap();
    let mut pick = Picker::new(seed);
    for d in 0..deals {
        for seat in &Seat::ALL[1..] {
            let key = Key {
                seed,
                deal: d,
                seat: seat.index() as u8,
                letter: Letter::B,
            };
            s.table_mut().replace_bot(*seat, BotKind::Random.make(key));
        }
        while !s.table().is_over() {
            check(s.table().game());
            if s.table().to_act() == Some(USER) {
                let legal = s.table().legal();
                s.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                s.bot_step().unwrap();
            }
        }
        s.next_deal().unwrap();
    }
}

#[test]
fn c25_under_s18_b_a_targets_kontra_is_never_offered_at_level_2() {
    let rules = Rules::DEFAULT.with("S18", 'b').unwrap();
    let mut at_two = 0;
    random_deals(rules, 36_250, 3_000, |g| {
        if g.phase() != Phase::Announcements {
            return;
        }
        for t in Target::ALL {
            if g.public().kontra_level(t) >= 2 {
                at_two += 1;
                assert!(!g.legal_actions().contains(Action::Kontra(t)), "{t:?}");
            }
        }
    });
    assert!(at_two > 50, "a target at level 2 at {at_two} decisions");
}

/// A card the S14 b discard may take freely: a suit card but a king.
fn free(c: Card) -> bool {
    !c.is_tarok() && !matches!(c.face(), Face::Court(_, Rank::Kralj))
}

#[test]
fn c25_under_s14_b_a_tarok_discard_is_offered_only_when_forced() {
    // Random deals give many discards with a free card and almost never a
    // forced one. So the user's hands are searched: one with at most two
    // free cards bids solo tri, takes a packet and discards three cards.
    let rules = Rules::DEFAULT.with("S14", 'b').unwrap();
    let (mut forced, mut free_steps) = (0, 0);
    let check = |g: &tarok_engine::Game, forced: &mut u32, free_steps: &mut u32| {
        if g.phase() != Phase::Discard {
            return;
        }
        let cards: Vec<Card> = g
            .legal_actions()
            .iter()
            .filter_map(|a| match a {
                Action::Discard(c) => Some(c),
                _ => None,
            })
            .collect();
        let tarok = cards.iter().any(|c| c.is_tarok());
        assert!(
            !(tarok && cards.iter().any(|&c| free(c))),
            "a tarok with a free card: {cards:?}"
        );
        let hand = g.private(g.to_act().unwrap()).hand();
        assert_eq!(tarok, !hand.iter().any(free), "{cards:?}");
        if tarok {
            *forced += 1;
        } else {
            *free_steps += 1;
        }
    };
    random_deals(rules, 36_251, 1_000, |g| {
        check(g, &mut forced, &mut free_steps)
    });
    for seed in 0..200_000u64 {
        let mut s = Session::new_under(seed, Level::Rules, None, 0, rules).unwrap();
        if s.table()
            .game()
            .private(USER)
            .hand()
            .iter()
            .filter(|&c| free(c))
            .count()
            > 2
        {
            continue;
        }
        while !s.table().is_over() {
            check(s.table().game(), &mut forced, &mut free_steps);
            if s.table().to_act() == Some(USER) {
                let legal = s.table().legal();
                let solo = Action::Bid(Contract::SoloTri).slot() as u16;
                let pass = Action::Pass.slot() as u16;
                let slot = if legal.contains(&solo) {
                    solo
                } else if legal.contains(&pass) {
                    pass
                } else {
                    legal[0]
                };
                s.apply_user(slot).unwrap();
            } else {
                s.bot_step().unwrap();
            }
        }
        if forced >= 3 {
            break;
        }
    }
    assert!(
        forced >= 3 && free_steps > 10,
        "{forced} forced, {free_steps} free"
    );
}
