//! The duplicate arena (spec 011, "How a tournament runs"). The arena is
//! the referee: it holds the game, builds each bot's view, checks every
//! action against the legal set and applies it.
//!
//! Deal d of an arena with seed S is the first deal at table d of a
//! `VecEnv` with base seed S, with zero radelci (open point C). It is
//! played in eight seatings: A alone in seat k (seatings 0 to 3), B alone
//! in seat k (seatings 4 to 7). Per deal a_d is A's mean reward alone, b_d
//! B's; h_d = (a_d - b_d) / 2 decides (D158), s_d = (a_d + b_d) / 2 is the
//! lone-seat effect.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use rayon::prelude::*;
use serde_json::{Map, Value, json};
use tarok_engine::encode::rewards;
use tarok_engine::net::weights;
use tarok_engine::record::Record;
use tarok_engine::vecenv::{deal_seed, first_dealer};
use tarok_engine::{
    CardSet, Contract, Deal, EventKind, Game, Phase, Rules, Seat, VERSION as ENGINE_VERSION,
};

use crate::finisher;
use crate::light;
use crate::random::{Key, Letter};
use crate::view::{Bot, BotView};
use crate::{BotKind, Model, VERSION};

/// The seatings of D25.
pub const SEATINGS: usize = 8;

/// The first deals of each seating that are exported as game records.
pub const RECORDED_DEALS: u64 = 10;

/// Makes a fresh bot for one seat of one game.
pub trait Maker: Sync {
    fn name(&self) -> String;
    fn make(&self, key: Key) -> Box<dyn Bot>;
}

impl Maker for BotKind {
    fn name(&self) -> String {
        BotKind::name(*self).to_string()
    }

    fn make(&self, key: Key) -> Box<dyn Bot> {
        BotKind::make(*self, key)
    }
}

/// Which bot sits in each seat: seatings 0 to 3 put A in seat k and B in
/// the others, seatings 4 to 7 put B in seat k - 4 and A in the others.
pub fn letters(seating: usize) -> [Letter; 4] {
    assert!(seating < SEATINGS, "seating {seating}");
    let (alone, rest) = if seating < 4 {
        (Letter::A, Letter::B)
    } else {
        (Letter::B, Letter::A)
    };
    let mut out = [rest; 4];
    out[seating % 4] = alone;
    out
}

/// The model of `FILE`, or of `FILE+BELIEF` with a belief network that says
/// where the search's draws put the hidden cards (spec 044, part 2). A
/// further `+FILE` is a network that ends the drawn deals; the files say
/// themselves which they are.
pub fn read_model(files: &str) -> Result<Model, String> {
    let read = |path: &str| fs::read(path).map_err(|e| format!("{path}: {e}"));
    let (path, more) = files.split_once('+').unwrap_or((files, ""));
    let mut model = Model::from_bytes(&read(path)?).map_err(|e| format!("{path}: {e}"))?;
    for extra in more.split('+').filter(|p| !p.is_empty()) {
        let bytes = read(extra)?;
        let metadata = weights::parse(&bytes)
            .map_err(|e| format!("{extra}: {e}"))?
            .metadata;
        model = match metadata.get("format").map(String::as_str) {
            Some(finisher::FORMAT) => model.with_finisher(&bytes),
            Some(light::FORMAT) => model.with_light(&bytes),
            _ => model.with_belief(&bytes),
        }
        .map_err(|e| format!("{extra}: {e}"))?;
    }
    Ok(model)
}

/// Deal d of an arena with seed S: its seed, its cards and its dealer, as
/// the first deal at table d of a `VecEnv` with base seed S.
pub fn deal_of(seed: u64, d: u64) -> (u64, Deal, Seat) {
    let s = deal_seed(seed, d, 0, 0);
    (s, Deal::from_seed(s), first_dealer(d, 0))
}

/// The rules of a command line's `--rules`: a preset name (`default`,
/// `pagat`, `majority`, `taroknet`) or the text form `S14=b,S25=b,...`
/// (spec 036, criterion 19).
pub fn rules_arg(text: &str) -> Result<Rules, String> {
    Rules::preset(text.trim())
        .map(Ok)
        .unwrap_or_else(|| Rules::parse(text).map_err(|e| e.to_string()))
}

/// The rules as the files name them: the preset's name (`custom` for
/// another set) and the text form.
pub fn rules_json(rules: Rules) -> Value {
    json!({"preset": rules.preset_name(), "text": rules.to_string()})
}

/// A bot's action outside the legal set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArenaError {
    pub deal: u64,
    pub seating: usize,
    pub seat: Seat,
    pub bot: String,
    pub slot: usize,
}

impl fmt::Display for ArenaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "illegal action: deal {}, seating {}, seat {}, bot {}, slot {}",
            self.deal,
            self.seating,
            self.seat.index(),
            self.bot,
            self.slot
        )
    }
}

impl std::error::Error for ArenaError {}

/// One game played to its end.
#[derive(Debug)]
pub struct Played {
    pub game: Game,
    /// The four hands at the start.
    pub hands: [CardSet; 4],
    pub rewards: [f32; 4],
    pub entries: [i32; 4],
    /// Per decision: the letter of the bot and the line it named.
    pub lines: Vec<(Letter, Option<u8>)>,
}

/// Plays deal d of an arena with seed `seed` in one seating, under the
/// Default.
pub fn play_seating(
    seed: u64,
    d: u64,
    seating: usize,
    makers: [&dyn Maker; 2],
) -> Result<Played, ArenaError> {
    play_seating_under(seed, d, seating, makers, Rules::DEFAULT)
}

/// [`play_seating`] under `rules` (spec 036, criterion 19). The cards and
/// the dealer do not depend on the rules.
pub fn play_seating_under(
    seed: u64,
    d: u64,
    seating: usize,
    makers: [&dyn Maker; 2],
    rules: Rules,
) -> Result<Played, ArenaError> {
    let (_, deal, dealer) = deal_of(seed, d);
    let seats = letters(seating);
    let mut game = Game::with_rules(&deal, dealer, [0; 4], rules);
    let hands = game.full().hands();
    let mut bots: Vec<Box<dyn Bot>> = Seat::ALL
        .iter()
        .map(|&seat| {
            let letter = seats[seat.index()];
            makers[letter.index()].make(Key {
                seed,
                deal: d,
                seat: seat.index() as u8,
                letter,
            })
        })
        .collect();
    let mut lines = Vec::new();
    while game.phase() != Phase::Over {
        let seat = game.to_act().expect("a seat to act before the end");
        let legal = game.legal_actions();
        let view = BotView::new(game.public(), game.private(seat), legal);
        let choice = bots[seat.index()].act(&view);
        let letter = seats[seat.index()];
        if !legal.contains(choice.action) || game.apply(choice.action).is_err() {
            return Err(ArenaError {
                deal: d,
                seating,
                seat,
                bot: makers[letter.index()].name(),
                slot: choice.action.slot(),
            });
        }
        lines.push((letter, choice.line));
    }
    let score = game.score().expect("a finished game has a score");
    let r = rewards(&score);
    Ok(Played {
        hands,
        rewards: r.paper_reward,
        entries: score.entries(),
        lines,
        game,
    })
}

/// One seating of one deal, as kept in the files.
#[derive(Clone, Debug)]
pub struct SeatingResult {
    pub letters: [Letter; 4],
    pub hands: [CardSet; 4],
    pub contract: Contract,
    pub declarer: Option<Seat>,
    pub declarer_won: Option<bool>,
    pub rewards: [f32; 4],
    pub entries: [i32; 4],
    /// Announcements and kontras said by each seat.
    pub announcements: [u32; 4],
    pub kontras: [u32; 4],
}

/// The slots of the decision count by line: index 0 for no line, then
/// rule-v0's lines 1 to 40 (lines 35 to 40: spec 037).
pub const LINES: usize = 41;

/// One deal in its eight seatings.
#[derive(Clone, Debug)]
pub struct DealResult {
    pub deal: u64,
    pub deal_seed: u64,
    pub dealer: Seat,
    pub seatings: Vec<SeatingResult>,
    /// Decisions by the line named, per letter (index 0 = no line).
    pub lines: [[u64; LINES]; 2],
    /// The game records of the first deals, one per seating.
    pub records: Vec<Record>,
}

/// Plays one deal in the eight seatings, under the Default.
pub fn play_deal(seed: u64, d: u64, makers: [&dyn Maker; 2]) -> Result<DealResult, ArenaError> {
    play_deal_under(seed, d, makers, Rules::DEFAULT)
}

/// [`play_deal`] under `rules`.
pub fn play_deal_under(
    seed: u64,
    d: u64,
    makers: [&dyn Maker; 2],
    rules: Rules,
) -> Result<DealResult, ArenaError> {
    let (s, _, dealer) = deal_of(seed, d);
    let mut seatings = Vec::with_capacity(SEATINGS);
    let mut lines = [[0u64; LINES]; 2];
    let mut records = Vec::new();
    for seating in 0..SEATINGS {
        let played = play_seating_under(seed, d, seating, makers, rules)?;
        for &(letter, line) in &played.lines {
            lines[letter.index()][usize::from(line.unwrap_or(0))] += 1;
        }
        let mut announcements = [0u32; 4];
        let mut kontras = [0u32; 4];
        for event in played.game.public().events() {
            if let Some(seat) = event.seat {
                match event.kind {
                    EventKind::Announce(_) => announcements[seat.index()] += 1,
                    EventKind::Kontra(_) => kontras[seat.index()] += 1,
                    _ => {}
                }
            }
        }
        let score = played.game.score().expect("over");
        let public = played.game.public();
        let contract = public.contract().expect("a contract at the end");
        let declarer = public.declarer();
        if d < RECORDED_DEALS {
            records.push(Record::of_game(s, &played.game).expect("a record of a finished game"));
        }
        seatings.push(SeatingResult {
            letters: letters(seating),
            hands: played.hands,
            contract,
            declarer,
            declarer_won: declarer.map(|_| score.declarer_won()),
            rewards: played.rewards,
            entries: played.entries,
            announcements,
            kontras,
        });
    }
    Ok(DealResult {
        deal: d,
        deal_seed: s,
        dealer,
        seatings,
        lines,
        records,
    })
}

/// A whole tournament.
pub struct Tournament {
    pub a: String,
    pub b: String,
    pub seed: u64,
    pub threads: usize,
    pub seconds: f64,
    pub deals: Vec<DealResult>,
    /// The rules every game was played under.
    pub rules: Rules,
}

/// Plays `deals` deals in the eight seatings on `threads` threads, under
/// the Default. The result does not depend on the number of threads. If
/// bots act illegally in several deals, which of those errors comes back
/// may depend on it.
pub fn run(
    a: &dyn Maker,
    b: &dyn Maker,
    seed: u64,
    deals: u64,
    threads: usize,
) -> Result<Tournament, ArenaError> {
    run_under(a, b, seed, deals, threads, Rules::DEFAULT)
}

/// [`run`] under `rules` (spec 036, criterion 19).
pub fn run_under(
    a: &dyn Maker,
    b: &dyn Maker,
    seed: u64,
    deals: u64,
    threads: usize,
    rules: Rules,
) -> Result<Tournament, ArenaError> {
    let start = Instant::now();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads.max(1))
        .build()
        .expect("a thread pool");
    let makers: [&dyn Maker; 2] = [a, b];
    let results: Result<Vec<DealResult>, ArenaError> = pool.install(|| {
        (0..deals)
            .into_par_iter()
            .map(|d| play_deal_under(seed, d, makers, rules))
            .collect()
    });
    Ok(Tournament {
        a: a.name(),
        b: b.name(),
        seed,
        threads: threads.max(1),
        seconds: start.elapsed().as_secs_f64(),
        deals: results?,
        rules,
    })
}

// ----------------------------------------------------------- statistics

/// A mean with its 95% interval: mean ± 1.96 standard errors, the standard
/// deviation with n - 1 (as `evaluate.interval`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub mean: f64,
    pub low: f64,
    pub high: f64,
    pub sd: f64,
}

pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

pub fn sd(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return f64::NAN;
    }
    let m = mean(values);
    let ss: f64 = values.iter().map(|v| (v - m) * (v - m)).sum();
    (ss / (values.len() - 1) as f64).sqrt()
}

pub fn interval(values: &[f64]) -> Interval {
    let m = mean(values);
    let s = sd(values);
    let se = s / (values.len() as f64).sqrt();
    Interval {
        mean: m,
        low: m - 1.96 * se,
        high: m + 1.96 * se,
        sd: s,
    }
}

pub fn correlation(x: &[f64], y: &[f64]) -> f64 {
    let (mx, my) = (mean(x), mean(y));
    let cov: f64 = x
        .iter()
        .zip(y)
        .map(|(a, b)| (a - mx) * (b - my))
        .sum::<f64>();
    let vx: f64 = x.iter().map(|a| (a - mx) * (a - mx)).sum();
    let vy: f64 = y.iter().map(|b| (b - my) * (b - my)).sum();
    cov / (vx * vy).sqrt()
}

/// The statistics of criterion 17.
#[derive(Clone, Debug, PartialEq)]
pub struct Statistics {
    pub a: Interval,
    pub b: Interval,
    pub h: Interval,
    pub s: Interval,
    pub correlation: f64,
    pub t: f64,
    pub words: &'static str,
}

/// The statistics of the per-deal values a_d and b_d.
pub fn statistics(a: &[f64], b: &[f64]) -> Statistics {
    assert_eq!(a.len(), b.len());
    let h: Vec<f64> = a.iter().zip(b).map(|(x, y)| (x - y) / 2.0).collect();
    let s: Vec<f64> = a.iter().zip(b).map(|(x, y)| (x + y) / 2.0).collect();
    let hi = interval(&h);
    let t = hi.mean / (hi.sd / (h.len() as f64).sqrt());
    let words = if hi.low > 0.0 {
        "A is ahead of B"
    } else if hi.high < 0.0 {
        "A is behind B"
    } else {
        "no difference shown"
    };
    Statistics {
        a: interval(a),
        b: interval(b),
        h: hi,
        s: interval(&s),
        correlation: correlation(a, b),
        t,
        words,
    }
}

/// n = (1.96 σ / d)², rounded up.
pub fn deals_needed(sigma: f64, half_width: f64) -> f64 {
    ((1.96 * sigma / half_width).powi(2)).ceil()
}

fn interval_json(i: Interval) -> Value {
    json!({"mean": i.mean, "low": i.low, "high": i.high, "sd": i.sd})
}

/// What `write` produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    pub records_exported: u64,
    pub records_replayed_equal: u64,
}

fn path_with(out: &Path, suffix: &str) -> PathBuf {
    let mut text = out.as_os_str().to_owned();
    text.push(suffix);
    PathBuf::from(text)
}

impl Tournament {
    /// a_d and b_d, by deal.
    pub fn per_deal(&self) -> (Vec<f64>, Vec<f64>) {
        let mut a = Vec::with_capacity(self.deals.len());
        let mut b = Vec::with_capacity(self.deals.len());
        for deal in &self.deals {
            let alone = |range: std::ops::Range<usize>| {
                range
                    .map(|k| f64::from(deal.seatings[k].rewards[k % 4]))
                    .sum::<f64>()
                    / 4.0
            };
            a.push(alone(0..4));
            b.push(alone(4..8));
        }
        (a, b)
    }

    pub fn statistics(&self) -> Statistics {
        let (a, b) = self.per_deal();
        statistics(&a, &b)
    }

    fn games(&self) -> impl Iterator<Item = &SeatingResult> {
        self.deals.iter().flat_map(|d| d.seatings.iter())
    }

    /// Criterion 26: per letter, the share of games it is the declarer in
    /// each contract, its win rate there, the klop rate, and announcements
    /// and kontras per game; the decisions by line.
    fn behaviour(&self) -> Value {
        let games = self.games().count() as f64;
        let klop = self
            .games()
            .filter(|g| g.contract == Contract::Klop)
            .count() as f64;
        let mut out = Map::new();
        for letter in [Letter::A, Letter::B] {
            let mut contracts = Map::new();
            for contract in Contract::ALL {
                let declared: Vec<&SeatingResult> = self
                    .games()
                    .filter(|g| g.contract == contract)
                    .filter(|g| g.declarer.is_some_and(|s| g.letters[s.index()] == letter))
                    .collect();
                if declared.is_empty() {
                    continue;
                }
                let won = declared
                    .iter()
                    .filter(|g| g.declarer_won == Some(true))
                    .count();
                contracts.insert(
                    contract.to_string(),
                    json!({
                        "games": declared.len(),
                        "declarer_share": declared.len() as f64 / games,
                        "win_rate": won as f64 / declared.len() as f64,
                    }),
                );
            }
            let said = |f: fn(&SeatingResult) -> [u32; 4]| {
                self.games()
                    .map(|g| {
                        (0..4)
                            .filter(|&s| g.letters[s] == letter)
                            .map(|s| f64::from(f(g)[s]))
                            .sum::<f64>()
                    })
                    .sum::<f64>()
                    / games
            };
            let mut lines = Map::new();
            let mut by_line = [0u64; LINES];
            for deal in &self.deals {
                for (n, count) in deal.lines[letter.index()].iter().enumerate() {
                    by_line[n] += count;
                }
            }
            for (n, &count) in by_line.iter().enumerate().skip(1) {
                if count > 0 {
                    lines.insert(n.to_string(), json!(count));
                }
            }
            out.insert(
                letter.name().to_string(),
                json!({
                    "bot": if letter == Letter::A { &self.a } else { &self.b },
                    "contracts_as_declarer": contracts,
                    "announcements_per_game": said(|g| g.announcements),
                    "kontras_per_game": said(|g| g.kontras),
                    "decisions_by_line": lines,
                }),
            );
        }
        out.insert("klop_rate".into(), json!(klop / games));
        Value::Object(out)
    }

    /// Criterion 25: the spread per deal, in reward and in points.
    fn spread(&self) -> Value {
        let (a, b) = self.per_deal();
        let h: Vec<f64> = a.iter().zip(&b).map(|(x, y)| (x - y) / 2.0).collect();
        // One seat's reward per game, per bot and table kind ("alone": the
        // bot alone against three of the other; "three": one of three).
        let mut seat = Map::new();
        let mut sigma_seat: Vec<(String, f64)> = Vec::new();
        for letter in [Letter::A, Letter::B] {
            for (kind, alone) in [("alone", true), ("three", false)] {
                let values: Vec<f64> = self
                    .deals
                    .iter()
                    .flat_map(|d| d.seatings.iter().enumerate())
                    .flat_map(|(k, g)| {
                        let lone = k % 4;
                        let lone_letter = g.letters[lone];
                        (0..4)
                            .filter(move |&s| {
                                g.letters[s] == letter
                                    && ((s == lone && lone_letter == letter) == alone)
                            })
                            .map(move |s| f64::from(g.rewards[s]))
                    })
                    .collect();
                if values.len() < 2 {
                    continue;
                }
                let s = sd(&values);
                let name = format!("{}_{}", letter.name(), kind);
                seat.insert(
                    name.clone(),
                    json!({"reward": s, "points": 50.0 * s, "n": values.len()}),
                );
                sigma_seat.push((name, s));
            }
        }
        // Per contract over all games: the share of games and the spread of
        // the declarer's reward.
        let games = self.games().count() as f64;
        let mut per_contract = Map::new();
        for contract in Contract::ALL {
            let of: Vec<&SeatingResult> = self.games().filter(|g| g.contract == contract).collect();
            if of.is_empty() {
                continue;
            }
            let rewards: Vec<f64> = of
                .iter()
                .filter_map(|g| g.declarer.map(|s| f64::from(g.rewards[s.index()])))
                .collect();
            let spread = if rewards.len() >= 2 {
                sd(&rewards)
            } else {
                f64::NAN
            };
            per_contract.insert(
                contract.to_string(),
                json!({
                    "share": of.len() as f64 / games,
                    "declarer_reward_sd": if spread.is_nan() { Value::Null } else { json!(spread) },
                    "declarer_points_sd": if spread.is_nan() { Value::Null } else { json!(50.0 * spread) },
                }),
            );
        }
        let (sa, sb, sh) = (sd(&a), sd(&b), sd(&h));
        let mut needed = Map::new();
        for d in [0.02, 0.05, 0.1] {
            let mut row = Map::new();
            for (name, sigma) in &sigma_seat {
                row.insert(format!("one_seat_{name}"), json!(deals_needed(*sigma, d)));
            }
            row.insert("one_direction_a".into(), json!(deals_needed(sa, d)));
            row.insert("one_direction_b".into(), json!(deals_needed(sb, d)));
            row.insert("h".into(), json!(deals_needed(sh, d)));
            needed.insert(format!("{d}"), Value::Object(row));
        }
        json!({
            "seat_reward_sd": seat,
            "sd_a": sa, "sd_b": sb, "sd_h": sh,
            "sd_a_points": 50.0 * sa, "sd_b_points": 50.0 * sb, "sd_h_points": 50.0 * sh,
            "correlation_a_b": correlation(&a, &b),
            "per_contract": per_contract,
            "deals_needed_for_half_width": needed,
        })
    }

    /// The summary file's content.
    pub fn summary(&self, written: Written) -> Value {
        let st = self.statistics();
        let games = (self.deals.len() * SEATINGS) as f64;
        json!({
            "seed": self.seed,
            "deals": self.deals.len(),
            "seatings": SEATINGS,
            "a": self.a,
            "b": self.b,
            "bots_version": VERSION,
            "engine_version": ENGINE_VERSION,
            "rules": rules_json(self.rules),
            "threads": self.threads,
            "seconds": self.seconds,
            "games_per_second": games / self.seconds.max(1e-9),
            "unit": "reward on paper: (own entry - mean of the other three) / 50",
            "statistics": {
                "a": interval_json(st.a),
                "b": interval_json(st.b),
                "h": interval_json(st.h),
                "s": interval_json(st.s),
                "correlation": st.correlation,
                "t": st.t,
            },
            "words": st.words,
            "behaviour": self.behaviour(),
            "spread": self.spread(),
            "records_exported": written.records_exported,
            "records_replayed_equal": written.records_replayed_equal,
        })
    }

    /// The deals file's content: one row per deal.
    pub fn deals_json(&self) -> Value {
        let rows: Vec<Value> = self
            .deals
            .iter()
            .map(|d| {
                let seatings: Vec<Value> = d
                    .seatings
                    .iter()
                    .map(|g| {
                        json!({
                            "contract": g.contract.to_string(),
                            "declarer": g.declarer.map(|s| s.index()),
                            "rewards": g.rewards,
                            "entries": g.entries,
                        })
                    })
                    .collect();
                json!({
                    "d": d.deal,
                    "deal_seed": d.deal_seed.to_string(),
                    "dealer": d.dealer.index(),
                    "seatings": seatings,
                })
            })
            .collect();
        json!({"seed": self.seed, "a": self.a, "b": self.b, "rules": rules_json(self.rules), "deals": rows})
    }

    /// Writes `<out>.json`, `<out>-deals.json` and the records into
    /// `<out>-records/`. An existing file is refused unless `overwrite`.
    pub fn write(&self, out: &Path, overwrite: bool) -> io::Result<Written> {
        let summary_path = path_with(out, ".json");
        let deals_path = path_with(out, "-deals.json");
        let records_dir = path_with(out, "-records");
        if !overwrite {
            for path in [&summary_path, &deals_path, &records_dir] {
                if path.exists() {
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        format!("{} exists; pass --overwrite", path.display()),
                    ));
                }
            }
        }
        if let Some(parent) = summary_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        // On overwrite the old records go, so no file of an older run stays.
        if records_dir.exists() {
            fs::remove_dir_all(&records_dir)?;
        }
        fs::create_dir_all(&records_dir)?;
        let mut written = Written {
            records_exported: 0,
            records_replayed_equal: 0,
        };
        for deal in &self.deals {
            for (seating, record) in deal.records.iter().enumerate() {
                let path =
                    records_dir.join(format!("deal-{:04}-seating-{seating}.json", deal.deal));
                fs::write(&path, record.to_json_pretty())?;
                written.records_exported += 1;
                let back = Record::from_json(&fs::read_to_string(&path)?)
                    .map_err(|e| io::Error::other(format!("{e:?}")))?;
                let equal = back
                    .replay()
                    .ok()
                    .and_then(|g| g.score())
                    .is_some_and(|s| s.entries() == record.entries);
                if equal {
                    written.records_replayed_equal += 1;
                }
            }
        }
        fs::write(
            &deals_path,
            serde_json::to_string(&self.deals_json()).map_err(io::Error::other)?,
        )?;
        fs::write(
            &summary_path,
            serde_json::to_string_pretty(&self.summary(written)).map_err(io::Error::other)?,
        )?;
        Ok(written)
    }
}

/// The bot named on the command line.
pub fn maker(name: &str) -> Option<BotKind> {
    BotKind::from_name(name)
}

/// The net bot of one model (spec 022).
impl Maker for crate::net::NetMaker {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn make(&self, key: Key) -> Box<dyn Bot> {
        crate::net::NetMaker::make(self, key)
    }
}
