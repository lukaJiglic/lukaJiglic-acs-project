//! Writes the labels of open positions ([`tarok_bots::open_value`], spec
//! 045):
//!
//! ```text
//! value_labels MODEL OUT BASE_SEED FIRST COUNT THREADS POOL
//! ```
//!
//! With POOL 0 the processor does all of it. Otherwise it is started by
//! `python -m tarok_train.open_value labels`, which answers for the network
//! on the graphics card: the deals up to the labelled cards are played here,
//! then POOL deals at a time are finished in step. Each step writes the open questions to
//! stdout: the count B u32, then per question, field by field: the place of
//! its cache u32, a flag to empty that cache u8, the number of tokens u8,
//! the tokens 128 x 5 i16, the state f32, the mask u8. The answer on stdin
//! is the likeliest slot of each, u8. A count of 0 ends the talk.
//!
//! Parts of 500 deals, `OUT\part-NNNNNNN.bin`. A part that is there is
//! kept, so a stopped run goes on; one from another network, seed or number
//! of deals stops the program.

use std::io::{Read, Write};
use std::path::PathBuf;

use rayon::prelude::*;
use tarok_bots::arena::read_model;
use tarok_bots::net::Observation;
use tarok_bots::one_decision::{observation, reading_order};
use tarok_bots::open_value::{self, Ending, Endings, HEADER, header, rows_of, write};
use tarok_bots::{BotView, Model};
use tarok_engine::encode::SuitOrder;
use tarok_engine::{Action, Seat};

const PART: u64 = 500;
/// Rows that a thread finishes side by side.
const GROUP: usize = 10;

/// A deal being finished, and the suit orders its four seats read in.
struct Open {
    at: (usize, usize),
    ending: Ending,
    orders: [Option<SuitOrder>; 4],
}

struct Question {
    seat: Seat,
    order: SuitOrder,
    fresh: bool,
    seen: Observation,
}

fn ask(model: &Model, open: &mut Open) -> Option<Question> {
    let seat = open.ending.next_choice()?;
    let g = &open.ending.game;
    let view = BotView::new(g.public(), g.private(seat), g.legal_actions());
    let order = reading_order(model, &view).expect("a card is not a king call");
    let fresh = open.orders[seat.index()] != Some(order);
    open.orders[seat.index()] = Some(order);
    Some(Question {
        seat,
        order,
        fresh,
        seen: observation(model, &view, order),
    })
}

fn bytes<T: Copy, const N: usize>(items: &[T], le: impl Fn(T) -> [u8; N], out: &mut Vec<u8>) {
    items.iter().for_each(|&x| out.extend_from_slice(&le(x)));
}

/// The likeliest slots for the questions, from the other end of the pipe.
fn answers(questions: &[(usize, Question)]) -> Vec<u8> {
    let b = questions.len();
    let mut out = Vec::with_capacity(4 + b * 7000);
    out.extend_from_slice(&(b as u32).to_le_bytes());
    for (place, q) in questions {
        out.extend_from_slice(&((4 * place + q.seat.index()) as u32).to_le_bytes());
    }
    out.extend(questions.iter().map(|(_, q)| u8::from(q.fresh)));
    out.extend(questions.iter().map(|(_, q)| q.seen.n_tokens as u8));
    let parts: Vec<(Vec<u8>, Vec<u8>)> = (questions.par_iter())
        .map(|(_, q)| {
            let (mut tokens, mut state) = (Vec::new(), Vec::new());
            bytes(&q.seen.tokens, i16::to_le_bytes, &mut tokens);
            tokens.resize(2 * 128 * 5, 0);
            bytes(&q.seen.state, f32::to_le_bytes, &mut state);
            (tokens, state)
        })
        .collect();
    parts.iter().for_each(|p| out.extend_from_slice(&p.0));
    parts.iter().for_each(|p| out.extend_from_slice(&p.1));
    for (_, q) in questions {
        out.extend(q.seen.mask.iter().map(|&m| u8::from(m)));
    }
    let mut pipe = std::io::stdout().lock();
    pipe.write_all(&out)
        .and_then(|()| pipe.flush())
        .expect("the pipe");
    let mut slots = vec![0u8; b];
    std::io::stdin()
        .lock()
        .read_exact(&mut slots)
        .expect("the answer");
    slots
}

/// Finishes every card of `rows` with the network.
fn finish(model: &Model, rows: &mut [Endings], pool: usize) {
    let mut waiting: Vec<(usize, usize)> = (rows.iter().enumerate())
        .flat_map(|(i, r)| (0..r.cards.len()).map(move |j| (i, j)))
        .collect();
    waiting.reverse();
    let mut places: Vec<Option<Open>> = (0..pool).map(|_| None).collect();
    loop {
        for place in places.iter_mut().filter(|p| p.is_none()) {
            let Some(at) = waiting.pop() else { break };
            *place = Some(Open {
                at,
                ending: rows[at.0].cards[at.1].clone(),
                orders: [None; 4],
            });
        }
        let asked: Vec<Option<Question>> = (places.par_iter_mut())
            .map(|p| p.as_mut().and_then(|open| ask(model, open)))
            .collect();
        for (place, q) in places.iter_mut().zip(&asked) {
            if q.is_none()
                && let Some(done) = place.take()
            {
                rows[done.at.0].cards[done.at.1].net = done.ending.net;
            }
        }
        let questions: Vec<(usize, Question)> = (asked.into_iter().enumerate())
            .filter_map(|(i, q)| Some((i, q?)))
            .collect();
        if questions.is_empty() {
            if waiting.is_empty() {
                return;
            }
            continue;
        }
        for ((place, q), slot) in questions.iter().zip(answers(&questions)) {
            let action = Action::from_slot(usize::from(slot)).expect("an action");
            let open = places[*place].as_mut().expect("an open deal");
            (open.ending.game.apply(q.order.real_action(action))).expect("a legal card");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: value_labels MODEL OUT BASE_SEED FIRST COUNT THREADS POOL";
    assert!(args.len() == 7, "{usage}");
    let number = |i: usize| -> u64 { args[i].parse().expect(usage) };
    let model = read_model(&args[0]).expect("a model").with_home_suits();
    let net = (std::fs::read(&args[0]).expect("a model").iter())
        .fold(0xcbf2_9ce4_8422_2325, |h: u64, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    let out = PathBuf::from(&args[1]);
    std::fs::create_dir_all(&out).expect("the folder");
    rayon::ThreadPoolBuilder::new()
        .num_threads(number(5) as usize)
        .build_global()
        .expect("the threads");
    let pool = number(6) as usize;
    let end = number(3) + number(4);
    for start in (number(3)..end).step_by(PART as usize) {
        let path = out.join(format!("part-{start:07}.bin"));
        let count = PART.min(end - start);
        let head = header(pool > 0, net, number(2), start, count);
        if let Ok(old) = std::fs::read(&path) {
            let same = old.get(..HEADER) == Some(&head[..]);
            assert!(same, "{} is of another set", path.display());
            continue;
        }
        let begun = std::time::Instant::now();
        let deals: Vec<Vec<Endings>> = (start..start + count)
            .into_par_iter()
            .map(|d| rows_of(&model, number(2), d))
            .collect();
        let mut rows: Vec<Endings> = deals.into_iter().flatten().collect();
        let played = begun.elapsed().as_secs_f64();
        if pool > 0 {
            finish(&model, &mut rows, pool);
        } else {
            // Rows of about the same length side by side; back in their order
            // afterwards.
            rows.sort_by_key(|r| r.trick);
            (rows.par_chunks_mut(GROUP)).for_each(|r| open_value::finish(&model, r));
            rows.sort_by_key(|r| (r.deal, r.turn));
        }
        let mut bytes = head.to_vec();
        write(&rows, &mut bytes);
        let half = path.with_extension("tmp");
        std::fs::write(&half, &bytes).expect("the part");
        std::fs::rename(&half, &path).expect("the part's name");
        let cards: usize = rows.iter().map(|r| r.cards.len()).sum();
        let all = begun.elapsed().as_secs_f64();
        eprintln!("{start}: {cards} cards, {played:.0} s to the cards, {all:.0} s in all");
    }
    if pool == 0 {
        return;
    }
    let mut pipe = std::io::stdout().lock();
    pipe.write_all(&0u32.to_le_bytes())
        .and_then(|()| pipe.flush())
        .expect("the pipe");
}
