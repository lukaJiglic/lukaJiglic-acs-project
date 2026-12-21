//! Spec 043, criterion 6: which contracts a network declares, by the taroks
//! of the declarer. The network bids for all four seats; no card is
//! played. From `src\bots`:
//!
//! ```text
//! cargo run --release --features arena --bin bid_count -- MODEL BASE_SEED DEALS
//! ```
//!
//! Deal `i` is `arena::deal_of(BASE_SEED, i)` under the Default rules.

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::sync::Arc;

use rayon::prelude::*;
use tarok_bots::Model;
use tarok_bots::arena::deal_of;
use tarok_bots::bid_labels::{Declared, declared};
use tarok_engine::Contract;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let numbers: Option<Vec<u64>> = args.iter().skip(1).map(|a| a.parse().ok()).collect();
    let Some(&[base, deals]) = numbers.as_deref() else {
        eprintln!("usage: bid_count MODEL BASE_SEED DEALS");
        return ExitCode::from(2);
    };
    let bytes = std::fs::read(&args[0]).expect("the model file");
    let model = Arc::new(
        Model::from_bytes(&bytes)
            .expect("a model")
            .with_home_suits(),
    );
    let all: Vec<Declared> = (0..deals)
        .into_par_iter()
        .map(|i| {
            let (seed, _, dealer) = deal_of(base, i);
            declared(&model, seed, dealer)
        })
        .collect();
    let mut table: BTreeMap<usize, [u32; 13]> = BTreeMap::new();
    for d in &all {
        let taroks = d.declarer.map_or(0, |(_, t)| t as usize);
        table.entry(d.contract.index()).or_default()[taroks] += 1;
    }
    println!("{deals} deals, base seed {base}; columns: the declarer's taroks, 0 to 12");
    for (index, row) in &table {
        let sum: u32 = row.iter().sum();
        println!(
            "{:<16} {sum:>6}  {row:?}",
            format!("{:?}", Contract::ALL[*index])
        );
    }
    let few: Vec<&Declared> = all
        .iter()
        .filter(|d| d.contract == Contract::Ena && d.declarer.is_some_and(|(_, t)| t <= 3))
        .collect();
    println!("ena with at most 3 taroks: {}", few.len());
    let forced = few.iter().filter(|d| d.passes_first == 3).count();
    let alone = few
        .iter()
        .filter(|d| d.passes_first < 3 && d.bids == 1)
        .count();
    let over = few.len() - forced - alone;
    println!(
        "  of these: forehand after three passes {forced}, the only bid {alone}, over another bid {over}"
    );
    let all_forced = all.iter().filter(|d| d.passes_first == 3).count();
    println!("deals where forehand had to name a contract: {all_forced}");
    ExitCode::SUCCESS
}
