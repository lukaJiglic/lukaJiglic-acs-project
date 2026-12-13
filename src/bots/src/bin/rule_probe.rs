//! The rule probe of spec 036 (criterion 20): per toggle and phase, the
//! share of positions whose most likely action changes when only that
//! toggle's rule inputs change. See `src/rule_probe.rs`.
//!
//! Run (cmd, from `src\bots`, release build):
//!
//! ```text
//! target\release\rule_probe --model ..\..\models\tarok-c2\model.safetensors --label tarok-c2 --positions 2000 --seed 36201 --out results\eval\tarok-c2\rule-probe.json
//! ```
//!
//! Options: `--max-deals N` (default 100 times `--positions`), `--threads N`
//! (default: all cores), `--overwrite`.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use tarok_bots::Model;
use tarok_bots::rule_probe::{Settings, probe};

const USAGE: &str = "usage: rule_probe --model <file> --label <name> --positions <n> --seed <n> --out <file.json> [--max-deals N] [--threads N] [--overwrite]";

struct Args {
    model: PathBuf,
    label: String,
    settings: Settings,
    out: PathBuf,
    threads: usize,
    overwrite: bool,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let (mut model, mut label, mut positions, mut seed, mut out) = (None, None, None, None, None);
    let mut max_deals = None;
    let mut threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut overwrite = false;
    while let Some(flag) = args.next() {
        if flag == "--overwrite" {
            overwrite = true;
            continue;
        }
        let value = args.next().ok_or(format!("{flag} needs a value"))?;
        let number = |v: &str| v.parse::<u64>().map_err(|e| format!("{flag}: {e}"));
        match flag.as_str() {
            "--model" => model = Some(PathBuf::from(value)),
            "--label" => label = Some(value),
            "--positions" => positions = Some(number(&value)? as usize),
            "--seed" => seed = Some(number(&value)?),
            "--out" => out = Some(PathBuf::from(value)),
            "--max-deals" => max_deals = Some(number(&value)?),
            "--threads" => threads = number(&value)? as usize,
            other => return Err(format!("unknown option {other}")),
        }
    }
    let positions = positions.ok_or("--positions is missing")?;
    Ok(Args {
        model: model.ok_or("--model is missing")?,
        label: label.ok_or("--label is missing")?,
        settings: Settings {
            positions,
            seed: seed.ok_or("--seed is missing")?,
            max_deals: max_deals.unwrap_or(100 * positions as u64),
        },
        out: out.ok_or("--out is missing")?,
        threads,
        overwrite,
    })
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if args.out.exists() && !args.overwrite {
        eprintln!("{} exists; pass --overwrite", args.out.display());
        return ExitCode::from(1);
    }
    let model = match std::fs::read(&args.model)
        .map_err(|e| e.to_string())
        .and_then(|b| Model::from_bytes(&b).map_err(|e| e.to_string()))
    {
        Ok(m) => Arc::new(m),
        Err(e) => {
            eprintln!("{}: {e}", args.model.display());
            return ExitCode::from(2);
        }
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(args.threads.max(1))
        .build()
        .expect("a thread pool");
    let start = std::time::Instant::now();
    let out = pool.install(|| probe(&model, &args.label, &args.settings));
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "rule probe: {}, seed {}, {} deals played, {} threads, {seconds:.1} s",
        args.label, args.settings.seed, out["deals_played"], args.threads
    );
    println!("positions per phase: {}", out["positions"]);
    for t in out["toggles"].as_array().expect("toggles") {
        let cells: Vec<String> = t["changed"]
            .as_object()
            .expect("phases")
            .iter()
            .map(|(phase, share)| format!("{phase} {:.1}%", 100.0 * share.as_f64().unwrap_or(0.0)))
            .collect();
        println!(
            "  {:<4} {}",
            t["toggle"].as_str().unwrap_or(""),
            cells.join(", ")
        );
    }
    println!("  S31 solo brez bids: {}", out["s31"]);
    if let Some(dir) = args.out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = serde_json::to_string_pretty(&out).expect("json");
    if let Err(e) = std::fs::write(&args.out, text) {
        eprintln!("{}: {e}", args.out.display());
        return ExitCode::from(1);
    }
    println!("written: {}", args.out.display());
    ExitCode::SUCCESS
}
