//! The labels of spec 043, written on the processor. From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin bid_labels -- MODEL OUT BASE_SEED ROWS THREADS [CHUNK]
//! ```
//!
//! Deal `i` is `arena::deal_of(BASE_SEED, i)` under the Default rules.
//! Parts of `CHUNK` deals (1,000 by default) are written,
//! `OUT\part-NNNNNNN.bin`, named by their first deal, until they hold
//! `ROWS` rows or more. A part that is there already is kept and counted,
//! so a stopped run goes on where it stopped. Each part is the same for any
//! number of threads: the deals are independent and are written in their
//! order.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use rayon::prelude::*;
use tarok_bots::Model;
use tarok_bots::arena::deal_of;
use tarok_bots::bid_labels::{BidDeal, HEADER_BYTES, MAGIC, bid_deal, pick_stream, write_part};

const USAGE: &str = "usage: bid_labels MODEL OUT BASE_SEED ROWS THREADS [CHUNK]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let numbers: Option<Vec<u64>> = args.iter().skip(2).map(|a| a.parse().ok()).collect();
    let Some(numbers) = numbers.filter(|n| (3..=4).contains(&n.len())) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let (base, want, threads) = (numbers[0], numbers[1], numbers[2]);
    let chunk = numbers.get(3).copied().unwrap_or(1_000);
    let bytes = std::fs::read(&args[0]).expect("the model file");
    let model = Arc::new(
        Model::from_bytes(&bytes)
            .expect("a model")
            .with_home_suits(),
    );
    let out = PathBuf::from(&args[1]);
    std::fs::create_dir_all(&out).expect("the output folder");
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads as usize)
        .build_global()
        .expect("the thread pool");
    let (mut start, mut rows) = (0, 0);
    while rows < want {
        let path = out.join(format!("part-{start:07}.bin"));
        if path.exists() {
            let there = std::fs::read(&path).expect("a part");
            assert_eq!(&there[..4], MAGIC, "{}: not a part", path.display());
            let number = |at: usize| u32::from_le_bytes(there[at..at + 4].try_into().unwrap());
            assert_eq!(
                u64::from(number(HEADER_BYTES - 8)),
                chunk,
                "{}: a part of another size",
                path.display()
            );
            rows += u64::from(number(HEADER_BYTES - 4));
            println!("{} is there, kept", path.display());
            start += chunk;
            continue;
        }
        let t = Instant::now();
        let deals: Vec<(u32, BidDeal)> = (start..start + chunk)
            .into_par_iter()
            .filter_map(|i| {
                let (seed, _, dealer) = deal_of(base, i);
                let d = bid_deal(&model, seed, dealer, pick_stream(base, i))?;
                Some((i as u32, d))
            })
            .collect();
        let mut bytes = Vec::new();
        write_part(chunk as u32, &deals, &mut bytes);
        let part = path.with_extension("tmp");
        std::fs::write(&part, &bytes).expect("the part file");
        std::fs::rename(&part, &path).expect("the part file in place");
        rows += deals.len() as u64;
        let played: usize = deals.iter().map(|(_, d)| d.tried.len()).sum();
        println!(
            "deals {start}..{}: {} rows, {played} deals played, {:.0} s; {rows} rows in all",
            start + chunk,
            deals.len(),
            t.elapsed().as_secs_f64()
        );
        start += chunk;
    }
    ExitCode::SUCCESS
}
