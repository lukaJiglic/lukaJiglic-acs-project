//! The card decisions the light player learns from ([`tarok_bots::light`],
//! spec 049), out of deals that the agent has played. From `src\bots`:
//!
//! ```text
//! cargo run --release --bin light_rows -- OUT PART [PART ...]
//! ```
//!
//! A PART is a file of `bid_labels`. All numbers are u16, little-endian:
//! `OUT.decisions` has per decision its deal's place in the files (two
//! numbers, the low half first), the number of cards, the place of the card
//! played, the place of `rule-v0`'s card and the shared numbers;
//! `OUT.cards` has the numbers of each card.
//!
//! `light_rows --judge FILE PART [PART ...]` writes nothing: it says how often
//! the light player of FILE plays the agent's card, and the time of a card.

use std::fs;
use std::time::Instant;

use rayon::prelude::*;
use tarok_bots::BotView;
use tarok_bots::labels::{DEAL_BYTES, MAX_DEAL_ACTIONS};
use tarok_bots::light::{Light, Question, question};
use tarok_engine::{Action, Deal, Game, Rules, Seat};

/// Replays a deal record; each question with the place of the card played.
fn decisions(record: &[u8]) -> Vec<(Question, usize)> {
    let seed = u64::from_le_bytes(record[4..12].try_into().expect("eight bytes"));
    let dealer = Seat::ALL[usize::from(record[12])];
    let n = usize::from(record[13]);
    let slots = &record[DEAL_BYTES - MAX_DEAL_ACTIONS..][..n];
    let mut game = Game::with_rules(&Deal::from_seed(seed), dealer, [0; 4], Rules::DEFAULT);
    let mut out = Vec::new();
    for &slot in slots {
        let action = Action::from_slot(usize::from(slot)).expect("a slot of the file");
        let seat = game.to_act().expect("a seat to act");
        let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
        if let (Some(q), Action::Play(card)) = (question(&view), action) {
            let at = q.cards[..q.n].iter().position(|&c| c == card);
            out.push((q, at.expect("a legal card")));
        }
        game.apply(action).expect("a legal action of the file");
    }
    assert!(game.to_act().is_none(), "the deal ends");
    out
}

/// The records of the deals in a part file.
fn records(data: &[u8]) -> Vec<&[u8]> {
    assert_eq!(&data[..4], b"S043");
    let n = u32::from_le_bytes(data[12..16].try_into().expect("four bytes")) as usize;
    data[16..16 + n * DEAL_BYTES].chunks(DEAL_BYTES).collect()
}

fn judge(file: &str, parts: &[String]) {
    let light = Light::from_bytes(&fs::read(file).expect("a weight file")).expect("a light player");
    let mut all = Vec::new();
    for path in parts {
        let data = fs::read(path).expect("a part file");
        let found: Vec<_> = (records(&data).par_iter())
            .flat_map(|r| decisions(r))
            .collect();
        all.extend(found);
    }
    let started = Instant::now();
    let same = (all.iter().filter(|(q, at)| light.best(q) == *at)).count();
    let time = started.elapsed().as_nanos() as usize / all.len();
    println!("{same} of {} decisions, {time} ns for an answer", all.len());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() > 2 && args[0] == "--judge" {
        return judge(&args[1], &args[2..]);
    }
    assert!(args.len() >= 2, "usage: light_rows OUT PART [PART ...]");
    let (mut rows, mut cards, mut deals, mut count) = (Vec::new(), Vec::new(), 0u32, 0);
    for path in &args[1..] {
        let data = fs::read(path).expect("a part file");
        let found: Vec<_> = records(&data).par_iter().map(|r| decisions(r)).collect();
        for deal in found {
            for (q, at) in deal {
                let head = [
                    deals as u16,
                    (deals >> 16) as u16,
                    q.n as u16,
                    at as u16,
                    q.rule as u16,
                ];
                rows.extend(head.iter().chain(&q.shared).flat_map(|x| x.to_le_bytes()));
                let own = q.own[..q.n].iter().flatten();
                cards.extend(own.flat_map(|x| x.to_le_bytes()));
                count += 1;
            }
            deals += 1;
        }
    }
    fs::write(format!("{}.decisions", args[0]), rows).expect("the decisions");
    fs::write(format!("{}.cards", args[0]), cards).expect("the cards");
    println!("{count} decisions of {deals} deals");
}
