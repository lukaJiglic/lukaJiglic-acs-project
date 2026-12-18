//! `tarok_env`: the Python bindings of the tarok engine (spec 006).
//!
//! A thin layer. The rules, the encoding and the stepping of many tables are
//! in the `tarok-engine` crate (`src/engine`); this crate hands NumPy arrays
//! to it.
//!
//! The arrays belong to Python. [`Tables`] writes straight into them, so a
//! step copies nothing. `tarok_train/env.py` owns the arrays and gives the
//! learner the interface of the mock environment.
//!
//! **Shapes.** Every array must have exactly the documented shape and be
//! C-contiguous (the rows of one table next to each other). Anything else
//! is refused with a `ValueError` that names the array and both shapes.
//!
//! **Threads.** `observe_into`, `step_into` and `run_random` release the GIL
//! while the engine works; the other calls are short and keep it. While one
//! of the three runs, the engine writes into the arrays without the GIL.
//! No other thread may read, write or resize those arrays, or call into the
//! same `Tables` object, until the call returns: a reader would see rows of
//! two different steps. `tarok_train.env.EngineEnv` holds a lock around its
//! methods for this reason.

use numpy::ndarray::Dimension;
use numpy::{
    Element, IntoPyArray, PyArray1, PyArrayMethods, PyReadonlyArray, PyReadonlyArray1,
    PyReadonlyArray2, PyReadwriteArray, PyReadwriteArray1, PyReadwriteArray2, PyReadwriteArray3,
    PyUntypedArrayMethods,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use tarok_bots::{Bot, BotKind, BotView, Choice, Key, Letter, RandomBot, RuleBot};
use tarok_engine::game::MAX_ACTIONS;
use tarok_engine::record::Record;
use tarok_engine::rules_plan::RulesPlan;
use tarok_engine::vecenv::{self, EnvState, ObservationBuffers, ResultBuffers, VecEnvError};
use tarok_engine::{Action, Deal, EventKind, Game, Phase, Rules, Seat, encode};

/// The keys of a rules plan given as a dict (spec 036, criterion 13; spec
/// 037, criterion 3: `switch_share`, optional).
const PLAN_KEYS: [&str; 4] = ["default_share", "play_share", "toggles", "switch_share"];

/// A rules plan from a dict `{"default_share": float, "play_share": float,
/// "toggles": [str, ...], "switch_share": float}`; `None` is the Default
/// plan. `switch_share` may be left out: 0, the switch never drawn, so a
/// dict or a state written before spec 037 reads as before.
fn plan_of(rules: Option<&Bound<'_, PyDict>>) -> PyResult<RulesPlan> {
    let Some(dict) = rules else {
        return Ok(RulesPlan::DEFAULT);
    };
    for key in dict.keys() {
        let key: String = key.extract()?;
        if !PLAN_KEYS.contains(&key.as_str()) {
            return Err(value_error(format!(
                "unknown key {key:?} in the rules plan: the keys are {PLAN_KEYS:?}"
            )));
        }
    }
    let get = |key: &str| -> PyResult<Bound<'_, PyAny>> {
        dict.get_item(key)?
            .ok_or_else(|| value_error(format!("the rules plan has no {key:?}")))
    };
    let default_share: f64 = get("default_share")?.extract()?;
    let play_share: f64 = get("play_share")?.extract()?;
    let toggles: Vec<String> = get("toggles")?.extract()?;
    let ids: Vec<&str> = toggles.iter().map(String::as_str).collect();
    let switch_share: f64 = match dict.get_item("switch_share")? {
        Some(value) => value.extract()?,
        None => 0.0,
    };
    RulesPlan::new(default_share, play_share, &ids)
        .and_then(|plan| plan.with_switch_share(switch_share))
        .map_err(value_error)
}

/// A plan as the dict `plan_of` reads.
fn plan_dict<'py>(py: Python<'py>, plan: RulesPlan) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("default_share", plan.default_share())?;
    dict.set_item("play_share", plan.play_share())?;
    dict.set_item("toggles", PyList::new(py, plan.toggles())?)?;
    dict.set_item("switch_share", plan.switch_share())?;
    Ok(dict)
}

/// Rules from a preset name or the text form `S14=b,S25=b,...`; `None` is
/// the Default.
fn rules_of(text: Option<&str>) -> PyResult<Rules> {
    let Some(text) = text else {
        return Ok(Rules::DEFAULT);
    };
    if let Some(rules) = Rules::preset(text) {
        return Ok(rules);
    }
    Rules::parse(text).map_err(value_error)
}

/// Rules as one letter index (0 for a) per toggle of `Rules::TOGGLES`.
fn rule_codes(rules: &Rules) -> [i64; Rules::TOGGLES.len()] {
    Rules::TOGGLES.map(|id| {
        let letter = rules.letter(id).expect("a known toggle");
        i64::from(letter as u8 - b'a')
    })
}

/// An engine error as a Python `ValueError`.
fn value_error(error: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn env_error(error: VecEnvError) -> PyErr {
    value_error(error)
}

/// A shape the way NumPy prints it: `(4, 1382)`, `(4,)`.
fn shape_text(shape: &[usize]) -> String {
    let numbers: Vec<String> = shape.iter().map(usize::to_string).collect();
    match numbers.as_slice() {
        [one] => format!("({one},)"),
        _ => format!("({})", numbers.join(", ")),
    }
}

/// Refuses an array that does not have exactly the expected shape in C
/// order. The slice the engine fills is the array's memory as it lies, so a
/// Fortran-ordered array or one with its axes swapped would be filled with
/// the right numbers in the wrong places.
fn check_layout(
    name: &str,
    shape: &[usize],
    c_contiguous: bool,
    expected: &[usize],
) -> PyResult<()> {
    if shape != expected {
        return Err(value_error(format!(
            "the array {name} has shape {}; the engine needs {}",
            shape_text(shape),
            shape_text(expected)
        )));
    }
    if !c_contiguous {
        return Err(value_error(format!(
            "the array {name} of shape {} is not C-contiguous; the engine needs {} in C order",
            shape_text(shape),
            shape_text(expected)
        )));
    }
    Ok(())
}

/// The memory of an array the engine writes into.
fn writable<'a, T: Element, D: Dimension>(
    name: &str,
    array: &'a mut PyReadwriteArray<'_, T, D>,
    expected: &[usize],
) -> PyResult<&'a mut [T]> {
    check_layout(name, array.shape(), array.is_c_contiguous(), expected)?;
    Ok(array.as_slice_mut()?)
}

/// The memory of an array the engine reads.
fn readable<'a, T: Element, D: Dimension>(
    name: &str,
    array: &'a PyReadonlyArray<'_, T, D>,
    expected: &[usize],
) -> PyResult<&'a [T]> {
    check_layout(name, array.shape(), array.is_c_contiguous(), expected)?;
    Ok(array.as_slice()?)
}

/// The ten observation arrays of `n` tables as slices, each checked.
#[allow(clippy::too_many_arguments)]
fn observation_buffers<'a>(
    n: usize,
    seat: &'a mut PyReadwriteArray1<'_, i64>,
    deal: &'a mut PyReadwriteArray1<'_, i64>,
    tokens: &'a mut PyReadwriteArray3<'_, i16>,
    n_tokens: &'a mut PyReadwriteArray1<'_, i64>,
    state: &'a mut PyReadwriteArray2<'_, f32>,
    mask: &'a mut PyReadwriteArray2<'_, bool>,
    critic: &'a mut PyReadwriteArray2<'_, f32>,
    partner_target: &'a mut PyReadwriteArray1<'_, i64>,
    card_target: &'a mut PyReadwriteArray2<'_, i64>,
    potential: &'a mut PyReadwriteArray1<'_, f32>,
) -> PyResult<ObservationBuffers<'a>> {
    Ok(ObservationBuffers {
        seat: writable("seat", seat, &[n])?,
        deal: writable("deal", deal, &[n])?,
        tokens: writable(
            "tokens",
            tokens,
            &[n, encode::MAX_TOKENS, encode::TOKEN_FIELDS],
        )?,
        n_tokens: writable("n_tokens", n_tokens, &[n])?,
        state: writable("state", state, &[n, encode::STATE_FEATURES])?,
        mask: writable("mask", mask, &[n, encode::N_ACTIONS])?,
        critic: writable("critic", critic, &[n, encode::CRITIC_FEATURES])?,
        partner_target: writable("partner_target", partner_target, &[n])?,
        card_target: writable("card_target", card_target, &[n, 54])?,
        potential: writable("potential", potential, &[n])?,
    })
}

/// The four result arrays of `n` tables as slices, each checked.
fn result_buffers<'a>(
    n: usize,
    done: &'a mut PyReadwriteArray1<'_, bool>,
    reward: &'a mut PyReadwriteArray2<'_, f32>,
    parts: &'a mut PyReadwriteArray3<'_, f32>,
    entries: &'a mut PyReadwriteArray2<'_, i32>,
) -> PyResult<ResultBuffers<'a>> {
    Ok(ResultBuffers {
        done: writable("done", done, &[n])?,
        reward: writable("reward", reward, &[n, 4])?,
        parts: writable("parts", parts, &[n, 4, encode::N_SCORE_PARTS])?,
        entries: writable("entries", entries, &[n, 4])?,
    })
}

/// N tables of tarok. Every call writes into NumPy arrays handed in by the
/// caller; see `tarok_train/env.py` for their shapes. See the module text
/// for the rule about threads.
#[pyclass(module = "tarok_env")]
struct Tables {
    inner: vecenv::Tables,
}

#[pymethods]
impl Tables {
    /// `Tables(tables, seed, threads, rules=None)`: that many tables, each
    /// at the first deal of its first run. The same seed gives the same
    /// deals. `rules` is the rules plan as a dict (spec 036, criterion 13):
    /// `{"default_share": float, "play_share": float, "toggles": [str]}`.
    /// None: every run plays the Default.
    #[new]
    #[pyo3(signature = (tables, seed, threads, rules=None))]
    fn new(
        tables: usize,
        seed: u64,
        threads: usize,
        rules: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Self> {
        let plan = plan_of(rules)?;
        let inner = vecenv::Tables::with_plan(tables, seed, threads, plan).map_err(env_error)?;
        Ok(Tables { inner })
    }

    /// The rules plan, as the dict the constructor takes.
    #[getter]
    fn rules_plan<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        plan_dict(py, self.inner.plan())
    }

    /// The rules of a table's current run, in the text form.
    fn rules(&self, table: usize) -> PyResult<String> {
        self.inner
            .rules(table)
            .map(|rules| rules.to_string())
            .ok_or_else(|| value_error(format!("there is no table {table}")))
    }

    /// The rules of each deal that ended with the last step, shape
    /// `(tables, 14)`: per toggle of `RULE_TOGGLES` the index of its letter
    /// (0 for a), or -1 in every column where no deal ended (spec 036,
    /// criterion 14).
    fn finished_rules<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let rows = self.inner.finished_rules();
        let n = rows.len();
        let mut codes = Vec::with_capacity(n * Rules::TOGGLES.len());
        for row in rows {
            match row {
                Some(rules) => codes.extend(rule_codes(&rules)),
                None => codes.extend([-1i64; Rules::TOGGLES.len()]),
            }
        }
        Ok(codes
            .into_pyarray(py)
            .reshape([n, Rules::TOGGLES.len()])?
            .into_any())
    }

    #[getter]
    fn n_tables(&self) -> usize {
        self.inner.len()
    }

    #[getter]
    fn threads(&self) -> usize {
        self.inner.threads()
    }

    #[getter]
    fn base_seed(&self) -> u64 {
        self.inner.base_seed()
    }

    /// The contract of each deal that ended with the last step, by table:
    /// its ladder index (0 klop to 11 valat), or -1 where no deal ended
    /// (spec 010, criterion 39).
    fn finished_contracts<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<i64>> {
        self.inner.finished_contracts().into_pyarray(py)
    }

    /// Whether the declarer of each deal that ended with the last step won:
    /// 1 or 0 by table, -1 where no deal ended (spec 037, criterion 4).
    fn finished_declarer_wins<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<i64>> {
        self.inner.finished_declarer_wins().into_pyarray(py)
    }

    /// The suit order of the seat to act at each table, the seat of the
    /// observation rows: an index of the 24 orders of `suit_tables()`
    /// (spec 034). It stays the same through a deal.
    fn suit_orders<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<i64>> {
        self.inner.suit_orders().into_pyarray(py)
    }

    /// `(run, deal in the run, deals finished)` of a table.
    fn position(&self, table: usize) -> PyResult<(u64, u32, u64)> {
        self.inner
            .position(table)
            .ok_or_else(|| value_error(format!("there is no table {table}")))
    }

    /// Writes the observation of the seat to act at every table. The GIL
    /// is released while the engine writes.
    #[allow(clippy::too_many_arguments)]
    fn observe_into(
        &self,
        py: Python<'_>,
        mut seat: PyReadwriteArray1<'_, i64>,
        mut deal: PyReadwriteArray1<'_, i64>,
        mut tokens: PyReadwriteArray3<'_, i16>,
        mut n_tokens: PyReadwriteArray1<'_, i64>,
        mut state: PyReadwriteArray2<'_, f32>,
        mut mask: PyReadwriteArray2<'_, bool>,
        mut critic: PyReadwriteArray2<'_, f32>,
        mut partner_target: PyReadwriteArray1<'_, i64>,
        mut card_target: PyReadwriteArray2<'_, i64>,
        mut potential: PyReadwriteArray1<'_, f32>,
    ) -> PyResult<()> {
        let buffers = observation_buffers(
            self.inner.len(),
            &mut seat,
            &mut deal,
            &mut tokens,
            &mut n_tokens,
            &mut state,
            &mut mask,
            &mut critic,
            &mut partner_target,
            &mut card_target,
            &mut potential,
        )?;
        let inner = &self.inner;
        py.detach(|| inner.observe_into(buffers)).map_err(env_error)
    }

    /// One action per table. Writes the next observations and, where a deal
    /// ended, its rewards. If an action is not legal, nothing changes and a
    /// `ValueError` is raised. The GIL is released while the tables step.
    ///
    /// `hold`, if given, is one flag per table (spec 009, criterion 52). A
    /// held table does not move: its action is ignored and need not be
    /// legal, it is not done and gets no reward, and its rows of the
    /// observation arrays stay as they were. Without `hold` every table
    /// steps, as before.
    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (
        actions, seat, deal, tokens, n_tokens, state, mask, critic, partner_target,
        card_target, potential, done, reward, parts, entries, hold=None
    ))]
    fn step_into(
        &mut self,
        py: Python<'_>,
        actions: PyReadonlyArray1<'_, i64>,
        mut seat: PyReadwriteArray1<'_, i64>,
        mut deal: PyReadwriteArray1<'_, i64>,
        mut tokens: PyReadwriteArray3<'_, i16>,
        mut n_tokens: PyReadwriteArray1<'_, i64>,
        mut state: PyReadwriteArray2<'_, f32>,
        mut mask: PyReadwriteArray2<'_, bool>,
        mut critic: PyReadwriteArray2<'_, f32>,
        mut partner_target: PyReadwriteArray1<'_, i64>,
        mut card_target: PyReadwriteArray2<'_, i64>,
        mut potential: PyReadwriteArray1<'_, f32>,
        mut done: PyReadwriteArray1<'_, bool>,
        mut reward: PyReadwriteArray2<'_, f32>,
        mut parts: PyReadwriteArray3<'_, f32>,
        mut entries: PyReadwriteArray2<'_, i32>,
        hold: Option<PyReadonlyArray1<'_, bool>>,
    ) -> PyResult<()> {
        let n = self.inner.len();
        let actions = readable("actions", &actions, &[n])?;
        let hold = match &hold {
            Some(flags) => Some(readable("hold", flags, &[n])?),
            None => None,
        };
        let observations = observation_buffers(
            n,
            &mut seat,
            &mut deal,
            &mut tokens,
            &mut n_tokens,
            &mut state,
            &mut mask,
            &mut critic,
            &mut partner_target,
            &mut card_target,
            &mut potential,
        )?;
        let result = result_buffers(n, &mut done, &mut reward, &mut parts, &mut entries)?;
        let inner = &mut self.inner;
        py.detach(|| match hold {
            Some(flags) => inner.step_hold_into(actions, flags, observations, result),
            None => inner.step_into(actions, observations, result),
        })
        .map_err(env_error)
    }

    /// `steps` steps with a random legal action at every table, chosen in
    /// Rust, with the GIL released for the whole call. Returns
    /// `(decisions, deals finished)`. The arrays hold the last step. The
    /// call cannot be interrupted from Python before it returns.
    #[allow(clippy::too_many_arguments)]
    fn run_random(
        &mut self,
        py: Python<'_>,
        steps: u64,
        seed: u64,
        mut seat: PyReadwriteArray1<'_, i64>,
        mut deal: PyReadwriteArray1<'_, i64>,
        mut tokens: PyReadwriteArray3<'_, i16>,
        mut n_tokens: PyReadwriteArray1<'_, i64>,
        mut state: PyReadwriteArray2<'_, f32>,
        mut mask: PyReadwriteArray2<'_, bool>,
        mut critic: PyReadwriteArray2<'_, f32>,
        mut partner_target: PyReadwriteArray1<'_, i64>,
        mut card_target: PyReadwriteArray2<'_, i64>,
        mut potential: PyReadwriteArray1<'_, f32>,
        mut done: PyReadwriteArray1<'_, bool>,
        mut reward: PyReadwriteArray2<'_, f32>,
        mut parts: PyReadwriteArray3<'_, f32>,
        mut entries: PyReadwriteArray2<'_, i32>,
    ) -> PyResult<(u64, u64)> {
        let n = self.inner.len();
        let observations = observation_buffers(
            n,
            &mut seat,
            &mut deal,
            &mut tokens,
            &mut n_tokens,
            &mut state,
            &mut mask,
            &mut critic,
            &mut partner_target,
            &mut card_target,
            &mut potential,
        )?;
        let result = result_buffers(n, &mut done, &mut reward, &mut parts, &mut entries)?;
        let inner = &mut self.inner;
        let run = py
            .detach(|| inner.run_random(steps, seed, observations, result))
            .map_err(env_error)?;
        Ok((run.decisions, run.deals))
    }

    /// Where every table stands, as a dict of NumPy arrays and plain
    /// numbers: enough to go on from here in another object.
    fn get_state<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let state = self.inner.state();
        let tables = state.run.len();
        let as_i64 = |values: Vec<u64>| -> Vec<i64> {
            // Run and deal counters stay far below 2^63.
            values.into_iter().map(|value| value as i64).collect()
        };
        let dict = PyDict::new(py);
        dict.set_item("base_seed", state.base_seed)?;
        // Spec 036, criterion 12: the plan the rules of each run follow.
        dict.set_item("rules_plan", plan_dict(py, state.plan)?)?;
        dict.set_item("run", as_i64(state.run).into_pyarray(py))?;
        dict.set_item(
            "deal_in_run",
            state
                .deal_in_run
                .into_iter()
                .map(i64::from)
                .collect::<Vec<i64>>()
                .into_pyarray(py),
        )?;
        dict.set_item("deals_done", as_i64(state.deals_done).into_pyarray(py))?;
        // Spec 010: each seat's radelci at the start of the current deal,
        // shape (tables, 4).
        dict.set_item(
            "radelci",
            state
                .radelci
                .into_iter()
                .map(i64::from)
                .collect::<Vec<i64>>()
                .into_pyarray(py)
                .reshape([tables, 4])?,
        )?;
        dict.set_item(
            "n_actions",
            state
                .n_actions
                .into_iter()
                .map(i64::from)
                .collect::<Vec<i64>>()
                .into_pyarray(py),
        )?;
        let per_table = state.actions.len() / tables.max(1);
        dict.set_item(
            "actions",
            state
                .actions
                .into_pyarray(py)
                .reshape([tables, per_table])?,
        )?;
        Ok(dict)
    }

    /// Puts every table where a state from `get_state` says. If the state
    /// does not fit, nothing changes and a `ValueError` is raised. The
    /// four counters have shape `(tables,)`, the actions
    /// `(tables, MAX_ACTIONS)`, the radelci `(tables, 4)` (spec 010; a
    /// state saved before it has none, and they are zero). `rules_plan` is
    /// the plan of the state (spec 036); a state saved before it has none,
    /// and that is the Default plan.
    #[pyo3(signature = (base_seed, run, deal_in_run, deals_done, n_actions, actions, radelci=None, rules_plan=None))]
    #[allow(clippy::too_many_arguments)]
    fn set_state(
        &mut self,
        base_seed: u64,
        run: PyReadonlyArray1<'_, i64>,
        deal_in_run: PyReadonlyArray1<'_, i64>,
        deals_done: PyReadonlyArray1<'_, i64>,
        n_actions: PyReadonlyArray1<'_, i64>,
        actions: PyReadonlyArray2<'_, u8>,
        radelci: Option<PyReadonlyArray2<'_, i64>>,
        rules_plan: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        let plan = plan_of(rules_plan)?;
        let unsigned = |name: &str, values: &[i64]| -> PyResult<Vec<u64>> {
            values
                .iter()
                .map(|&value| {
                    u64::try_from(value).map_err(|_| {
                        value_error(format!("the state does not fit: {name} is negative"))
                    })
                })
                .collect()
        };
        let narrow = |name: &str, values: &[i64]| -> PyResult<Vec<u32>> {
            values
                .iter()
                .map(|&value| {
                    u32::try_from(value).map_err(|_| {
                        value_error(format!("the state does not fit: {name} is out of range"))
                    })
                })
                .collect()
        };
        let n = self.inner.len();
        let state = EnvState {
            base_seed,
            run: unsigned("run", readable("run", &run, &[n])?)?,
            deal_in_run: narrow("deal_in_run", readable("deal_in_run", &deal_in_run, &[n])?)?,
            deals_done: unsigned("deals_done", readable("deals_done", &deals_done, &[n])?)?,
            n_actions: narrow("n_actions", readable("n_actions", &n_actions, &[n])?)?,
            actions: readable("actions", &actions, &[n, MAX_ACTIONS])?.to_vec(),
            radelci: match &radelci {
                Some(counts) => readable("radelci", counts, &[n, 4])?
                    .iter()
                    .map(|&count| {
                        u8::try_from(count).map_err(|_| {
                            value_error("the state does not fit: radelci are out of range")
                        })
                    })
                    .collect::<PyResult<Vec<u8>>>()?,
                None => vec![0; 4 * n],
            },
            plan,
        };
        self.inner.set_state(&state).map_err(env_error)
    }
}

/// The bot of one seat of one table. An enum, not a boxed trait object, so
/// the Python class stays `Send`.
enum SeatBot {
    Random(RandomBot),
    Rule(RuleBot),
}

impl SeatBot {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        match self {
            SeatBot::Random(bot) => bot.act(view),
            SeatBot::Rule(bot) => bot.act(view),
        }
    }
}

/// The bots of spec 011 for the evaluation (spec 012, criteria 3 and 4).
///
/// `Bots(kind, tables, seed, letter)`: one bot of `kind` (`random`,
/// `silent-random` or `rule-v0`) for every seat of every table. The random
/// bots of table t and seat s draw from the key (seed, t, s, letter) of spec
/// 011. In an environment with the arena's seed, table t plays the arena's
/// deal t, so these bots draw what the arena's bots draw. Make new `Bots`
/// for every environment: a random bot counts its decisions.
#[pyclass(module = "tarok_env")]
struct Bots {
    kind: BotKind,
    letter: Letter,
    tables: usize,
    bots: Vec<SeatBot>,
}

#[pymethods]
impl Bots {
    #[new]
    fn new(kind: &str, tables: usize, seed: u64, letter: &str) -> PyResult<Self> {
        let kind = BotKind::from_name(kind).ok_or_else(|| {
            let names: Vec<&str> = BotKind::ALL.iter().map(|k| k.name()).collect();
            value_error(format!(
                "no bot {kind:?}: the bots are {}",
                names.join(", ")
            ))
        })?;
        let letter = match letter {
            "A" => Letter::A,
            "B" => Letter::B,
            other => {
                return Err(value_error(format!(
                    "no letter {other:?}: the letters are A and B"
                )));
            }
        };
        let mut bots = Vec::with_capacity(tables * 4);
        for table in 0..tables as u64 {
            for seat in 0..4u8 {
                let key = Key {
                    seed,
                    deal: table,
                    seat,
                    letter,
                };
                bots.push(match kind {
                    BotKind::Random => SeatBot::Random(RandomBot::new(key)),
                    BotKind::SilentRandom => SeatBot::Random(RandomBot::silent(key)),
                    BotKind::RuleV0 => SeatBot::Rule(RuleBot::new()),
                });
            }
        }
        Ok(Bots {
            kind,
            letter,
            tables,
            bots,
        })
    }

    #[getter]
    fn kind(&self) -> &'static str {
        self.kind.name()
    }

    #[getter]
    fn letter(&self) -> &'static str {
        self.letter.name()
    }

    /// The action slot each listed table's bot chooses for the seat to act
    /// there. The bot sees what the arena shows it: the public view, the
    /// acting seat's private view and the legal set.
    fn act<'py>(
        &mut self,
        py: Python<'py>,
        env: PyRef<'_, Tables>,
        tables: PyReadonlyArray1<'_, i64>,
    ) -> PyResult<Bound<'py, PyArray1<i64>>> {
        if env.inner.len() != self.tables {
            return Err(value_error(format!(
                "these bots are for {} tables; the environment has {}",
                self.tables,
                env.inner.len()
            )));
        }
        let tables = tables.as_slice()?;
        let mut seen = vec![false; self.tables];
        let mut slots = Vec::with_capacity(tables.len());
        for &table in tables {
            let index = usize::try_from(table)
                .ok()
                .filter(|&t| t < self.tables)
                .ok_or_else(|| value_error(format!("there is no table {table}")))?;
            if std::mem::replace(&mut seen[index], true) {
                return Err(value_error(format!("table {table} is listed twice")));
            }
            let game = env.inner.game(index).expect("a table in range");
            let seat = game
                .to_act()
                .ok_or_else(|| value_error(format!("table {table} has no seat to act")))?;
            let legal = game.legal_actions();
            let view = BotView::new(game.public(), game.private(seat), legal);
            let choice = self.bots[index * 4 + seat.index()].act(&view);
            if !legal.contains(choice.action) {
                return Err(value_error(format!(
                    "the bot {} chose slot {} at table {table}, which is not legal",
                    self.kind.name(),
                    choice.action.slot()
                )));
            }
            slots.push(choice.action.slot() as i64);
        }
        Ok(slots.into_pyarray(py))
    }
}

/// What the arena of spec 011 counts of one game, from its seed, its dealer
/// and the slots of its actions: `(contract, declarer, declarer_won,
/// announcements, kontras)`. The contract by name; the declarer's seat or
/// -1 (klop); whether the declarer's side won, or None; announcements and
/// kontras said by each seat (spec 012, criterion 15).
#[pyfunction]
#[allow(clippy::type_complexity)]
fn deal_facts(
    seed: u64,
    dealer: u8,
    slots: Vec<u16>,
) -> PyResult<(String, i64, Option<bool>, [u32; 4], [u32; 4])> {
    let dealer = Seat::new(dealer).ok_or_else(|| value_error("the dealer is a seat, 0 to 3"))?;
    let mut game = Game::from_seed(seed, dealer);
    for (decision, &slot) in slots.iter().enumerate() {
        let applied = Action::from_slot(usize::from(slot))
            .ok_or(())
            .and_then(|action| game.apply(action).map_err(|_| ()));
        if applied.is_err() {
            return Err(value_error(format!(
                "decision {decision}: slot {slot} is not a legal action there"
            )));
        }
    }
    let score = game
        .score()
        .ok_or_else(|| value_error("the deal has not ended"))?;
    let public = game.public();
    let contract = public
        .contract()
        .ok_or_else(|| value_error("the deal has no contract"))?;
    let declarer = public.declarer();
    let mut announcements = [0u32; 4];
    let mut kontras = [0u32; 4];
    for event in public.events() {
        if let Some(seat) = event.seat {
            match event.kind {
                EventKind::Announce(_) => announcements[seat.index()] += 1,
                EventKind::Kontra(_) => kontras[seat.index()] += 1,
                _ => {}
            }
        }
    }
    Ok((
        contract.to_string(),
        declarer.map_or(-1, |seat| seat.index() as i64),
        declarer.map(|_| score.declarer_won()),
        announcements,
        kontras,
    ))
}

/// The seed of the cards of deal `deal` of run `run` at table `table`.
#[pyfunction]
fn deal_seed(base_seed: u64, table: u64, run: u64, deal: u64) -> u64 {
    vecenv::deal_seed(base_seed, table, run, deal)
}

/// The seat that deals the first deal of a run.
#[pyfunction]
fn first_dealer(table: u64, run: u64) -> usize {
    vecenv::first_dealer(table, run).index()
}

/// One deal played in Rust alone: at decision `i` the legal actions are
/// taken in slot order and number `choices[i] mod count` is played. Returns
/// `(entries, decisions, slots)`. Used by the parity test.
///
/// `radelci` are the seats' radelci at the start (spec 010; zero if not
/// given). With `training` the entries are the training entries: the
/// paper entries plus the +70 of a cancelled radelc (D117 B), minus the
/// failed-claim penalty (spec 032, D210). `rules` is a preset name or the
/// text form; None is the Default (spec 036, criterion 13).
#[pyfunction]
#[pyo3(signature = (seed, dealer, choices, radelci=None, training=false, rules=None))]
fn play_deal(
    seed: u64,
    dealer: u8,
    choices: Vec<u64>,
    radelci: Option<[u8; 4]>,
    training: bool,
    rules: Option<&str>,
) -> PyResult<(Vec<i32>, usize, Vec<u16>)> {
    let dealer = Seat::new(dealer).ok_or_else(|| value_error("the dealer is a seat, 0 to 3"))?;
    let rules = rules_of(rules)?;
    let mut game = Game::with_rules(
        &Deal::from_seed(seed),
        dealer,
        radelci.unwrap_or([0; 4]),
        rules,
    );
    let mut slots = Vec::new();
    while game.phase() != Phase::Over {
        let legal = game.legal_actions();
        let Some(&choice) = choices.get(slots.len()) else {
            return Err(value_error(format!(
                "the deal needs more than {} choices",
                choices.len()
            )));
        };
        let action = legal
            .nth((choice % u64::from(legal.len().max(1))) as u32)
            .ok_or_else(|| value_error("no legal action before the end of the deal"))?;
        game.apply(action).map_err(value_error)?;
        slots.push(action.slot() as u16);
    }
    let score = game
        .score()
        .ok_or_else(|| value_error("the deal has no score"))?;
    let entries = if training {
        score.training_entries()
    } else {
        score.entries()
    };
    Ok((entries.to_vec(), slots.len(), slots))
}

/// The JSON record of a deal from its seed, its dealer and the slots of
/// its actions. A slot that is not legal raises `ValueError` with the
/// index of the decision. `rules` is a preset name or the text form; None
/// is the Default (spec 036, criterion 13).
#[pyfunction]
#[pyo3(signature = (seed, dealer, slots, rules=None))]
fn record_json(seed: u64, dealer: u8, slots: Vec<u16>, rules: Option<&str>) -> PyResult<String> {
    let dealer = Seat::new(dealer).ok_or_else(|| value_error("the dealer is a seat, 0 to 3"))?;
    let rules = rules_of(rules)?;
    let mut game = Game::with_rules(&Deal::from_seed(seed), dealer, [0; 4], rules);
    for (decision, &slot) in slots.iter().enumerate() {
        let applied = Action::from_slot(usize::from(slot))
            .ok_or(())
            .and_then(|action| game.apply(action).map_err(|_| ()));
        if applied.is_err() {
            return Err(value_error(format!(
                "decision {decision}: slot {slot} is not a legal action there"
            )));
        }
    }
    let record = Record::of_game(seed, &game).map_err(value_error)?;
    Ok(record.to_json())
}

/// Replays a JSON record under its own rules and returns its four entries.
/// A record that does not replay raises `ValueError`. With `rules` (a
/// preset name or the text form), a record under other rules raises
/// `ValueError` too (spec 036, criterion 13).
#[pyfunction]
#[pyo3(signature = (text, rules=None))]
fn replay_record(text: &str, rules: Option<&str>) -> PyResult<Vec<i32>> {
    let game = Record::from_json(text)
        .and_then(|record| record.replay())
        .map_err(value_error)?;
    if let Some(text) = rules {
        let expected = rules_of(Some(text))?;
        let found = game.public().rules();
        if found != expected {
            return Err(value_error(format!(
                "the record was played under {found}, not under {expected}"
            )));
        }
    }
    let score = game
        .score()
        .ok_or_else(|| value_error("the deal has no score"))?;
    Ok(score.entries().to_vec())
}

/// The rules as the text form, from a preset name or the text form; None
/// is the Default. Raises `ValueError` naming an unknown toggle or letter.
#[pyfunction]
#[pyo3(signature = (rules=None))]
fn rules_text(rules: Option<&str>) -> PyResult<String> {
    Ok(rules_of(rules)?.to_string())
}

/// The rule features of the state (spec 036, reading 13), as a list of
/// `(toggle, letter, feature)`: the feature is 1 when that value is in
/// force. For `tarok_train/rule_inputs.py` (criterion 16).
#[pyfunction]
fn rule_slots() -> Vec<(&'static str, char, usize)> {
    encode::rule_slots()
}

/// The tables that turn version 1 arrays into encoding version 2, one row
/// per suit order (spec 034): `state` (24, 1382) and `critic` (24, 1656)
/// the version 1 feature at each canonical feature, `cards` (24, 54) the
/// real card at each canonical card, `slots` (24, 160) the real slot of
/// each canonical slot, `events` (24, 288) the canonical id of each event.
#[pyfunction]
fn suit_tables<'py>(py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
    let t = encode::gather_tables();
    let n = encode::suits::N_ORDERS;
    let out = PyDict::new(py);
    for (name, values) in [
        ("state", t.state),
        ("critic", t.critic),
        ("cards", t.cards),
        ("slots", t.slots),
        ("events", t.events),
    ] {
        let width = values.len() / n;
        let array = values.into_pyarray(py).reshape([n, width])?;
        out.set_item(name, array)?;
    }
    Ok(out)
}

/// The inputs a network reads at every decision of recorded deals (spec
/// 042): the trainer learns from the very inputs the net bot gives it. The
/// suit order is the bot's ([`tarok_bots::one_decision::reading_order`]):
/// with home suits the called suit is read as pik.
#[pyclass(frozen)]
struct Observer {
    model: tarok_bots::Model,
}

#[pymethods]
impl Observer {
    /// A network from the bytes of its weight file. With `home_suits` it
    /// reads the called suit as pik (spec 040, part 2).
    #[new]
    #[pyo3(signature = (weights, home_suits=true))]
    fn new(weights: &[u8], home_suits: bool) -> PyResult<Self> {
        let model = tarok_bots::Model::from_bytes(weights).map_err(value_error)?;
        let model = if home_suits {
            model.with_home_suits()
        } else {
            model
        };
        Ok(Observer { model })
    }

    /// Every decision of the deals given by their seeds `(n,)`, dealers
    /// `(n,)` and action slots `(n, 192)` (padded with 255), played from
    /// the start under `rules` (None: the Default). A dict of arrays with
    /// one row per decision, D in all:
    ///
    /// - `deal` (D,): the deal's row in the input; `decision` (D,): the
    ///   action's index in the deal; `seat` (D,); `phase` (D,): the engine's
    ///   phase number; `king_call` (D,): a king call of a network with
    ///   home suits, which is asked once per king and so has no single
    ///   input (its row holds the identity order's);
    /// - `places` (D, 4): the place each suit is read in;
    /// - `n_tokens` (D,), `tokens` (D, 128, 5), `state` (D, 1382),
    ///   `mask` (D, 160): the network's input, in its own order;
    /// - `to_net` (D, 160): the network's slot of each real slot.
    ///
    /// `contracts` (n,) is the byte of a set contract in the label file
    /// (None: every deal is a plain one): a berač deal is dealt another way.
    ///
    /// A slot that is not legal raises `ValueError`.
    #[pyo3(signature = (seeds, dealers, actions, rules=None, contracts=None))]
    fn observe<'py>(
        &self,
        py: Python<'py>,
        seeds: PyReadonlyArray1<'_, u64>,
        dealers: PyReadonlyArray1<'_, u8>,
        actions: PyReadonlyArray2<'_, u8>,
        rules: Option<&str>,
        contracts: Option<PyReadonlyArray1<'_, u8>>,
    ) -> PyResult<Bound<'py, PyDict>> {
        use tarok_bots::one_decision::{observation, reading_order};
        use tarok_bots::set_contract::SetContract;
        use tarok_engine::encode::{
            MAX_TOKENS, N_ACTIONS, STATE_FEATURES, SuitOrder, TOKEN_FIELDS,
        };
        let rules = rules_of(rules)?;
        let seeds = seeds.as_slice()?;
        let dealers = dealers.as_slice()?;
        let n = seeds.len();
        let actions = readable("actions", &actions, &[n, MAX_ACTIONS])?;
        if dealers.len() != n {
            return Err(value_error("one dealer per seed"));
        }
        let contracts = match &contracts {
            Some(codes) if codes.as_slice()?.len() != n => {
                return Err(value_error("one contract per seed"));
            }
            Some(codes) => codes.as_slice()?.to_vec(),
            None => vec![0; n],
        };
        let (mut deal, mut decision, mut seat, mut phase, mut king) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut places, mut n_tokens, mut tokens, mut state, mut mask, mut to_net) = (
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        for d in 0..n {
            let dealer = Seat::new(dealers[d]).ok_or_else(|| value_error("a dealer is 0 to 3"))?;
            let contract = SetContract::from_code(contracts[d])
                .ok_or_else(|| value_error("a contract is 0 to 5"))?;
            let mut game = Game::with_rules(&contract.deal(seeds[d]), dealer, [0; 4], rules);
            for (k, &slot) in actions[d * MAX_ACTIONS..(d + 1) * MAX_ACTIONS]
                .iter()
                .enumerate()
            {
                let Some(to_act) = game.to_act() else {
                    break;
                };
                let view = BotView::new(game.public(), game.private(to_act), game.legal_actions());
                let read = reading_order(&self.model, &view);
                let order = read.unwrap_or(SuitOrder::IDENTITY);
                let o = observation(&self.model, &view, order);
                deal.push(d as i64);
                decision.push(k as i64);
                seat.push(to_act.index() as i8);
                phase.push(game.phase() as i8);
                king.push(read.is_none());
                places.extend(tarok_engine::Suit::ALL.map(|s| order.suit(s).index() as i8));
                n_tokens.push(o.n_tokens as i64);
                tokens.extend_from_slice(&o.tokens);
                state.extend_from_slice(&o.state);
                mask.extend_from_slice(&o.mask);
                to_net.extend((0..N_ACTIONS).map(|s| {
                    Action::from_slot(s).map_or(s as i16, |a| order.action(a).slot() as i16)
                }));
                let action = Action::from_slot(usize::from(slot))
                    .filter(|&a| game.legal_actions().contains(a))
                    .ok_or_else(|| {
                        value_error(format!("deal {d}, decision {k}: slot {slot} is not legal"))
                    })?;
                game.apply(action).map_err(value_error)?;
            }
            if game.phase() != Phase::Over {
                return Err(value_error(format!("deal {d} does not end")));
            }
        }
        let rows = deal.len();
        let dict = PyDict::new(py);
        dict.set_item("deal", deal.into_pyarray(py))?;
        dict.set_item("decision", decision.into_pyarray(py))?;
        dict.set_item("seat", seat.into_pyarray(py))?;
        dict.set_item("phase", phase.into_pyarray(py))?;
        dict.set_item("king_call", king.into_pyarray(py))?;
        dict.set_item("places", places.into_pyarray(py).reshape([rows, 4])?)?;
        dict.set_item("n_tokens", n_tokens.into_pyarray(py))?;
        dict.set_item(
            "tokens",
            tokens
                .into_pyarray(py)
                .reshape([rows, MAX_TOKENS, TOKEN_FIELDS])?,
        )?;
        dict.set_item(
            "state",
            state.into_pyarray(py).reshape([rows, STATE_FEATURES])?,
        )?;
        dict.set_item("mask", mask.into_pyarray(py).reshape([rows, N_ACTIONS])?)?;
        dict.set_item(
            "to_net",
            to_net.into_pyarray(py).reshape([rows, N_ACTIONS])?,
        )?;
        Ok(dict)
    }
}

#[pymodule]
fn tarok_env(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Tables>()?;
    m.add_class::<Observer>()?;
    m.add_class::<Bots>()?;
    m.add_function(wrap_pyfunction!(deal_facts, m)?)?;
    m.add_function(wrap_pyfunction!(deal_seed, m)?)?;
    m.add_function(wrap_pyfunction!(first_dealer, m)?)?;
    m.add_function(wrap_pyfunction!(play_deal, m)?)?;
    m.add_function(wrap_pyfunction!(record_json, m)?)?;
    m.add_function(wrap_pyfunction!(replay_record, m)?)?;
    m.add_function(wrap_pyfunction!(suit_tables, m)?)?;
    m.add_function(wrap_pyfunction!(rules_text, m)?)?;
    m.add_function(wrap_pyfunction!(rule_slots, m)?)?;
    m.add("RULE_TOGGLES", Rules::TOGGLES.to_vec())?;
    m.add("RULE_PRESETS", Rules::PRESETS.to_vec())?;
    m.add("CANONICAL_VERSION", encode::CANONICAL_VERSION)?;
    m.add("ENCODING_VERSION", encode::ENCODING_VERSION)?;
    m.add("N_EVENTS", encode::N_EVENTS)?;
    m.add("STATE_FEATURES", encode::STATE_FEATURES)?;
    m.add("N_ACTIONS", encode::N_ACTIONS)?;
    m.add("MAX_TOKENS", encode::MAX_TOKENS)?;
    m.add("TOKEN_FIELDS", encode::TOKEN_FIELDS)?;
    m.add("CRITIC_EXTRA", encode::CRITIC_EXTRA)?;
    m.add("CRITIC_FEATURES", encode::CRITIC_FEATURES)?;
    m.add("N_SCORE_PARTS", encode::N_SCORE_PARTS)?;
    m.add("DEALS_PER_RUN", vecenv::DEALS_PER_RUN)?;
    m.add("MAX_ACTIONS", MAX_ACTIONS)?;
    m.add("ENGINE_VERSION", tarok_engine::VERSION)?;
    // The fingerprint of the sources this module was built from, written by
    // build.rs (D130). `tarok_train/env.py` compares it with the files on disk.
    m.add("SOURCE_HASH", env!("TAROK_SOURCE_HASH"))?;
    m.add(
        "SOURCE_MANIFEST",
        include_str!(concat!(env!("OUT_DIR"), "/source_manifest.txt")),
    )?;
    Ok(())
}
