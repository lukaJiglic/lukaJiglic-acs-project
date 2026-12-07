//! Spec 031, criterion 8: how many deals of rule-v0 self-play change under
//! 35 points plus a card (D197).
//!
//! A deal changes exactly when the declarer's side wins on card points with
//! 106 thirds (`Score::won_on_a_card`): under the old rule of 36 points it
//! was a loss. The arena's deals start with zero radelci, so no radelc
//! carries the change on. All four seats are rule-v0, so one seating is
//! the whole deal.
//!
//! Run (cmd, from `src\bots`):
//!
//! ```text
//! cargo test --release --test thirty_five_count -- --ignored --nocapture
//! ```

use std::collections::BTreeMap;

use tarok_bots::BotKind;
use tarok_bots::arena::play_seating;

const SEED: u64 = 31_000;
const DEALS: u64 = 20_000;

#[test]
#[ignore]
fn criterion_8_count_the_deals_that_change() {
    let rule = BotKind::RuleV0;
    // Per contract: deals, deals won on a card, and the sum of the game
    // parts that flip sign (the declarer's side gains twice its game part).
    let mut by_contract: BTreeMap<String, (u64, u64, i64)> = BTreeMap::new();
    let mut changed = 0u64;
    for d in 0..DEALS {
        let played = play_seating(SEED, d, 0, [&rule, &rule]).expect("rule-v0 plays legally");
        let score = played.game.score().expect("over");
        let contract = played.game.public().contract().expect("a contract");
        let entry = by_contract.entry(format!("{contract:?}")).or_default();
        entry.0 += 1;
        if score.won_on_a_card() {
            changed += 1;
            entry.1 += 1;
            let declarer = played.game.public().declarer().expect("a declarer");
            entry.2 += 2 * i64::from(score.parts(declarer).game);
        }
    }
    println!("rule-v0 self-play, seed base {SEED}, {DEALS} deals");
    println!("contract | deals | won on a card (changed) | gain of the declarer per changed deal");
    for (contract, (deals, on_a_card, gain)) in &by_contract {
        let per = if *on_a_card > 0 {
            *gain as f64 / *on_a_card as f64
        } else {
            0.0
        };
        println!("{contract} | {deals} | {on_a_card} | {per:+.1}");
    }
    println!(
        "changed: {changed} of {DEALS} ({:.2}%)",
        100.0 * changed as f64 / DEALS as f64
    );
    assert!(changed > 0, "some deal is won on a card");
}
