//! Spec 036, criterion 1: `Rules` holds every T0 toggle as its own typed
//! field, plus the switch of spec 010. The Default is the user's table
//! (D44, D131, D197). The presets follow reading 19. A text form
//! `S14=b,S25=b,...` parses and prints; an unknown toggle or letter is an
//! error naming it.

use tarok_engine::Rules;
use tarok_engine::rules::{
    KlopFull, KontraLevels, KraljUltimo, MondInTrula, MondfangValue, PagatUltimoWriter,
    PartnerShare, RadelcCancel, RadelcTriggers, Rounding, RulesError, SoloBrez, TarokDiscard,
    TrulaTrick,
};

/// The toggles in their printed order: the switch, then by number.
const ORDER: [&str; 14] = [
    "S6", "S14", "S15", "S18", "S22", "S25", "S26", "S28", "S29", "S31", "S32", "S33", "S40", "S41",
];

/// Reading 19's table, one row per preset, in the order of `ORDER`. From
/// spec 037 (criterion 18) the switch is on in pagat.com and Majority. From
/// spec 041 (reading 9) S41 is b in the Default alone.
const PRESETS: [(&str, &str); 4] = [
    (
        "default",
        "S6=b,S14=a,S15=a,S18=a,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=a,S41=b",
    ),
    (
        "pagat",
        "S6=a,S14=a,S15=a,S18=a,S22=a,S25=a,S26=a,S28=a,S29=a,S31=a,S32=a,S33=a,S40=b,S41=a",
    ),
    (
        "majority",
        "S6=a,S14=b,S15=a,S18=a,S22=a,S25=b,S26=a,S28=b,S29=b,S31=a,S32=a,S33=a,S40=b,S41=a",
    ),
    (
        "taroknet",
        "S6=b,S14=b,S15=b,S18=b,S22=a,S25=b,S26=b,S28=b,S29=b,S31=b,S32=a,S33=a,S40=b,S41=a",
    ),
];

#[test]
fn the_default_is_the_users_table() {
    let d = Rules::DEFAULT;
    assert!(!d.extra_contracts);
    assert_eq!(d.discard_taroks, TarokDiscard::Allowed);
    assert_eq!(d.kralj_ultimo, KraljUltimo::Flat);
    assert_eq!(d.kontra_levels, KontraLevels::Four);
    assert_eq!(d.mond_in_trula, MondInTrula::Mondfang);
    assert_eq!(d.rounding, Rounding::Nearest5);
    assert_eq!(d.partner_share, PartnerShare::Same);
    assert_eq!(d.klop_full, KlopFull::AtLeast35);
    assert_eq!(d.mondfang, MondfangValue::Twenty);
    assert_eq!(d.solo_brez, SoloBrez::Flat);
    assert_eq!(d.radelc_triggers, RadelcTriggers::KlopHighValat);
    assert_eq!(d.radelc_cancel, RadelcCancel::OnWin);
    assert_eq!(d.trula_trick, TrulaTrick::PagatLast);
    // Spec 041 (D323): the player writes pagat ultimo.
    assert_eq!(d.pagat_writer, PagatUltimoWriter::Player);
    assert_eq!(Rules::default(), Rules::DEFAULT);
}

#[test]
fn each_toggle_has_its_letters() {
    assert_eq!(Rules::TOGGLES, ORDER);
    for id in ORDER {
        let letters = Rules::letters(id).unwrap();
        let expected = if id == "S32" { "abc" } else { "ab" };
        assert_eq!(letters, expected, "{id}");
    }
    assert_eq!(Rules::letters("S99"), None);
}

#[test]
fn the_text_form_prints_every_toggle_in_order() {
    assert_eq!(Rules::DEFAULT.to_string(), PRESETS[0].1);
}

#[test]
fn presets_follow_reading_19() {
    assert_eq!(Rules::PRESETS, ["default", "pagat", "majority", "taroknet"]);
    for (name, text) in PRESETS {
        let rules = Rules::preset(name).unwrap();
        assert_eq!(rules.to_string(), text, "{name}");
        assert_eq!(rules.preset_name(), name);
        let on = ["pagat", "majority"].contains(&name);
        assert_eq!(rules.extra_contracts, on, "{name}");
    }
    assert_eq!(Rules::preset("default"), Some(Rules::DEFAULT));
    assert_eq!(Rules::preset("tarok.net"), None);
}

#[test]
fn a_rule_set_off_every_preset_is_custom() {
    let rules = Rules::parse("S29=b").unwrap();
    assert_eq!(rules.preset_name(), "custom");
}

#[test]
fn the_text_form_parses_from_the_default() {
    assert_eq!(Rules::parse("").unwrap(), Rules::DEFAULT);
    let rules = Rules::parse("S14=b,S25=b").unwrap();
    assert_eq!(rules.discard_taroks, TarokDiscard::OnlyForced);
    assert_eq!(rules.rounding, Rounding::Exact);
    assert_eq!(
        Rules {
            discard_taroks: TarokDiscard::OnlyForced,
            rounding: Rounding::Exact,
            ..Rules::DEFAULT
        },
        rules
    );
    // Spaces around the items are allowed.
    assert_eq!(Rules::parse(" S14=b , S25=b ").unwrap(), rules);
    let off = Rules::parse("S32=c").unwrap();
    assert_eq!(off.radelc_triggers, RadelcTriggers::Off);
    assert!(Rules::parse("S6=a").unwrap().extra_contracts);
}

#[test]
fn every_value_round_trips() {
    for id in ORDER {
        for letter in Rules::letters(id).unwrap().chars() {
            let rules = Rules::DEFAULT.with(id, letter).unwrap();
            assert_eq!(rules.letter(id), Some(letter), "{id}={letter}");
            let text = rules.to_string();
            assert_eq!(Rules::parse(&text).unwrap(), rules, "{text}");
            // Only this toggle differs from the Default.
            for other in ORDER {
                if other != id {
                    assert_eq!(rules.letter(other), Rules::DEFAULT.letter(other));
                }
            }
        }
    }
    for (_, text) in PRESETS {
        assert_eq!(Rules::parse(text).unwrap().to_string(), text);
    }
}

#[test]
fn an_unknown_toggle_is_named() {
    let err = Rules::parse("S14=b,S99=a").unwrap_err();
    assert_eq!(err, RulesError::UnknownToggle("S99".into()));
    assert!(err.to_string().contains("S99"), "{err}");
    assert_eq!(
        Rules::DEFAULT.with("S2", 'a').unwrap_err(),
        RulesError::UnknownToggle("S2".into())
    );
}

#[test]
fn an_unknown_letter_is_named() {
    let err = Rules::parse("S25=c").unwrap_err();
    assert_eq!(
        err,
        RulesError::UnknownLetter {
            toggle: "S25".into(),
            letter: "c".into()
        }
    );
    let text = err.to_string();
    assert!(text.contains("S25") && text.contains('c'), "{text}");
    assert!(matches!(
        Rules::parse("S14=ab").unwrap_err(),
        RulesError::UnknownLetter { .. }
    ));
}

#[test]
fn malformed_text_is_refused() {
    for text in ["S14", "S14=", "=b", "S14=b,,S25=b", "S14=b,S14=a"] {
        assert!(Rules::parse(text).is_err(), "{text}");
    }
}
