//! The golden comparison of spec 020 (criteria 18 to 22): the Rust forward
//! pass against PyTorch's outputs on the golden states.
//!
//! Run (cmd, from `src\engine`):
//!
//! ```bat
//! cargo run --release --bin net_golden -- --weights <model.safetensors> --golden <golden.safetensors>
//! ```
//!
//! An f32 weight file is compared with `ref32` (criterion 19), an f16 file
//! with `ref16` (criterion 20) and with `ref32` (criterion 21), with the share
//! of states whose most likely action is the same and the largest difference
//! of a probability. The golden file's metadata `limits` names the limits
//! (D186); a file without it is read as strict:
//!
//! - strict (seeded random networks): 1e-4 absolute for criteria 19 and 20,
//!   1e-2 absolute for criterion 21;
//! - release (trained networks): difference / max(1, |PyTorch value|) at most
//!   2e-3 for criteria 19 and 20 (D187); for criterion 21 the same most likely action
//!   in at least 99.9% of the states (the play check runs in the export).
//!
//! Prints one JSON object; exit code 0 when every check holds, 1 when one
//! fails, 2 for a file that cannot be read. `--native-out <file>` writes the
//! Rust outputs as safetensors, for the WASM comparison (criterion 31).

use std::collections::BTreeMap;
use std::process::ExitCode;

use serde_json::{Value, json};
use tarok_engine::encode::{MAX_TOKENS, N_ACTIONS, STATE_FEATURES, TOKEN_FIELDS};
use tarok_engine::net::ops::masked_softmax;
use tarok_engine::net::weights::{self, Dtype, Tensor};
use tarok_engine::net::{Network, Outputs};

const OUTPUTS: [&str; 5] = ["logits", "q", "value", "partner", "cards"];

fn field<'a>(o: &'a Outputs, name: &str) -> &'a [f32] {
    match name {
        "logits" => &o.logits,
        "q" => &o.q,
        "value" => &o.value,
        "partner" => &o.partner,
        _ => &o.cards,
    }
}

/// Which limits apply (D186).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Limits {
    Strict,
    Release,
}

impl Limits {
    fn of(metadata: &BTreeMap<String, String>) -> Result<Limits, String> {
        match metadata.get("limits").map(String::as_str) {
            None | Some("strict") => Ok(Limits::Strict),
            Some("release") => Ok(Limits::Release),
            Some(other) => Err(format!(
                "the golden file names unknown limits '{other}': strict or release"
            )),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Limits::Strict => "strict",
            Limits::Release => "release",
        }
    }
}

/// The largest differences of one comparison, over the five outputs.
#[derive(Clone, Copy, Debug, Default)]
struct Worst {
    absolute: f64,
    relative: f64,
}

/// Criteria 19 to 21 under the given limits. `same` is the comparison with the
/// reference of the same arithmetic (ref32 for an f32 file, ref16 for f16);
/// `vs32` and `share` only count for an f16 file.
fn passes(limits: Limits, is_f16: bool, same: Worst, vs32: Worst, share: f64) -> bool {
    match limits {
        Limits::Strict => same.absolute <= 1e-4 && (!is_f16 || vs32.absolute <= 1e-2),
        Limits::Release => same.relative <= 2e-3 && (!is_f16 || share >= 0.999),
    }
}

struct Golden {
    limits: Limits,
    n: usize,
    tokens: Vec<i64>,
    n_tokens: Vec<i64>,
    state: Vec<f32>,
    mask: Vec<i64>,
    refs: BTreeMap<String, Vec<f32>>,
}

fn load_golden(bytes: &[u8]) -> Result<Golden, String> {
    let file = weights::parse(bytes).map_err(|e| e.to_string())?;
    let get = |name: &str| {
        file.tensors
            .get(name)
            .ok_or_else(|| format!("the golden file has no tensor {name}"))
    };
    let n_tokens = get("n_tokens")?.to_i64();
    let n = n_tokens.len();
    if n == 0 {
        return Err("the golden file holds no states".into());
    }
    let mut refs = BTreeMap::new();
    for (name, t) in &file.tensors {
        if name.starts_with("ref32.") || name.starts_with("ref16.") {
            refs.insert(name.clone(), t.to_f32());
        }
    }
    let g = Golden {
        limits: Limits::of(&file.metadata)?,
        n,
        tokens: get("tokens")?.to_i64(),
        n_tokens,
        state: get("state")?.to_f32(),
        mask: get("mask")?.to_i64(),
        refs,
    };
    if let Some(t) = g.tokens.iter().find(|&&t| i16::try_from(t).is_err()) {
        return Err(format!(
            "the golden file holds a token value {t} outside 16 bits"
        ));
    }
    // Every array must hold n states, or the slicing below would panic.
    let sizes = [
        ("tokens", g.tokens.len(), MAX_TOKENS * TOKEN_FIELDS),
        ("state", g.state.len(), STATE_FEATURES),
        ("mask", g.mask.len(), N_ACTIONS),
    ];
    for (name, len, per_state) in sizes {
        if len != n * per_state {
            return Err(format!(
                "the golden file's {name} holds {len} values, not {n} x {per_state}"
            ));
        }
    }
    let widths = [
        ("logits", N_ACTIONS),
        ("q", N_ACTIONS),
        ("value", 10),
        ("partner", 4),
        ("cards", 216),
    ];
    for (name, values) in &g.refs {
        let output = name.split_once('.').map_or("", |(_, o)| o);
        let width = widths.iter().find(|(o, _)| *o == output).map(|(_, w)| *w);
        if width.is_some_and(|w| values.len() != n * w) {
            return Err(format!(
                "the golden file's {name} holds {} values, not {n} x {}",
                values.len(),
                width.unwrap_or(0)
            ));
        }
    }
    Ok(g)
}

/// The largest absolute difference per output and the state where it is, and
/// the largest relative difference, |ours - theirs| / max(1, |theirs|) (D186).
/// Logits are compared at legal slots; at illegal slots both must be -inf.
fn compare(outs: &[Outputs], g: &Golden, prefix: &str) -> Result<(Value, Worst), String> {
    let mut report = serde_json::Map::new();
    let mut all = Worst::default();
    for name in OUTPUTS {
        let reference = g
            .refs
            .get(&format!("{prefix}.{name}"))
            .ok_or_else(|| format!("the golden file has no {prefix}.{name}"))?;
        let width = reference.len() / g.n;
        let (mut worst, mut at, mut relative) = (0f64, 0usize, 0f64);
        for (s, out) in outs.iter().enumerate() {
            let ours = field(out, name);
            for (j, &r) in reference[s * width..(s + 1) * width].iter().enumerate() {
                let o = ours[j];
                if name == "logits" && g.mask[s * N_ACTIONS + j] == 0 {
                    if o != f32::NEG_INFINITY || r != f32::NEG_INFINITY {
                        return Err(format!(
                            "state {s}, slot {j}: illegal, but Rust {o} and PyTorch {r}"
                        ));
                    }
                    continue;
                }
                let d = (f64::from(o) - f64::from(r)).abs();
                if d > worst || d.is_nan() {
                    worst = d;
                    at = s;
                }
                let rel = d / f64::from(r).abs().max(1.0);
                if rel > relative || rel.is_nan() {
                    relative = rel;
                }
            }
        }
        // NaN never passes: it is kept as infinity in the totals.
        let (worst, relative) = (
            if worst.is_nan() { f64::INFINITY } else { worst },
            if relative.is_nan() {
                f64::INFINITY
            } else {
                relative
            },
        );
        all.absolute = all.absolute.max(worst);
        all.relative = all.relative.max(relative);
        report.insert(
            name.into(),
            json!({"max_abs_diff": worst, "state": at, "relative": relative}),
        );
    }
    Ok((Value::Object(report), all))
}

fn argmax(v: &[f32]) -> usize {
    v.iter()
        .enumerate()
        .fold((0, f32::NEG_INFINITY), |(bi, bv), (i, &x)| {
            if x > bv { (i, x) } else { (bi, bv) }
        })
        .0
}

fn run(args: &[String]) -> Result<(Value, bool), (String, u8)> {
    let mut weights_path = None;
    let mut golden_path = None;
    let mut native_out = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--weights" => weights_path = it.next().cloned(),
            "--golden" => golden_path = it.next().cloned(),
            "--native-out" => native_out = it.next().cloned(),
            other => return Err((format!("unknown argument {other}"), 2)),
        }
    }
    let (Some(wp), Some(gp)) = (weights_path, golden_path) else {
        return Err((
            "usage: net_golden --weights <file> --golden <file> [--native-out <file>]".into(),
            2,
        ));
    };
    let wbytes = std::fs::read(&wp).map_err(|e| (format!("{wp}: {e}"), 2))?;
    let net = Network::from_bytes(&wbytes).map_err(|e| (format!("{wp}: {e}"), 2))?;
    let file = weights::parse(&wbytes).map_err(|e| (e.to_string(), 2))?;
    let is_f16 = file.tensors.values().all(|t| t.dtype() == Dtype::F16);
    let g = load_golden(&std::fs::read(&gp).map_err(|e| (format!("{gp}: {e}"), 2))?)
        .map_err(|e| (e, 2))?;
    let mut tokens16 = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
    let mut outs = Vec::with_capacity(g.n);
    for s in 0..g.n {
        for (dst, &src) in tokens16
            .iter_mut()
            .zip(&g.tokens[s * MAX_TOKENS * TOKEN_FIELDS..(s + 1) * MAX_TOKENS * TOKEN_FIELDS])
        {
            *dst = src as i16;
        }
        let state = &g.state[s * STATE_FEATURES..(s + 1) * STATE_FEATURES];
        let mask: Vec<bool> = g.mask[s * N_ACTIONS..(s + 1) * N_ACTIONS]
            .iter()
            .map(|&m| m != 0)
            .collect();
        let out = net
            .forward_prefix(&tokens16, g.n_tokens[s] as usize, state, &mask)
            .map_err(|e| (format!("state {s}: {e}"), 2))?;
        outs.push(out);
    }
    if let Some(path) = native_out {
        let mut tensors = Vec::new();
        for name in OUTPUTS {
            let values: Vec<f32> = outs
                .iter()
                .flat_map(|o| field(o, name).iter().copied())
                .collect();
            let width = values.len() / g.n.max(1);
            tensors.push((
                format!("native.{name}"),
                Tensor::f32(vec![g.n, width], values),
            ));
        }
        std::fs::write(&path, weights::write(&tensors, &BTreeMap::new()))
            .map_err(|e| (format!("{path}: {e}"), 2))?;
    }
    let mut report = serde_json::Map::new();
    report.insert("weights".into(), json!(wp));
    report.insert(
        "kind".into(),
        json!(format!("{:?}", net.kind()).to_lowercase()),
    );
    report.insert("dtype".into(), json!(if is_f16 { "f16" } else { "f32" }));
    report.insert("states".into(), json!(g.n));
    report.insert("limits".into(), json!(g.limits.name()));
    let ok;
    if is_f16 {
        let (same, a) = compare(&outs, &g, "ref16").map_err(|e| (e, 1))?;
        let (vs32, b) = compare(&outs, &g, "ref32").map_err(|e| (e, 1))?;
        // Criterion 21: the most likely action and the probabilities against f32.
        let ref_logits = &g.refs["ref32.logits"];
        let mut same_action = 0usize;
        let mut prob_diff = 0f64;
        for (s, out) in outs.iter().enumerate() {
            let r = &ref_logits[s * N_ACTIONS..(s + 1) * N_ACTIONS];
            same_action += usize::from(argmax(&out.logits) == argmax(r));
            for (p, q) in masked_softmax(&out.logits).iter().zip(masked_softmax(r)) {
                prob_diff = prob_diff.max((f64::from(*p) - f64::from(q)).abs());
            }
        }
        let share = same_action as f64 / g.n as f64;
        ok = passes(g.limits, true, a, b, share);
        report.insert("criterion_20_vs_ref16".into(), same);
        report.insert("criterion_20_largest".into(), json!(a.absolute));
        report.insert("criterion_20_largest_relative".into(), json!(a.relative));
        report.insert("criterion_21_vs_ref32".into(), vs32);
        report.insert("criterion_21_largest".into(), json!(b.absolute));
        report.insert("criterion_21_largest_relative".into(), json!(b.relative));
        report.insert("criterion_21_same_action_share".into(), json!(share));
        report.insert(
            "criterion_21_largest_probability_diff".into(),
            json!(prob_diff),
        );
    } else {
        let (vs32, a) = compare(&outs, &g, "ref32").map_err(|e| (e, 1))?;
        ok = passes(g.limits, false, a, Worst::default(), 1.0);
        report.insert("criterion_19_vs_ref32".into(), vs32);
        report.insert("criterion_19_largest".into(), json!(a.absolute));
        report.insert("criterion_19_largest_relative".into(), json!(a.relative));
    }
    report.insert("passed".into(), json!(ok));
    Ok((Value::Object(report), ok))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok((report, ok)) => {
            println!("{}", serde_json::to_string_pretty(&report).expect("JSON"));
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err((message, code)) => {
            eprintln!("{message}");
            ExitCode::from(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worst(absolute: f64, relative: f64) -> Worst {
        Worst { absolute, relative }
    }

    #[test]
    fn d186_the_golden_file_names_its_limits_and_none_means_strict() {
        let mut meta = BTreeMap::new();
        assert_eq!(Limits::of(&meta), Ok(Limits::Strict));
        meta.insert("limits".to_string(), "release".to_string());
        assert_eq!(Limits::of(&meta), Ok(Limits::Release));
        meta.insert("limits".to_string(), "strict".to_string());
        assert_eq!(Limits::of(&meta), Ok(Limits::Strict));
        meta.insert("limits".to_string(), "loose".to_string());
        assert!(Limits::of(&meta).is_err());
    }

    #[test]
    fn c19_c20_strict_is_1e_4_absolute_and_release_is_2e_3_relative() {
        let none = Worst::default();
        assert!(passes(Limits::Strict, false, worst(1e-4, 1e-4), none, 1.0));
        assert!(!passes(
            Limits::Strict,
            false,
            worst(1.5e-4, 1e-5),
            none,
            1.0
        ));
        // The measured release (D187): 2.45e-3 absolute on q of 69, 1.18e-3 relative.
        assert!(passes(
            Limits::Release,
            false,
            worst(2.45e-3, 1.18e-3),
            none,
            1.0
        ));
        assert!(passes(Limits::Release, false, worst(1.0, 2e-3), none, 1.0));
        assert!(!passes(
            Limits::Release,
            false,
            worst(2.5e-3, 2.1e-3),
            none,
            1.0
        ));
        assert!(!passes(
            Limits::Release,
            false,
            worst(0.0, f64::INFINITY),
            none,
            1.0
        ));
    }

    #[test]
    fn c21_strict_is_1e_2_absolute_and_release_is_the_same_action_in_99_9_percent() {
        let fine = worst(1e-5, 1e-5);
        assert!(passes(Limits::Strict, true, fine, worst(1e-2, 1e-3), 0.5));
        assert!(!passes(Limits::Strict, true, fine, worst(2e-2, 1e-3), 1.0));
        assert!(!passes(
            Limits::Strict,
            true,
            worst(2e-4, 1e-5),
            worst(1e-3, 1e-3),
            1.0
        ));
        // The measured release: q moves by 0.86, the action stays in 99.98%.
        assert!(passes(
            Limits::Release,
            true,
            fine,
            worst(0.86, 0.2),
            0.9998
        ));
        assert!(passes(Limits::Release, true, fine, worst(0.86, 0.2), 0.999));
        assert!(!passes(
            Limits::Release,
            true,
            fine,
            worst(0.86, 0.2),
            0.998
        ));
        assert!(!passes(
            Limits::Release,
            true,
            worst(1e-2, 2.5e-3),
            worst(0.0, 0.0),
            1.0
        ));
    }
}
