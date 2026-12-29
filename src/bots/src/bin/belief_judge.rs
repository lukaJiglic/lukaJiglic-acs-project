//! How good each network's guess about the hidden cards is (spec 044,
//! criteria 9 to 13 and 17). From `src\bots`:
//!
//! ```text
//! cargo run --release --bin belief_judge -- DEALS COUNT DRAWS THREADS POSITIONS OUT NAME=FILE [NAME=FILE ...]
//! ```
//!
//! `DEALS` is a folder of `belief_deals`, each `FILE` the answers of
//! `python -m tarok_train.belief predict` on its first `COUNT` deals. At
//! every card decision of an agent with two or more legal cards, outside
//! klop and berač, `DRAWS` even draws are made, the same for every network.
//! Each network is judged three times: by its shares as they are, as weights
//! on the draws for each power a, which is how the search uses it, and by
//! `DRAWS` hands drawn straight from the guess ("exact", spec 046). The
//! number is the bits saved per unseen card against the even draws, with a
//! 95% interval by deal; `pairs` holds each network minus each later one.
//! Shares are smoothed as in `guess_bits`. The true hands are read only to
//! judge.
//!
//! The groups of criterion 13 count single cards ([`groups_of`]).
//! `POSITIONS` is the fixed file with 500 decisions of each group. If it is
//! not there it is written, from the decisions of these deals; `-` leaves
//! the groups' fixed positions out.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::process::ExitCode;

use rayon::prelude::*;
use serde_json::{Value, json};
use tarok_bots::BotView;
use tarok_bots::belief_deals::{DEAL_BYTES, MAGIC, VERSION, is_agent, place_for};
use tarok_bots::guess_judge::{
    bits, brier, drawn_shares, even_draws, even_guess, exact_draws, ratio, smoothed, weights,
};
use tarok_bots::labels::deal_stream;
use tarok_bots::likely_hands::Guess;
use tarok_bots::redraw::Redrawer;
use tarok_bots::side_table::defends;
use tarok_engine::{Action, Card, Deal, Game, Phase, Rules, Seat};

const USAGE: &str =
    "usage: belief_judge DEALS COUNT DRAWS THREADS POSITIONS OUT NAME=FILE [NAME=FILE ...]";
const POWERS: [f64; 3] = [0.25, 0.5, 1.0];
/// The powers of the exact draws.
const EXACT: [f64; 4] = [0.25, 0.5, 0.67, 1.0];
/// Per network: its shares, the weights at each power, the exact draws.
const KINDS: usize = 1 + POWERS.len() + EXACT.len();
const KIND_NAMES: [&str; KINDS] = [
    "shares",
    "a = 0.25",
    "a = 0.5",
    "a = 1",
    "exact 0.25",
    "exact 0.5",
    "exact 0.67",
    "exact 1",
];
/// The kinds that are printed; the file holds all of them.
const PRINTED: [usize; 6] = [0, 2, 4, 5, 6, 7];
const GROUPS: [&str; 5] = [
    "a suit another seat led",
    "a king that stayed out",
    "the XX, the mond and the škis",
    "taroks, seen by the defence",
    "the called king",
];
/// The declarer's side, the defence, then the groups.
const SLICES: usize = 2 + GROUPS.len();
/// Fixed positions per group.
const POSITIONS: usize = 500;
/// The bytes of one answer: deal u32, decision u8, three zeros, 216 × f32.
const ANSWER: usize = 8 + 216 * 4;

/// One deal of the file.
struct Played {
    index: u32,
    seed: u64,
    dealer: Seat,
    negative: bool,
    agent: [bool; 4],
    places: [u8; 54],
    actions: Vec<Action>,
}

fn read_deals(folder: &str, count: usize) -> Vec<Played> {
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .expect("the folder of deals")
        .map(|e| e.expect("a file").path())
        .filter(|p| p.extension().is_some_and(|e| e == "bin"))
        .collect();
    paths.sort();
    let mut deals = Vec::new();
    for path in paths {
        if deals.len() >= count {
            break;
        }
        let data = std::fs::read(&path).expect("a part");
        assert!(data[..4] == *MAGIC && data[4..8] == VERSION.to_le_bytes());
        for r in data[12..].chunks_exact(DEAL_BYTES) {
            deals.push(Played {
                index: u32::from_le_bytes(r[..4].try_into().expect("four bytes")),
                seed: u64::from_le_bytes(r[4..12].try_into().expect("eight bytes")),
                dealer: Seat::new(r[12]).expect("a seat"),
                negative: r[14] != 0,
                agent: std::array::from_fn(|s| is_agent(r[16 + s])),
                places: r[20..74].try_into().expect("54 places"),
                actions: r[74..74 + usize::from(r[13])]
                    .iter()
                    .map(|&s| Action::from_slot(usize::from(s)).expect("an action"))
                    .collect(),
            });
        }
    }
    assert!(deals.len() >= count, "{} deals in {folder}", deals.len());
    deals.truncate(count);
    deals
}

/// The answers of one network by (deal, decision).
struct Answers {
    data: Vec<u8>,
    at: HashMap<(u32, u8), usize>,
}

impl Answers {
    fn read(path: &str) -> Answers {
        let data = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(
            data[..4] == *b"S44P" && (data.len() - 4).is_multiple_of(ANSWER),
            "{path}"
        );
        let at = (4..data.len())
            .step_by(ANSWER)
            .map(|o| {
                let deal = u32::from_le_bytes(data[o..o + 4].try_into().expect("four bytes"));
                ((deal, data[o + 4]), o + 8)
            })
            .collect();
        Answers { data, at }
    }

    fn rows(&self, deal: u32, decision: u8) -> Vec<f32> {
        let o = self.at[&(deal, decision)];
        self.data[o..o + 216 * 4]
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().expect("four bytes")))
            .collect()
    }
}

/// The groups of criterion 13 an unseen card belongs to, for this view.
fn groups_of(view: &BotView<'_>, card: Card) -> [bool; 5] {
    let public = view.public();
    let suit = card.suit();
    let tricks = public.tricks();
    let mut led: Vec<(Seat, Card)> = tricks.iter().map(|t| (t.leader, t.cards[0])).collect();
    let finished = led.len();
    if let (Some(leader), Some(&first)) = (public.leader(), public.current_trick().first()) {
        led.push((leader, first));
    }
    let king = suit.is_some() && (card.index() - 22) % 8 == 7;
    let of_suit = |c: Card| suit.is_some() && c.suit() == suit;
    [
        led.iter().any(|&(s, c)| s != view.seat() && of_suit(c)),
        king && led[..finished].iter().any(|&(_, c)| of_suit(c)),
        (19..22).contains(&card.index()),
        card.is_tarok() && defends(view),
        public.called_king() == Some(card),
    ]
}

/// Sums over the unseen cards of some decisions.
#[derive(Clone)]
struct Sums {
    cards: f64,
    /// Bits of the even draws; Brier score of an even guess.
    even: f64,
    even_brier: f64,
    /// By network and kind.
    bits: Vec<[f64; KINDS]>,
    brier: Vec<[f64; KINDS]>,
}

impl Sums {
    fn new(nets: usize) -> Sums {
        Sums {
            cards: 0.0,
            even: 0.0,
            even_brier: 0.0,
            bits: vec![[0.0; KINDS]; nets],
            brier: vec![[0.0; KINDS]; nets],
        }
    }

    fn add(&mut self, x: &Sums) {
        self.cards += x.cards;
        self.even += x.even;
        self.even_brier += x.even_brier;
        for (a, b) in [(&mut self.bits, &x.bits), (&mut self.brier, &x.brier)] {
            for (a, b) in a.iter_mut().flatten().zip(b.iter().flatten()) {
                *a += b;
            }
        }
    }
}

/// Calls `see` at every decision that counts.
fn walk(deal: &Played, mut see: impl FnMut(u8, &BotView<'_>)) {
    if deal.negative {
        return;
    }
    let cards = Deal::from_seed(deal.seed);
    let mut game = Game::with_rules(&cards, deal.dealer, [0; 4], Rules::DEFAULT);
    for (k, &action) in deal.actions.iter().enumerate() {
        let seat = game.to_act().expect("a seat to act");
        if game.phase() == Phase::Play && deal.agent[seat.index()] {
            let view = BotView::new(game.public(), game.private(seat), game.legal_actions());
            if view.legal().len() > 1 {
                see(k as u8, &view);
            }
        }
        game.apply(action).expect("a legal action");
    }
}

/// One decision: by slice.
fn judge(deal: &Played, k: u8, view: &BotView<'_>, nets: &[Answers], draws: usize) -> Vec<Sums> {
    let mut out = vec![Sums::new(nets.len()); SLICES];
    let mut redrawer = Redrawer::from_view(view.public(), view.own());
    let guesses: Vec<Guess> = nets
        .iter()
        .map(|n| Guess::from_rows(&n.rows(deal.index, k), view, |c| redrawer.places(c)))
        .collect();
    let hands = even_draws(&mut redrawer, view, draws);
    if hands.is_empty() {
        return out;
    }
    let flat = vec![1.0 / hands.len() as f64; hands.len()];
    let by_power: Vec<_> = guesses
        .iter()
        .map(|g| POWERS.map(|a| weights(g, &hands, a)))
        .collect();
    let by_exact: Vec<_> = guesses
        .iter()
        .map(|g| EXACT.map(|a| exact_draws(&redrawer, view, g, a, draws)))
        .collect();
    let side = usize::from(defends(view));
    for card in guesses[0].unseen() {
        let is = place_for(&deal.places, view.seat(), card);
        let even = drawn_shares(&guesses[0], &hands, &flat, card);
        let mut one = Sums::new(nets.len());
        one.cards = 1.0;
        one.even = bits(&even, is);
        one.even_brier = brier(&even_guess(&guesses[0], card), is);
        for (n, g) in guesses.iter().enumerate() {
            for kind in 0..KINDS {
                let shares = match kind {
                    0 => std::array::from_fn(|p| g.share(card, p)),
                    k if k <= POWERS.len() => {
                        smoothed(drawn_shares(g, &hands, &by_power[n][k - 1], card), &even)
                    }
                    k => {
                        let hands = &by_exact[n][k - 1 - POWERS.len()];
                        let flat = vec![1.0 / hands.len() as f64; hands.len()];
                        smoothed(drawn_shares(g, hands, &flat, card), &even)
                    }
                };
                one.bits[n][kind] = bits(&shares, is);
                one.brier[n][kind] = brier(&shares, is);
            }
        }
        out[side].add(&one);
        for (g, there) in groups_of(view, card).into_iter().enumerate() {
            if there {
                out[2 + g].add(&one);
            }
        }
    }
    out
}

/// The fixed positions: read, or chosen by a hash of (deal, decision).
fn positions(path: &str, deals: &[Played]) -> Vec<HashSet<(u32, u8)>> {
    if path == "-" {
        return vec![HashSet::new(); GROUPS.len()];
    }
    if !Path::new(path).exists() {
        let mut all: Vec<BTreeMap<u64, (u32, u8)>> = vec![BTreeMap::new(); GROUPS.len()];
        for deal in deals {
            walk(deal, |k, view| {
                let known =
                    tarok_engine::encode::inference::knowledge_views(view.public(), view.own());
                let mut there = [false; 5];
                for card in known.unseen {
                    for (a, b) in there.iter_mut().zip(groups_of(view, card)) {
                        *a |= b;
                    }
                }
                let name = u64::from(deal.index) << 8 | u64::from(k);
                // A mixing of 64 bits, one to one, so no two positions meet.
                let order = deal_stream(0, name);
                for (g, _) in there.iter().enumerate().filter(|(_, t)| **t) {
                    all[g].insert(order, (deal.index, k));
                }
            });
        }
        let named: serde_json::Map<String, Value> = GROUPS
            .iter()
            .zip(&all)
            .map(|(name, group)| {
                assert!(
                    group.len() >= POSITIONS,
                    "{name}: only {} positions",
                    group.len()
                );
                let mut first: Vec<_> = group.values().take(POSITIONS).collect();
                first.sort();
                (name.to_string(), json!(first))
            })
            .chain([("first seed".to_string(), json!(deals[0].seed))])
            .collect();
        std::fs::write(path, format!("{}\n", Value::Object(named))).expect("the positions");
    }
    let text = std::fs::read_to_string(path).expect("the positions");
    let mut file: HashMap<String, Value> = serde_json::from_str(&text).expect("positions");
    assert_eq!(
        file["first seed"],
        json!(deals[0].seed),
        "{path}: positions of other deals"
    );
    GROUPS
        .iter()
        .map(|g| {
            let group: Vec<(u32, u8)> =
                serde_json::from_value(file.remove(*g).expect("a group")).expect("positions");
            assert!(
                group.iter().all(|p| (p.0 as usize) < deals.len()),
                "{path}: too few deals"
            );
            group.into_iter().collect()
        })
        .collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 7 {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let number = |i: usize| -> usize { args[i].parse().expect(USAGE) };
    let (count, draws, threads) = (number(1), number(2), number(3));
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()
        .expect("the thread pool");
    let started = std::time::Instant::now();
    let deals = read_deals(&args[0], count);
    let (names, files): (Vec<&str>, Vec<&str>) = args[6..]
        .iter()
        .map(|a| a.split_once('=').expect(USAGE))
        .unzip();
    let nets: Vec<Answers> = files.iter().map(|f| Answers::read(f)).collect();
    let fixed = positions(&args[4], &deals);
    // By deal: every slice, and the groups on the fixed positions.
    let rows: Vec<Vec<Sums>> = deals
        .par_iter()
        .map(|deal| {
            let mut out = vec![Sums::new(nets.len()); SLICES + GROUPS.len()];
            walk(deal, |k, view| {
                let one = judge(deal, k, view, &nets, draws);
                for (g, there) in fixed.iter().enumerate() {
                    if there.contains(&(deal.index, k)) {
                        out[SLICES + g].add(&one[2 + g]);
                    }
                }
                for (a, b) in out.iter_mut().zip(&one) {
                    a.add(b);
                }
            });
            out
        })
        .collect();
    let agents = |d: usize| deals[d].agent == [true; 4];
    let mut lines: Vec<(String, Vec<Sums>)> = Vec::new();
    let mut line = |name: String, slices: &[usize], keep: &dyn Fn(usize) -> bool| {
        let rows = (0..rows.len()).filter(|&d| keep(d)).map(|d| {
            let mut sum = Sums::new(nets.len());
            slices.iter().for_each(|&s| sum.add(&rows[d][s]));
            sum
        });
        let rows: Vec<Sums> = rows.filter(|s| s.cards > 0.0).collect();
        if rows.len() > 1 {
            lines.push((name, rows));
        }
    };
    line("all".into(), &[0, 1], &|_| true);
    line("four agents".into(), &[0, 1], &agents);
    line("with other players".into(), &[0, 1], &|d| !agents(d));
    line("declarer's side".into(), &[0], &|_| true);
    line("defence".into(), &[1], &|_| true);
    for (g, name) in GROUPS.iter().enumerate() {
        line(name.to_string(), &[2 + g], &|_| true);
        line(format!("{name}, at {POSITIONS}"), &[SLICES + g], &|_| true);
    }
    let show = |v: &Value| {
        let [m, l, h] = ["mean", "low", "high"].map(|k| v[k].as_f64().unwrap_or(f64::NAN));
        format!("{m:+.4} ({l:+.4} to {h:+.4})")
    };
    let mut out = Vec::new();
    for (name, rows) in &lines {
        let cards: f64 = rows.iter().map(|r| r.cards).sum();
        println!("{name}: {} deals, {cards} unseen cards", rows.len());
        let (mut results, mut pairs) = (Vec::new(), Vec::new());
        for (n, net) in names.iter().enumerate() {
            for (k, kind) in KIND_NAMES.iter().enumerate() {
                let saved: Vec<_> = rows
                    .iter()
                    .map(|r| (r.even - r.bits[n][k], r.cards))
                    .collect();
                let saved = ratio(&saved);
                let sum = |f: &dyn Fn(&Sums) -> f64| rows.iter().map(f).sum::<f64>();
                let gain = 1.0 - sum(&|r| r.brier[n][k]) / sum(&|r| r.even_brier);
                if PRINTED.contains(&k) {
                    println!(
                        "  {net:<10} {kind:<9} {}, Brier against an even guess {:+.1}%",
                        show(&saved),
                        100.0 * gain
                    );
                }
                results.push(
                    json!({"network": net, "kind": kind, "bits_saved": saved, "brier_gain": gain}),
                );
                for (m, other) in names.iter().enumerate().skip(n + 1) {
                    let more: Vec<_> = rows
                        .iter()
                        .map(|r| (r.bits[m][k] - r.bits[n][k], r.cards))
                        .collect();
                    pairs.push(json!({"first": net, "second": other, "kind": kind, "first_saves_more": ratio(&more)}));
                }
            }
        }
        let printed = |p: &&Value| PRINTED.iter().any(|&k| p["kind"] == KIND_NAMES[k]);
        for p in pairs.iter().filter(printed) {
            println!(
                "  {} minus {}, {}: {}",
                p["first"].as_str().unwrap_or(""),
                p["second"].as_str().unwrap_or(""),
                p["kind"].as_str().unwrap_or(""),
                show(&p["first_saves_more"])
            );
        }
        out.push(json!({"line": name, "deals": rows.len(), "cards": cards, "results": results, "pairs": pairs}));
    }
    let file = json!({
        "deals": args[0], "count": count, "draws": draws, "networks": args[6..],
        "seconds": started.elapsed().as_secs_f64(), "lines": out,
        "note": "bits saved per unseen card against the even draws; intervals by deal",
    });
    std::fs::write(&args[5], serde_json::to_string_pretty(&file).expect("json"))
        .expect("the out file");
    ExitCode::SUCCESS
}
