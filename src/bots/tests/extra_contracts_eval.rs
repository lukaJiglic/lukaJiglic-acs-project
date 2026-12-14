//! Spec 037 part 1, criterion 8: the arena, E3 (`contract_table`), E7
//! (`team_play`) and E8 run with the switch on, through spec 036's rules,
//! and list both contracts.

use tarok_bots::arena::{self, Maker, deal_of, play_seating_under, rules_arg};
use tarok_bots::eval_tables::Table;
use tarok_bots::team_play::{Group, group};
use tarok_bots::{BotKind, BotView, Key, Letter};
use tarok_engine::{Action, Contract, Game, Phase, Rules};

fn switch() -> Rules {
    Rules::parse("S6=a").unwrap()
}

/// Random play, but solo tri bid where legal and the raise taken where
/// legal: deals of barvni valat come up often.
fn raising_game(seed: u64, d: u64, rules: Rules) -> Game {
    let (_, deal, dealer) = deal_of(seed, d);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
    let mut bots: Vec<_> = (0..4)
        .map(|s| {
            BotKind::Random.make(Key {
                seed,
                deal: d,
                seat: s,
                letter: Letter::A,
            })
        })
        .collect();
    while game.phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let legal = game.legal_actions();
        let action = if legal.contains(Action::BarvniValat) {
            Action::BarvniValat
        } else if legal.contains(Action::Bid(Contract::SoloTri)) && d.is_multiple_of(2) {
            Action::Bid(Contract::SoloTri)
        } else {
            let view = BotView::new(game.public(), game.private(seat), legal);
            bots[seat.index()].act(&view).action
        };
        game.apply(action).unwrap();
    }
    game
}

#[test]
fn c8_rules_arg_takes_the_switch() {
    let rules = rules_arg("S6=a").unwrap();
    assert!(rules.extra_contracts);
    assert!(rules_arg("pagat").is_ok());
}

#[test]
fn c8_the_arena_plays_both_contracts_with_the_switch_on() {
    let t = arena::run_under(&BotKind::RuleV0, &BotKind::Random, 37_080, 400, 2, switch()).unwrap();
    assert_eq!(t.rules, switch());
    let dir = std::env::temp_dir().join(format!("tarok-037-c8-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let written = t.write(&dir.join("match"), true).unwrap();
    // Every record, the new contracts' too, replays equal (criterion 11).
    assert_eq!(written.records_exported, written.records_replayed_equal);
    let summary: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("match.json")).unwrap()).unwrap();
    assert_eq!(summary["rules"]["text"], switch().to_string());
    let per_contract = &summary["spread"]["per_contract"];
    for name in ["odprti berac", "barvni valat"] {
        assert!(per_contract.get(name).is_some(), "{name}: {per_contract}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn c8_e3_lists_both_contracts() {
    let mut table = Table::default();
    for d in 0..600 {
        table.add(&raising_game(37_081, d, switch()));
    }
    for name in ["odprti berac", "barvni valat"] {
        let row = table
            .contracts
            .get(name)
            .unwrap_or_else(|| panic!("no row {name}"));
        assert!(row.deals > 0, "{name}");
    }
    let doc = table.to_json("random", 37_081);
    let text = doc.to_string();
    assert!(text.contains("odprti berac") && text.contains("barvni valat"));
}

#[test]
fn c8_e7_counts_odprti_berac_in_its_berac_group() {
    let mut seen = 0;
    for d in 0..2_000 {
        let rules = switch();
        let (_, deal, dealer) = deal_of(37_082, d);
        let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
        let mut bots: Vec<_> = (0..4)
            .map(|s| {
                BotKind::Random.make(Key {
                    seed: 37_082,
                    deal: d,
                    seat: s,
                    letter: Letter::A,
                })
            })
            .collect();
        while game.phase() != Phase::Over {
            let seat = game.to_act().unwrap();
            if game.phase() == Phase::Play
                && game.public().contract() == Some(Contract::OdprtiBerac)
            {
                assert_eq!(group(&game), Some(Group::Berac));
                seen += 1;
                break;
            }
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let action = bots[seat.index()].act(&view).action;
            game.apply(action).unwrap();
        }
    }
    assert!(seen > 20, "{seen}");
}

#[test]
fn c8_the_default_games_are_unchanged() {
    // Rule-v0's new lines never fire under the Default, and with the switch
    // on they fire only on new contracts: deal by deal, a game of rule-v0
    // in all seats under the Default takes the same actions as the same
    // deal with the switch on, unless that game is a new contract.
    let mut same = 0;
    for d in 0..300 {
        let seats: [&dyn Maker; 2] = [&BotKind::RuleV0, &BotKind::RuleV0];
        let a = play_seating_under(37_083, d, 0, seats, Rules::DEFAULT).unwrap();
        let b = play_seating_under(37_083, d, 0, seats, switch()).unwrap();
        assert_eq!(a.game.public().rules(), Rules::DEFAULT);
        assert!(!matches!(
            a.game.public().contract(),
            Some(Contract::OdprtiBerac | Contract::BarvniValat)
        ));
        let new = matches!(
            b.game.public().contract(),
            Some(Contract::OdprtiBerac | Contract::BarvniValat)
        );
        if !new {
            let (x, y): (Vec<_>, Vec<_>) = (
                a.game.full().actions().collect(),
                b.game.full().actions().collect(),
            );
            assert_eq!(x, y, "deal {d}");
            same += 1;
        }
    }
    assert!(same >= 290, "{same}");
}
