//! Spec 011, criteria 7, 13 and 14: whole deals with the bots.

use std::collections::BTreeMap;

use tarok_bots::BotKind;
use tarok_bots::arena::{Maker, Played, deal_of, play_seating};
use tarok_engine::encode::rewards;
use tarok_engine::{Action, Game};

/// The four rewards add up to zero within 1e-6 times the largest reward or
/// reward part of the deal, and at least 1e-6 (`docs/encoding.md`
/// section 4; D147, D171).
fn zero_sum(played: &Played, seed: u64, d: u64) -> Result<(), String> {
    let score = played.game.score().ok_or("no score")?;
    let r = rewards(&score);
    let largest = r
        .reward
        .iter()
        .chain(r.parts.iter().flatten())
        .fold(1f64, |m, &x| m.max(f64::from(x).abs()));
    let sum: f64 = r.reward.iter().map(|&x| f64::from(x)).sum();
    if sum.abs() > 1e-6 * largest {
        return Err(format!("rewards {:?} sum to {sum}", r.reward));
    }
    // The arena scores by the paper reward (spec 032): zero-sum too.
    let paper: f64 = r.paper_reward.iter().map(|&x| f64::from(x)).sum();
    if paper.abs() > 1e-6 * largest {
        return Err(format!("paper rewards {:?} sum to {paper}", r.paper_reward));
    }
    // The arena's entries and rewards against a game replayed apart from
    // the arena: the same deal, dealer and actions on a fresh game.
    let (_, deal, dealer) = deal_of(seed, d);
    let mut again = Game::new(&deal, dealer);
    for &slot in played.game.full().action_slots() {
        let action = Action::from_slot(usize::from(slot)).ok_or("a bad slot")?;
        again.apply(action).map_err(|e| format!("{e:?}"))?;
    }
    let replayed = again.score().ok_or("the replay did not end")?;
    if played.entries != replayed.entries() || played.rewards != rewards(&replayed).paper_reward {
        return Err("entries or rewards differ from the replayed game's score".into());
    }
    Ok(())
}

/// A table: its name, the bots A and B, and the seating of deal d.
type Table = (&'static str, [&'static dyn Maker; 2], fn(u64) -> usize);

/// The three tables of criterion 7: the rule bot in all four seats, the
/// random bot in all four seats, the rule bot in one seat among three
/// random bots (seat d mod 4: seating d mod 4 of A = rule-v0, B = random).
fn tables() -> [Table; 3] {
    [
        ("rule x4", [&BotKind::RuleV0, &BotKind::RuleV0], |_| 0),
        ("random x4", [&BotKind::Random, &BotKind::Random], |_| 0),
        (
            "rule + 3 random",
            [&BotKind::RuleV0, &BotKind::Random],
            |d| (d % 4) as usize,
        ),
    ]
}

/// Criteria 7, 13 and 14: 10,000 deals of each table. No illegal action
/// (the arena would stop), every game ends, the rewards add up to zero and
/// the entries are the game's score. Every rule-bot decision is decided by
/// one of lines 3 to 33, none by line 34. Each deal played twice gives the
/// same actions.
#[test]
fn c07_c13_c14_ten_thousand_deals_of_each_table() {
    let mut lines: BTreeMap<u8, u64> = BTreeMap::new();
    for (name, makers, seating) in tables() {
        for d in 0..10_000u64 {
            let s = seating(d);
            let played = play_seating(7011, d, s, makers).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(played.game.score().is_some(), "{name} deal {d}: not over");
            zero_sum(&played, 7011, d).unwrap_or_else(|e| panic!("{name} deal {d}: {e}"));
            for &(letter, line) in &played.lines {
                if makers[letter.index()].name() == "rule-v0" {
                    let line = line.unwrap_or_else(|| panic!("{name} deal {d}: no line"));
                    *lines.entry(line).or_default() += 1;
                }
            }
            {
                let again = play_seating(7011, d, s, makers).unwrap();
                assert_eq!(
                    again.game.full().action_slots(),
                    played.game.full().action_slots(),
                    "{name} deal {d}: not deterministic"
                );
            }
        }
    }
    let total: u64 = lines.values().sum();
    println!("rule-bot decisions by line ({total}):");
    for (line, n) in &lines {
        println!(
            "  line {line:>2}: {n:>8} ({:.2}%)",
            100.0 * *n as f64 / total as f64
        );
    }
    assert!(
        !lines.contains_key(&34),
        "line 34 decided {:?}",
        lines.get(&34)
    );
    assert!(lines.keys().all(|l| (3..=33).contains(l)), "{lines:?}");
    // Criterion 12: every rule-bot decision carries a line.
    assert!(total > 500_000, "{total}");
}
