//! Spec 037, criterion 10: the value of the model's new actions,
//! odprti berač and the raise to barvni valat. Switch-on self-play of the
//! model (most likely everywhere) collects up to `--per-action` decisions
//! of each; each is played out on the true cards with the action and with
//! the model's most likely other action, the rest by the model
//! (`tarok_bots::new_action_value`). Output: per action the count and the
//! mean paired difference in the seat's reward × 50, with a 95% interval.
//!
//! Run (cmd, from `src\bots`, release build; half the cores, D232):
//!
//! ```text
//! set RAYON_NUM_THREADS=6
//! target\release\new_action_value --model <model.safetensors> --label <name> --seed 37010 --out results\eval\<name>\new-action-value.json
//! ```
//!
//! With `--bid <contract>` and `--rules <preset or spec>` it measures that
//! contract's bid instead (spec 039, criterion 3a), for example
//! `--bid berac --rules default`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use tarok_bots::Model;
use tarok_bots::new_action_value::{Limits, ModelPlayer, Setup, report_in};
use tarok_engine::{Contract, Rules};

const USAGE: &str = "usage: new_action_value --model <file> --label <name> --seed <n> --out <file.json> [--per-action <n, default 500>] [--deals <max self-play deals, default 2000000>] [--hours <cap, default 6>] [--bid <contract> --rules <preset or spec>]";

/// A contract by the name the engine gives it, in any case: `berac`.
fn contract_of(text: &str) -> Option<Contract> {
    Contract::ALL
        .into_iter()
        .find(|c| format!("{c:?}").eq_ignore_ascii_case(text))
}

fn rules_of(text: &str) -> Option<Rules> {
    Rules::preset(text).or_else(|| Rules::parse(text).ok())
}

fn load(path: &Path) -> Result<Arc<Model>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Model::from_bytes(&bytes)
        .map(Arc::new)
        .map_err(|e| format!("{e:?}"))
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut model, mut label, mut seed, mut out) = (None, None, None, None);
    let (mut bid, mut rules) = (None, None);
    let mut limits = Limits {
        per_action: 500,
        max_deals: 2_000_000,
        cap: Duration::from_secs(6 * 3600),
        batch: 256,
    };
    while let Some(flag) = args.next() {
        let ok = match (flag.as_str(), args.next()) {
            ("--model", Some(v)) => {
                model = Some(PathBuf::from(v));
                true
            }
            ("--label", Some(v)) => {
                label = Some(v);
                true
            }
            ("--seed", Some(v)) => {
                seed = v.parse::<u64>().ok();
                seed.is_some()
            }
            ("--out", Some(v)) => {
                out = Some(PathBuf::from(v));
                true
            }
            ("--per-action", Some(v)) => v.parse().map(|n| limits.per_action = n).is_ok(),
            ("--deals", Some(v)) => v.parse().map(|n| limits.max_deals = n).is_ok(),
            ("--hours", Some(v)) => v
                .parse::<f64>()
                .ok()
                .filter(|h| *h > 0.0)
                .map(|h| limits.cap = Duration::from_secs_f64(h * 3600.0))
                .is_some(),
            ("--bid", Some(v)) => {
                bid = contract_of(&v);
                bid.is_some()
            }
            ("--rules", Some(v)) => {
                rules = rules_of(&v);
                rules.is_some()
            }
            _ => false,
        };
        if !ok {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    let (Some(model), Some(label), Some(seed), Some(out)) = (model, label, seed, out) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let setup = match (bid, rules) {
        (None, None) => Setup::new_contracts(),
        (Some(c), Some(r)) => Setup::bid(c, r),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let model = match load(&model) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let start = std::time::Instant::now();
    let f = report_in(&ModelPlayer(model), &setup, &label, seed, limits);
    eprintln!(
        "{} deals in {:.0} s: {}",
        f["deals"],
        start.elapsed().as_secs_f64(),
        f["per_action"]
    );
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&out, serde_json::to_string_pretty(&f).expect("json")) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
