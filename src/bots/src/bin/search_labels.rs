//! The labels of spec 042, written on the processor. From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin search_labels -- MODEL OUT BASE_SEED FIRST COUNT THREADS [CHUNK [CONTRACT]]
//! ```
//!
//! Deal `i` is `arena::deal_of(BASE_SEED, i)` under the Default rules. The
//! deals `FIRST .. FIRST + COUNT` are written in parts of `CHUNK` deals
//! (1,000 by default), `OUT\part-NNNNNNN.bin`, named by their first deal.
//! A part that is there already is kept, so a stopped run goes on where it
//! stopped. Each part is the same for any number of threads: the deals are
//! independent and are written in their order. CONTRACT is `natural` (the
//! default), `klop` or `berac`: the set contracts of
//! `tarok_bots::side_table` (D338).

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use rayon::prelude::*;
use tarok_bots::Model;
use tarok_bots::labels::{LabelledDeal, deal_stream, label_deal, write_part};
use tarok_bots::side_table::{Mode, set_deal};
use tarok_engine::Rules;

const USAGE: &str =
    "usage: search_labels MODEL OUT BASE_SEED FIRST COUNT THREADS [CHUNK [CONTRACT]]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !(6..=8).contains(&args.len()) {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let number = |i: usize| -> u64 {
        args[i].parse().unwrap_or_else(|_| {
            eprintln!("{USAGE}");
            std::process::exit(2)
        })
    };
    let (base, first, count, threads) = (number(2), number(3), number(4), number(5));
    let chunk = if args.len() >= 7 { number(6) } else { 1_000 };
    let mode = Mode::parse(args.get(7).map_or("natural", String::as_str)).expect("a contract");
    let bytes = std::fs::read(&args[0]).expect("the model file");
    let model = Model::from_bytes(&bytes)
        .expect("a model")
        .with_home_suits();
    let out = PathBuf::from(&args[1]);
    std::fs::create_dir_all(&out).expect("the output folder");
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads as usize)
        .build_global()
        .expect("the thread pool");
    let end = first + count;
    let mut start = first;
    while start < end {
        let stop = (start + chunk).min(end);
        let path = out.join(format!("part-{start:07}.bin"));
        if path.exists() {
            println!("{} is there, kept", path.display());
            start = stop;
            continue;
        }
        let t = Instant::now();
        let deals: Vec<(u32, LabelledDeal)> = (start..stop)
            .into_par_iter()
            .map(|i| {
                let (seed, dealer, contract) = set_deal(base, i, mode);
                let stream = deal_stream(base, i);
                let d = label_deal(&model, seed, contract, dealer, Rules::DEFAULT, stream);
                (i as u32, d)
            })
            .collect();
        let mut bytes = Vec::new();
        write_part(&deals, &mut bytes);
        let part = path.with_extension("tmp");
        std::fs::write(&part, &bytes).expect("the part file");
        std::fs::rename(&part, &path).expect("the part file in place");
        let rows: usize = deals.iter().map(|(_, d)| d.rows.len()).sum();
        let drawless: usize = deals.iter().map(|(_, d)| d.drawless).sum();
        let own: usize = deals
            .iter()
            .map(|(_, d)| d.rows.iter().filter(|r| r.own).count())
            .sum();
        println!(
            "deals {start}..{stop}: {rows} rows ({own} the network's own), {drawless} without a draw, {:.0} s",
            t.elapsed().as_secs_f64()
        );
        start = stop;
    }
    ExitCode::SUCCESS
}
