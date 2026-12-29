//! The tool of the lessons (spec 028, criteria 1 to 4). Run it from
//! `src\bots` (cmd, release build):
//!
//! ```text
//! cargo run --release --bin lessons -- find --seed 28001 --deals 0:2000 --topics counting,king,mond --draws 128 --check 512 --agent 64 --threads 6 --out candidates.json
//! cargo run --release --bin lessons -- check ..\app\src\lessons\stetje.json
//! ```
//!
//! `find` writes the candidates of self-play and prints how many each topic
//! has. `check` replays lesson files and lists the steps that the shipped
//! model no longer plays; `--model NAME` asks another model of `models\`.
//! The exit code is 1 if a file is wrong or a step has no support.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use tarok_bots::Model;
use tarok_bots::lessons::{Finder, SHIPPED, Topic, read_lesson, support};

const USAGE: &str = "usage: lessons find --seed N --deals A:B --topics a,b --draws N --check N --agent N --threads N --out FILE\n       lessons check [--model NAME] FILE...";

fn load(name: &str) -> Result<Arc<Model>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models")
        .join(name)
        .join("model.safetensors");
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let model = Model::from_bytes(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    let model = model.with_home_suits();
    // The release's belief network beside it (spec 054).
    let beside = path.with_file_name("belief.safetensors");
    if !beside.is_file() {
        return Ok(Arc::new(model));
    }
    let bytes = std::fs::read(&beside).map_err(|e| format!("{}: {e}", beside.display()))?;
    let model = (model.with_belief(&bytes)).map_err(|e| format!("{}: {e}", beside.display()))?;
    Ok(Arc::new(model))
}

fn find(args: &[String]) -> Result<bool, String> {
    let (mut seed, mut deals, mut topics, mut draws) = (None, None, None, None);
    let (mut check, mut agent, mut threads, mut out) = (None, None, None, None);
    for pair in args.chunks(2) {
        let [flag, v] = pair else {
            return Err(USAGE.into());
        };
        match flag.as_str() {
            "--seed" => seed = v.parse::<u64>().ok(),
            "--deals" => {
                deals = v
                    .split_once(':')
                    .and_then(|(a, b)| Some(a.parse::<u64>().ok()?..b.parse::<u64>().ok()?));
            }
            "--topics" => {
                topics = v
                    .split(',')
                    .map(Topic::from_name)
                    .collect::<Option<Vec<_>>>();
            }
            "--draws" => draws = v.parse::<u16>().ok().filter(|&n| n > 0),
            "--check" => check = v.parse::<usize>().ok().filter(|&n| n > 1),
            "--agent" => agent = v.parse::<usize>().ok().filter(|&n| n > 1),
            "--threads" => threads = v.parse::<usize>().ok(),
            "--out" => out = Some(PathBuf::from(v)),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(seed), Some(deals), Some(topics), Some(draws)) = (seed, deals, topics, draws) else {
        return Err(USAGE.into());
    };
    let (Some(check), Some(agent), Some(threads), Some(out)) = (check, agent, threads, out) else {
        return Err(USAGE.into());
    };
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()
        .map_err(|e| e.to_string())?;
    let finder = Finder {
        shipped: load(SHIPPED)?,
        also: vec![load("tarok-c1")?, load("tarok-c3")?],
        topics,
        seed,
        play_draws: usize::from(draws),
        check_draws: check,
        agent_draws: agent,
    };
    let found = finder.run(deals);
    let mut text = serde_json::to_string(&found.to_json()).expect("JSON");
    text.push('\n');
    std::fs::write(&out, text).map_err(|e| format!("{}: {e}", out.display()))?;
    for &topic in &finder.topics {
        let of: Vec<&str> = found
            .candidates
            .iter()
            .filter(|c| c.topic == topic)
            .map(|c| c.kind)
            .collect();
        println!("{}: {} candidates", topic.name(), of.len());
        let mut kinds = of.clone();
        kinds.sort_unstable();
        kinds.dedup();
        for kind in kinds {
            println!("  {kind}: {}", of.iter().filter(|&&k| k == kind).count());
        }
    }
    Ok(true)
}

fn check(args: &[String]) -> Result<bool, String> {
    let (name, files) = match args {
        [flag, name, files @ ..] if flag == "--model" => (name.as_str(), files),
        files => (SHIPPED, files),
    };
    if files.is_empty() {
        return Err(USAGE.into());
    }
    let model = load(name)?;
    let mut good = true;
    for file in files {
        let read = std::fs::read_to_string(file)
            .map_err(|e| e.to_string())
            .and_then(|text| read_lesson(&text));
        let lesson = match read {
            Ok(lesson) => lesson,
            Err(why) => {
                println!("{file}: {why}");
                good = false;
                continue;
            }
        };
        println!(
            "{file}: {} deals, {} steps",
            lesson.deals.len(),
            lesson.steps()
        );
        for s in support(&lesson, &model)?.iter().filter(|s| !s.holds()) {
            good = false;
            println!(
                "  deal {}, decision {}: taught {:?}, {name} plays {:?} (share of the taught move {:.2})",
                s.deal + 1,
                s.decision,
                s.taught,
                s.plays,
                s.share
            );
        }
    }
    Ok(good)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.split_first() {
        Some((verb, rest)) if verb == "find" => find(rest),
        Some((verb, rest)) if verb == "check" => check(rest),
        _ => Err(USAGE.into()),
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(why) => {
            eprintln!("{why}");
            ExitCode::from(2)
        }
    }
}
