//! Spec 036 part 3, criteria 17 to 20: the bots, the arena and the probe
//! under the T0 rule toggles. Written from the criteria before the code.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use rayon::prelude::*;
use tarok_bots::arena::{self, Maker, deal_of, play_seating_under, rules_arg};
use tarok_bots::model_rules::{ModelRules, RuleValues, SWITCH_SLOTS, write_rule_inputs};
use tarok_bots::net::{ChoiceRule, observe_for, observe_views_in};
use tarok_bots::rule_probe::{Settings, probe};
use tarok_bots::{BotKind, BotView, Budget, Key, Letter, Model, NetMaker, SearchMaker, rule_v0};
use tarok_engine::encode::{SuitOrder, rule_features, rule_slots};
use tarok_engine::net::weights::{self, Tensor};
use tarok_engine::{Action, Card, Contract, Game, Phase, Rules};

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn bytes(model: &str) -> Vec<u8> {
    std::fs::read(repo(&format!("models/{model}/model.safetensors"))).expect("a released model")
}

fn net(bytes: &[u8], name: &str) -> NetMaker {
    NetMaker {
        model: Arc::new(Model::from_bytes(bytes).expect("a weight file")),
        name: name.into(),
        rule: ChoiceRule::LikelyBeforePlay,
    }
}

/// A weight file with its metadata key `key` set to `value`.
fn with_metadata(bytes: &[u8], key: &str, value: &str) -> Vec<u8> {
    let file = weights::parse(bytes).unwrap();
    let mut metadata = file.metadata.clone();
    metadata.insert(key.into(), value.into());
    let tensors: Vec<(String, Tensor)> = file.tensors.into_iter().collect();
    weights::write(&tensors, &metadata)
}

/// A weight file whose rule columns are copies (spec 036, criterion 16):
/// every non-Default G1 column is its Default column, the G2 columns are
/// zero. Done here on the exported first layer.
fn copied_rule_columns(bytes: &[u8]) -> Vec<u8> {
    let file = weights::parse(bytes).unwrap();
    let name = ["state_proj.weight", "trunk.0.weight"]
        .into_iter()
        .find(|n| file.tensors.contains_key(*n))
        .expect("a first layer");
    let tensor = &file.tensors[name];
    let (rows, cols) = (tensor.shape()[0], tensor.shape()[1]);
    let mut w = tensor.to_f32();
    let slots = rule_slots();
    for &(toggle, _, feature) in &slots {
        let default = Rules::DEFAULT.letter(toggle).unwrap();
        let from = slots
            .iter()
            .find(|&&(t, l, _)| t == toggle && l == default)
            .map(|&(_, _, f)| f);
        for r in 0..rows {
            w[r * cols + feature] = match from {
                // A G1 value: its Default's column (the Default's own too).
                Some(f) => w[r * cols + f],
                // A G2 slot: zero.
                None => 0.0,
            };
        }
    }
    let mut tensors: Vec<(String, Tensor)> = file.tensors.clone().into_iter().collect();
    let replaced = Tensor::f16_from_f32(vec![rows, cols], &w);
    assert_eq!(
        replaced.dtype(),
        tensor.dtype(),
        "the release files are f16"
    );
    for (n, t) in &mut tensors {
        if n == name {
            *t = replaced.clone();
        }
    }
    weights::write(&tensors, &file.metadata)
}

/// The presets and 16 rule sets drawn from a fixed seed, as spec 036
/// criterion 5 (`src/engine/tests/common/mod.rs`, `rule_sets`).
fn rule_sets() -> Vec<(String, Rules)> {
    let mut sets: Vec<(String, Rules)> = Rules::PRESETS
        .iter()
        .map(|name| (name.to_string(), Rules::preset(name).unwrap()))
        .collect();
    let mut state: u64 = 36u64.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut below = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    for i in 0..16 {
        let mut rules = Rules::DEFAULT;
        for id in &Rules::TOGGLES[1..] {
            let letters: Vec<char> = Rules::letters(id).unwrap().chars().collect();
            rules = rules.with(id, letters[below(letters.len())]).unwrap();
        }
        sets.push((format!("drawn {i}: {rules}"), rules));
    }
    sets
}

/// The rule sets of criterion 5 and two with the switch on.
fn rule_sets_and_switch() -> Vec<(String, Rules)> {
    let mut sets = rule_sets();
    for base in ["default", "pagat"] {
        let rules = Rules::preset(base).unwrap().with("S6", 'a').unwrap();
        sets.push((format!("{base} with S6=a"), rules));
    }
    sets
}

/// Plays `deals` deals of every rule set with `maker` in all four seats.
/// The arena is the referee: an illegal action is an error.
fn all_seats(maker: &dyn Maker, sets: &[(String, Rules)], deals: u64, seed: u64) -> u64 {
    let mut played = 0;
    for (name, rules) in sets {
        let errors: Vec<String> = (0..deals)
            .into_par_iter()
            .filter_map(|d| {
                play_seating_under(seed, d, 0, [maker, maker], *rules)
                    .err()
                    .map(|e| format!("{name}: {e}"))
            })
            .collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));
        played += deals;
    }
    played
}

// ---------------------------------------------------------- criterion 17

#[test]
fn c17_the_fixed_bots_play_legally_under_every_rule_set() {
    let sets = rule_sets_and_switch();
    for kind in BotKind::ALL {
        let played = all_seats(&kind, &sets, 2_000, 36_017);
        assert_eq!(played, 2_000 * sets.len() as u64, "{}", kind.name());
    }
}

#[test]
fn c17_the_playout_bot_plays_legally_under_every_rule_set() {
    let maker = SearchMaker::new(Budget { redraws: 2, cap: 3 });
    all_seats(&maker, &rule_sets_and_switch(), 2_000, 36_018);
}

#[test]
fn c17_the_net_bot_plays_legally_under_every_rule_set_short() {
    // The short run of the test below, for every `cargo test`.
    let maker = net(&bytes("tarok-c2"), "net:tarok-c2");
    all_seats(&maker, &rule_sets_and_switch(), 10, 36_019);
}

#[test]
#[ignore = "about 40,000 net games; run by hand with --ignored"]
fn c17_the_net_bot_plays_legally_under_every_rule_set() {
    let maker = net(&bytes("tarok-c2"), "net:tarok-c2");
    all_seats(&maker, &rule_sets_and_switch(), 2_000, 36_019);
}

/// The first position under `rules` in seeded games of random bots where
/// the seat to act may play `card` into a trick that holds the other two
/// trula cards, the pagat not last. Returns the game.
fn trula_spot(rules: Rules, card: Card) -> Game {
    let trula = [Card::PAGAT, Card::MOND, Card::SKIS];
    for d in 0..20_000u64 {
        let (_, deal, dealer) = deal_of(36_170, d);
        let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
        let mut bots: Vec<_> = (0..4)
            .map(|s| {
                BotKind::Random.make(Key {
                    seed: 36_170,
                    deal: d,
                    seat: s,
                    letter: Letter::A,
                })
            })
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            let trick = game.public().current_trick();
            let others: Vec<Card> = trula.into_iter().filter(|&c| c != card).collect();
            if game.phase() == Phase::Play
                && trick.len() == 2
                && others.iter().all(|c| trick.contains(c))
                && trick[1] != Card::PAGAT
                && game
                    .legal_actions()
                    .contains(tarok_engine::Action::Play(card))
            {
                return game;
            }
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let action = bots[seat.index()].act(&view).action;
            game.apply(action).unwrap();
        }
    }
    panic!("no trula spot in 20,000 deals");
}

/// The same game under other rules: the same deal and actions.
fn replayed(game: &Game, rules: Rules) -> Game {
    let full = game.full();
    let public = game.public();
    let mut again = Game::with_rules(
        &tarok_bots::team_play::start_deal(game),
        public.dealer(),
        [0; 4],
        rules,
    );
    for action in full.actions() {
        again.apply(action).unwrap();
    }
    again
}

#[test]
fn c17_rule_v0_reads_who_takes_a_trula_trick_from_the_rules() {
    // The trick holds the pagat and the mond, the pagat first; the seat may
    // play the škis. Under S40 a the pagat is not last, so the škis takes
    // the trick; under S40 b the pagat takes it (reading 12).
    let b = Rules::DEFAULT.with("S40", 'b').unwrap();
    let under_b = trula_spot(b, Card::SKIS);
    let under_a = replayed(&under_b, Rules::DEFAULT);
    let view = |g: &Game| -> bool {
        let seat = g.to_act().unwrap();
        let v = BotView::new(g.public(), g.private(seat), g.legal_actions());
        rule_v0::wins_now(&v, Card::SKIS).unwrap()
    };
    assert!(view(&under_a), "S40 a: the škis takes the trick");
    assert!(!view(&under_b), "S40 b: the pagat takes the trick");
}

#[test]
fn c17_rule_v0_and_team_play_read_barvni_valat() {
    use tarok_engine::trick::{winner_colour, winner_so_far};
    // In barvni valat a tarok does not take a led suit. The trick winner of
    // rule-v0 and of the team-play measure follows the engine there.
    let rules = Rules::DEFAULT.with("S6", 'a').unwrap();
    let (mut checked, mut spots) = (0, 0);
    for d in 0..20_000u64 {
        let (_, deal, dealer) = deal_of(36_173, d);
        let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
        let mut bots: Vec<_> = (0..4)
            .map(|s| {
                BotKind::Random.make(Key {
                    seed: 36_173,
                    deal: d,
                    seat: s,
                    letter: Letter::A,
                })
            })
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            if game.phase() == Phase::Play
                && game.public().contract() != Some(Contract::BarvniValat)
            {
                break;
            }
            let trick = game.public().current_trick();
            if game.phase() == Phase::Play
                && trick.len() >= 2
                && trick[0].suit().is_some()
                && trick[1..].iter().any(|c| c.is_tarok())
            {
                assert_eq!(
                    rule_v0::trick_winner(game.public(), trick),
                    winner_colour(trick)
                );
                assert_ne!(winner_colour(trick), winner_so_far(trick));
                checked += 1;
            }
            if game.phase() == Phase::Play
                && let Some(spot) = tarok_bots::team_play::spot(&game)
            {
                assert!(spot.colour);
                assert_eq!(spot.teammate_position, winner_colour(&spot.trick));
                // A card takes the trick from the teammate as the engine says.
                for &card in &spot.legal {
                    let mut cards = spot.trick.clone();
                    cards.push(card);
                    let takes = winner_colour(&cards) == spot.trick.len();
                    let m = tarok_bots::team_play::choice(&spot, card);
                    assert_eq!(m.overtake, f64::from(u8::from(takes)), "{cards:?}");
                }
                spots += 1;
            }
            // Bid solo tri, else pass; raise to barvni valat whenever it is
            // legal; else random.
            let legal = game.legal_actions();
            let solo = Action::Bid(Contract::SoloTri);
            let action = if legal.contains(Action::BarvniValat) {
                Action::BarvniValat
            } else if legal.contains(solo) {
                solo
            } else if legal.contains(Action::Pass) && game.phase() == Phase::Bidding {
                Action::Pass
            } else {
                let view = BotView::new(game.public(), game.private(seat), legal);
                bots[seat.index()].act(&view).action
            };
            game.apply(action).unwrap();
        }
        if checked >= 200 && spots >= 20 {
            break;
        }
    }
    assert!(checked >= 200, "{checked} barvni valat tricks");
    assert!(spots >= 20, "{spots} team-play spots in barvni valat");
}

#[test]
fn c17_the_team_play_measure_reads_who_takes_a_trula_trick() {
    use tarok_bots::team_play::{Group, Spot, choice};
    use tarok_engine::rules::TrulaTrick;
    // The teammate's mond leads the trick over an opponent's pagat; the
    // seat may play the škis. Under S40 a the škis takes the trick from
    // the teammate; under S40 b the pagat takes it.
    let spot = |trula| Spot {
        seat: tarok_engine::Seat::ALL[2],
        group: Group::Partner,
        declarer_side: true,
        partner_public: true,
        legal: vec![Card::SKIS, Card::tarok(2).unwrap()],
        trick: vec![Card::PAGAT, Card::MOND],
        teammate_position: 1,
        trula,
        colour: false,
    };
    assert_eq!(
        choice(&spot(TrulaTrick::PagatLast), Card::SKIS).overtake,
        1.0
    );
    assert_eq!(
        choice(&spot(TrulaTrick::AnyOrder), Card::SKIS).overtake,
        0.0
    );
}

#[test]
fn c17_the_redraw_does_not_ban_the_skis_when_the_pagat_takes_the_trick() {
    use tarok_bots::redraw::negative_bans;
    // Klop under S40 b: the trick holds the pagat, then the mond. The
    // seat to act holds the škis and plays another tarok. The škis would not have
    // taken the trick (the pagat takes a trula trick in any order), so the
    // duty to beat bans nothing; under S40 a it would ban the škis.
    let b = Rules::DEFAULT.with("S40", 'b').unwrap();
    for d in 0..400_000u64 {
        let (_, deal, dealer) = deal_of(36_172, d);
        let mut game = Game::with_rules(&deal, dealer, [0; 4], b);
        let mut bots: Vec<_> = (0..4)
            .map(|s| {
                BotKind::Random.make(Key {
                    seed: 36_172,
                    deal: d,
                    seat: s,
                    letter: Letter::A,
                })
            })
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            if game.phase() == Phase::Play && game.public().contract() == Some(Contract::Klop) {
                let trick = game.public().current_trick();
                let other = game
                    .legal_actions()
                    .iter()
                    .find(|a| matches!(a, Action::Play(c) if c.is_tarok() && *c != Card::SKIS));
                let at = |c: Card| trick.iter().position(|&x| x == c);
                if at(Card::PAGAT)
                    .zip(at(Card::MOND))
                    .is_some_and(|(p, m)| p < m)
                    && game.private(seat).hand().contains(Card::SKIS)
                    && let Some(other) = other
                {
                    game.apply(other).unwrap();
                    let bans = negative_bans(game.public());
                    assert!(!bans[seat.index()].contains(Card::SKIS), "deal {d}");
                    return;
                }
            }
            // Every seat passes: klop. Then random cards.
            let legal = game.legal_actions();
            let action = if legal.contains(Action::Pass) {
                Action::Pass
            } else {
                let view = BotView::new(game.public(), game.private(seat), legal);
                bots[seat.index()].act(&view).action
            };
            game.apply(action).unwrap();
        }
    }
    panic!("no such klop trick in 400,000 deals");
}

#[test]
fn c17_the_redraw_bans_stay_sound_under_s40_b() {
    use tarok_bots::redraw::negative_bans;
    // In klop and berač a seat's played cards ban the cards it cannot
    // hold (the duty to beat). Under S40 b who takes a trula trick changes,
    // so the bans read it. Sound: no seat ever holds a banned card.
    let mut checked = 0u64;
    for rules in [
        Rules::DEFAULT.with("S40", 'b').unwrap(),
        Rules::preset("taroknet").unwrap(),
    ] {
        for d in 0..6_000u64 {
            let (_, deal, dealer) = deal_of(36_171, d);
            let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
            let mut bots: Vec<_> = (0..4)
                .map(|s| {
                    BotKind::Random.make(Key {
                        seed: 36_171,
                        deal: d,
                        seat: s,
                        letter: Letter::A,
                    })
                })
                .collect();
            while game.phase() != Phase::Over {
                let seat = game.to_act().unwrap();
                if game.phase() == Phase::Play {
                    let bans = negative_bans(game.public());
                    for s in tarok_engine::Seat::ALL {
                        let held = game.private(s).hand() & bans[s.index()];
                        assert!(
                            held.is_empty(),
                            "deal {d}: seat {} holds banned {held:?}",
                            s.index()
                        );
                        checked += u64::from(!bans[s.index()].is_empty());
                    }
                }
                let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
                let action = bots[seat.index()].act(&view).action;
                game.apply(action).unwrap();
            }
        }
    }
    assert!(checked > 1_000, "{checked} bans checked");
}

// ---------------------------------------------------------- criterion 18

#[test]
fn c18_the_lists_read_and_print_as_the_export_writes_them() {
    let text =
        "S6=b,S14=ab,S15=a,S18=a,S22=a,S25=ab,S26=a,S28=b,S29=a,S31=a,S32=abc,S33=a,S40=a,S41=a";
    let values = RuleValues::parse(text).unwrap();
    assert_eq!(values.to_string(), text);
    assert!(values.contains("S32", 'c') && values.contains("S14", 'b'));
    assert!(!values.contains("S40", 'b') && !values.contains("S6", 'a'));
    assert_eq!(
        RuleValues::default_only().to_string(),
        "S6=b,S14=a,S15=a,S18=a,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=a,S41=a"
    );
    // A list of before S41 (spec 041) names thirteen toggles: those models
    // were trained on the side's pagat ultimo.
    let before = text.replace(",S41=a", "");
    assert_eq!(RuleValues::parse(&before).unwrap(), values);
    assert!(!values.contains("S41", 'b'));
    for bad in [
        "S6=b",                           // toggles missing
        &text.replace("S25=ab", "S25=x"), // an unknown letter
        &text.replace("S25=ab", "S99=a"), // an unknown toggle
        &format!("{text},S25=a"),         // a toggle twice
        &text.replace("S25=ab", "S25="),  // no letter
    ] {
        assert!(RuleValues::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn c18_the_released_models_hold_the_default_only() {
    for name in ["tarok-c1", "tarok-c2"] {
        let model = Model::from_bytes(&bytes(name)).unwrap();
        assert_eq!(*model.rules(), ModelRules::default(), "{name}");
        assert!(!model.rules().takes_switch());
    }
}

#[test]
fn c18_a_bad_list_in_a_weight_file_is_refused() {
    let bad = with_metadata(&bytes("tarok-c2"), "trained_rules", "S25=ab");
    let err = Model::from_bytes(&bad).err().expect("refused").to_string();
    assert!(err.contains("trained_rules"), "{err}");
}

/// The rule features in a state.
fn rule_inputs(state: &[f32]) -> Vec<usize> {
    rule_slots()
        .into_iter()
        .map(|(_, _, f)| f)
        .filter(|&f| state[f] == 1.0)
        .collect()
}

/// A decision of a seeded game under `rules`, a few actions in.
fn some_decision(rules: Rules) -> Game {
    let (_, deal, dealer) = deal_of(36_180, 3);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
    for _ in 0..3 {
        let a = game.legal_actions().iter().next().unwrap();
        game.apply(a).unwrap();
    }
    game
}

#[test]
fn c18_tarok_c2_reads_the_default_inputs_under_pagat() {
    let model = Model::from_bytes(&bytes("tarok-c2")).unwrap();
    let pagat = Rules::preset("pagat").unwrap();
    let game = some_decision(pagat);
    let seat = game.to_act().unwrap();
    let (public, own, legal) = (game.public(), game.private(seat), game.legal_actions());
    let raw = observe_views_in(public, own, legal, SuitOrder::IDENTITY);
    let fed = observe_for(model.rules(), public, own, legal, SuitOrder::IDENTITY);
    // The game is pagat's: its own encoding writes pagat's inputs.
    assert_eq!(rule_inputs(&raw.state), rule_features(pagat));
    // The network reads the Default's, and nothing else changes.
    assert_eq!(rule_inputs(&fed.state), rule_features(Rules::DEFAULT));
    let rule = rule_slots()
        .into_iter()
        .map(|(_, _, f)| f)
        .collect::<Vec<_>>();
    for (i, (a, b)) in raw.state.iter().zip(&fed.state).enumerate() {
        if !rule.contains(&i) {
            assert_eq!(a, b, "feature {i}");
        }
    }
    assert_eq!(raw.tokens, fed.tokens);
}

#[test]
fn c18_a_model_trained_on_s25_b_reads_s25_b() {
    let trained =
        "S6=b,S14=a,S15=a,S18=a,S22=a,S25=ab,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=a,S41=a";
    let file = with_metadata(&bytes("tarok-c2"), "trained_rules", trained);
    let model = Model::from_bytes(&file).unwrap();
    let rules = Rules::parse("S25=b,S29=b").unwrap();
    let game = some_decision(rules);
    let seat = game.to_act().unwrap();
    let fed = observe_for(
        model.rules(),
        game.public(),
        game.private(seat),
        game.legal_actions(),
        SuitOrder::IDENTITY,
    );
    // S25 b was trained: it is read. S29 b was not: the Default's a.
    assert_eq!(
        rule_inputs(&fed.state),
        rule_features(Rules::parse("S25=b").unwrap())
    );
    assert_eq!(model.rules().seen(rules), Rules::parse("S25=b").unwrap());
}

#[test]
fn c18_the_net_bot_never_takes_slots_10_and_89_without_the_switch() {
    let maker = net(&bytes("tarok-c2"), "net:tarok-c2");
    let rules = Rules::DEFAULT.with("S6", 'a').unwrap();
    let mut offered = 0u32;
    for d in 0..300u64 {
        let (_, deal, dealer) = deal_of(36_181, d);
        let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
        let mut bots: Vec<_> = (0..4)
            .map(|s| {
                maker.make(Key {
                    seed: 36_181,
                    deal: d,
                    seat: s,
                    letter: Letter::A,
                })
            })
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            let legal = game.legal_actions();
            offered += u32::from(legal.iter().any(|a| SWITCH_SLOTS.contains(&a.slot())));
            let view = BotView::new(game.public(), game.private(seat), legal);
            let action = bots[seat.index()].act(&view).action;
            assert!(
                !SWITCH_SLOTS.contains(&action.slot()),
                "deal {d}: slot {}",
                action.slot()
            );
            game.apply(action).unwrap();
        }
    }
    // The test means something: the slots were legal often.
    assert!(
        offered > 300,
        "slots 10 and 89 legal at {offered} decisions"
    );
}

#[test]
fn c18_a_model_trained_on_the_switch_may_take_them() {
    let trained =
        "S6=ab,S14=a,S15=a,S18=a,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=a,S41=a";
    let rules = ModelRules {
        trained: RuleValues::parse(trained).unwrap(),
        measured: RuleValues::default_only(),
    };
    assert!(rules.takes_switch());
    // The first bid under the switch: odprti berač (slot 10) is legal.
    let (_, deal, dealer) = deal_of(36_182, 0);
    let game = Game::with_rules(
        &deal,
        dealer,
        [0; 4],
        Rules::DEFAULT.with("S6", 'a').unwrap(),
    );
    let legal = game.legal_actions();
    assert!(legal.iter().any(|a| a.slot() == 10));
    assert_eq!(rules.choosable(legal), legal);
    // A model without the switch may not take it.
    let without = ModelRules::default().choosable(legal);
    assert!(without.iter().all(|a| !SWITCH_SLOTS.contains(&a.slot())));
    assert_eq!(without.len() + 1, legal.len());
    let mut state = vec![0.0; tarok_engine::encode::STATE_FEATURES];
    write_rule_inputs(Rules::DEFAULT.with("S6", 'a').unwrap(), &mut state);
    assert!(rule_inputs(&state).contains(&1368));
}

// ---------------------------------------------------------- criterion 19

#[test]
fn c19_rules_arg_takes_a_preset_or_the_text_form() {
    assert_eq!(rules_arg("pagat"), Ok(Rules::preset("pagat").unwrap()));
    assert_eq!(rules_arg("default"), Ok(Rules::DEFAULT));
    assert_eq!(
        rules_arg("S14=b,S25=b"),
        Ok(Rules::parse("S14=b,S25=b").unwrap())
    );
    assert!(rules_arg("S99=a").unwrap_err().contains("S99"));
    assert!(rules_arg("nopreset").is_err());
}

#[test]
fn c19_the_arena_plays_under_the_rules_and_names_them() {
    let majority = Rules::preset("majority").unwrap();
    let t = arena::run_under(&BotKind::RuleV0, &BotKind::Random, 36_190, 12, 2, majority).unwrap();
    assert_eq!(t.rules, majority);
    let dir = std::env::temp_dir().join(format!("tarok-c19-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("match");
    let written = t.write(&out, true).unwrap();
    // The records are written under the rules and replay under them.
    assert_eq!(written.records_exported, written.records_replayed_equal);
    assert!(written.records_exported > 0);
    let summary: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("match.json")).unwrap()).unwrap();
    assert_eq!(summary["rules"]["preset"], "majority");
    assert_eq!(summary["rules"]["text"], majority.to_string());
    let deals: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("match-deals.json")).unwrap())
            .unwrap();
    assert_eq!(deals["rules"]["preset"], "majority");
    std::fs::remove_dir_all(&dir).unwrap();
    // The cards are the Default's; the run under the Default names it.
    let d = arena::run(&BotKind::RuleV0, &BotKind::Random, 36_190, 12, 2).unwrap();
    for (x, y) in t.deals.iter().zip(&d.deals) {
        assert_eq!(x.seatings[0].hands, y.seatings[0].hands);
    }
    assert_eq!(d.rules, Rules::DEFAULT);
}

#[test]
fn c19_the_games_follow_the_rules_in_force() {
    // The arena's game holds the rules it was asked for.
    let taroknet = Rules::preset("taroknet").unwrap();
    let played =
        play_seating_under(36_191, 0, 0, [&BotKind::Random, &BotKind::Random], taroknet).unwrap();
    assert_eq!(played.game.public().rules(), taroknet);
}

fn run_bin(bin: &str, args: &[&str]) -> std::process::Output {
    std::process::Command::new(bin)
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

#[test]
fn c19_contract_table_and_team_play_take_rules() {
    let dir = std::env::temp_dir().join(format!("tarok-c19-bins-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model = repo("models/tarok-c2/model.safetensors");
    let model = model.to_str().unwrap();
    for (bin, deals) in [
        (env!("CARGO_BIN_EXE_contract_table"), "20"),
        (env!("CARGO_BIN_EXE_team_play"), "5"),
    ] {
        let out = dir.join("out.json");
        let o = run_bin(
            bin,
            &[
                "--model",
                model,
                "--deals",
                deals,
                "--seed",
                "36192",
                "--out",
                out.to_str().unwrap(),
                "--rules",
                "S40=b,S25=b",
            ],
        );
        assert!(
            o.status.success(),
            "{bin}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(doc["rules"]["preset"], "custom", "{bin}");
        assert_eq!(
            doc["rules"]["text"],
            Rules::parse("S40=b,S25=b").unwrap().to_string()
        );
        let bad = run_bin(bin, &["--model", model, "--rules", "S99=a"]);
        assert!(!bad.status.success());
    }
    // The games follow the rules: E3's declarer points differ between the
    // Default and S25 b (no rounding to 5) on the same deals.
    let table = |rules: &str| -> serde_json::Value {
        let out = dir.join(format!("e3-{}.json", rules.replace(['=', ','], "")));
        let o = run_bin(
            env!("CARGO_BIN_EXE_contract_table"),
            &[
                "--model",
                model,
                "--deals",
                "40",
                "--seed",
                "36193",
                "--out",
                out.to_str().unwrap(),
                "--rules",
                rules,
            ],
        );
        assert!(o.status.success());
        serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap()
    };
    assert_ne!(table("default")["rule_v0"], table("S25=b")["rule_v0"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---------------------------------------------------------- criterion 20

fn small() -> Settings {
    Settings {
        positions: 40,
        seed: 36_200,
        max_deals: 2_000,
    }
}

#[test]
fn c20_a_model_with_copied_rule_columns_changes_nothing() {
    let model = Arc::new(Model::from_bytes(&copied_rule_columns(&bytes("tarok-c1"))).unwrap());
    let out = probe(&model, "copies", &small());
    let toggles = out["toggles"].as_array().unwrap();
    assert_eq!(toggles.len(), Rules::TOGGLES.len());
    for t in toggles {
        for (phase, share) in t["changed"].as_object().unwrap() {
            assert_eq!(share.as_f64(), Some(0.0), "{} {phase}", t["toggle"]);
        }
    }
    // Every decision phase has positions.
    let phases = out["positions"].as_object().unwrap();
    assert!(
        phases.values().all(|n| n.as_u64().unwrap() > 0),
        "{phases:?}"
    );
    assert_eq!(out["s31"]["solo_brez_a"], out["s31"]["solo_brez_b"]);
}

#[test]
fn c20_the_released_model_reacts_to_some_input() {
    // tarok-c1's non-Default columns were never trained: some input moves
    // some choice. The probe sees it.
    let model = Arc::new(Model::from_bytes(&bytes("tarok-c1")).unwrap());
    let out = probe(&model, "tarok-c1", &small());
    let moved: f64 = out["toggles"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|t| {
            t["changed"]
                .as_object()
                .unwrap()
                .values()
                .map(|v| v.as_f64().unwrap())
                .collect::<Vec<_>>()
        })
        .sum();
    assert!(moved > 0.0);
}

#[test]
fn c20_a_seeded_run_gives_the_same_file_twice() {
    let model = Arc::new(Model::from_bytes(&bytes("tarok-c2")).unwrap());
    // One thread and four: the file does not depend on the pool.
    let on = |threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| probe(&model, "tarok-c2", &small()))
    };
    let a = on(1);
    let b = on(4);
    assert_eq!(a, b);
    let other = probe(
        &model,
        "tarok-c2",
        &Settings {
            seed: 36_201,
            ..small()
        },
    );
    assert_ne!(a["positions_hash"], other["positions_hash"]);
}
