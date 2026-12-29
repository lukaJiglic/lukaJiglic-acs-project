//! Plays the deals the belief network learns from (spec 044, criterion 7).
//! From `src\bots`:
//!
//! ```text
//! cargo run --release --bin belief_deals -- MODELS SET OUT BASE_SEED COUNT THREADS
//! ```
//!
//! MODELS is the folder `models`: the agent is `tarok-c5`, the older ones
//! `tarok-c1` to `tarok-c4`; `wide` has `tarok-c6` as well. SET is `mixed`,
//! `stranger` or `wide`. The deals are
//! written in parts of 1,000, `OUT\part-NNNNNNN.bin`. A part that is there
//! already is kept, so a stopped run goes on where it stopped, and a run
//! with a larger COUNT adds to a smaller one.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use rayon::prelude::*;
use tarok_bots::Model;
use tarok_bots::belief_deals::{BeliefDeal, Players, Set, play_deal, write_part};

const USAGE: &str = "usage: belief_deals MODELS mixed|stranger|wide OUT BASE_SEED COUNT THREADS";
const CHUNK: u64 = 1_000;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 6 {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let number = |i: usize| -> u64 { args[i].parse().expect(USAGE) };
    let set = Set::parse(&args[1]).expect(USAGE);
    let (base, count, threads) = (number(3), number(4), number(5));
    assert!(
        count.is_multiple_of(CHUNK),
        "COUNT is a multiple of {CHUNK}"
    );
    let load = |name: &str| {
        let path = PathBuf::from(&args[0]).join(name).join("model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let model = Model::from_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        Arc::new(model.with_home_suits())
    };
    let players = Players {
        agent: load("tarok-c5"),
        older: ["tarok-c1", "tarok-c2", "tarok-c3", "tarok-c4"].map(load),
        latest: load("tarok-c6"),
    };
    let out = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&out).expect("the output folder");
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads as usize)
        .build_global()
        .expect("the thread pool");
    for start in (0..count).step_by(CHUNK as usize) {
        let path = out.join(format!("part-{start:07}.bin"));
        if path.exists() {
            continue;
        }
        let t = Instant::now();
        let deals: Vec<(u32, BeliefDeal)> = (start..start + CHUNK)
            .into_par_iter()
            .map(|i| (i as u32, play_deal(&players, set, base, i)))
            .collect();
        let mut bytes = Vec::new();
        write_part(&deals, &mut bytes);
        let part = path.with_extension("tmp");
        std::fs::write(&part, &bytes).expect("the part file");
        std::fs::rename(&part, &path).expect("the part file in place");
        println!(
            "deals {start}..{}: {:.0} s",
            start + CHUNK,
            t.elapsed().as_secs_f64()
        );
    }
    ExitCode::SUCCESS
}
