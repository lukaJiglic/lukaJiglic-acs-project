//! Spec 020, criterion 35 (D111): decisions per second of the Rust forward
//! pass natively, cached, over a batch of tables on a thread pool. Reported
//! only; self-play keeps PyTorch on the GPU.
//!
//! Run (cmd, from `src\engine`):
//!
//! ```bat
//! cargo run --release --bin net_bench -- --weights <model.safetensors> --tables 512 --threads 6 --seconds 30
//! ```
//!
//! Each table plays seeded deals with random legal actions; every decision
//! runs the network for the seat to act with that seat's cache. Prints one
//! JSON object.

use std::process::ExitCode;
use std::time::Instant;

use rayon::prelude::*;
use tarok_engine::encode::{self, MAX_TOKENS, N_ACTIONS, STATE_FEATURES, TOKEN_FIELDS};
use tarok_engine::net::{Cache, Network};
use tarok_engine::{Deal, Game, Phase, Seat};

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

struct TableState {
    id: u64,
    deals: u64,
    decision: u64,
    game: Game,
    caches: Vec<Cache>,
    tokens: Vec<i16>,
    state: Vec<f32>,
    mask: Vec<bool>,
}

impl TableState {
    fn new_deal(&mut self, net: &Network) {
        let seed = splitmix(self.id.wrapping_mul(1_000_003).wrapping_add(self.deals));
        self.game = Game::new(&Deal::from_seed(seed), Seat::ALL[(self.deals % 4) as usize]);
        self.caches = (0..4).map(|_| net.new_cache()).collect();
        self.deals += 1;
    }

    /// One decision: the network for the seat to act, then a random legal action.
    fn step(&mut self, net: &Network) -> u64 {
        let seat = self.game.to_act().expect("a seat to act");
        let n = encode::write_tokens(&self.game, seat, &mut self.tokens);
        encode::write_state(&self.game, seat, &mut self.state);
        encode::write_mask(&self.game, seat, &mut self.mask);
        let out = net
            .step(
                &mut self.caches[seat.index()],
                &self.tokens,
                n,
                &self.state,
                &self.mask,
            )
            .expect("a valid observation");
        std::hint::black_box(&out);
        let legal = self.game.legal_actions();
        let pick = (splitmix(self.id ^ self.decision.wrapping_mul(0x2545_F491))
            % u64::from(legal.len())) as u32;
        self.game
            .apply(legal.nth(pick).expect("in range"))
            .expect("legal");
        self.decision += 1;
        if self.game.phase() == Phase::Over {
            self.new_deal(net);
        }
        1
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |flag: &str, default: &str| -> String {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1).cloned())
            .unwrap_or_else(|| default.to_string())
    };
    let Some(path) = args
        .iter()
        .position(|a| a == "--weights")
        .and_then(|i| args.get(i + 1))
    else {
        eprintln!("usage: net_bench --weights <file> [--tables 512] [--threads 6] [--seconds 30]");
        return ExitCode::from(2);
    };
    let tables: usize = get("--tables", "512").parse().expect("tables");
    let threads: usize = get("--threads", "6").parse().expect("threads");
    let seconds: f64 = get("--seconds", "30").parse().expect("seconds");
    let bytes = std::fs::read(path).expect("the weight file");
    let net = Network::from_bytes(&bytes).expect("a weight file");
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a pool");
    let mut states: Vec<TableState> = (0..tables as u64)
        .map(|id| {
            let mut t = TableState {
                id,
                deals: 0,
                decision: 0,
                game: Game::new(&Deal::from_seed(0), Seat::ALL[0]),
                caches: Vec::new(),
                tokens: vec![0; MAX_TOKENS * TOKEN_FIELDS],
                state: vec![0.0; STATE_FEATURES],
                mask: vec![false; N_ACTIONS],
            };
            t.new_deal(&net);
            t
        })
        .collect();
    let start = Instant::now();
    let mut decisions = 0u64;
    while start.elapsed().as_secs_f64() < seconds {
        decisions += pool.install(|| states.par_iter_mut().map(|t| t.step(&net)).sum::<u64>());
    }
    let elapsed = start.elapsed().as_secs_f64();
    let deals: u64 = states.iter().map(|t| t.deals - 1).sum();
    println!(
        "{}",
        serde_json::json!({
            "weights": path,
            "kind": format!("{:?}", net.kind()).to_lowercase(),
            "tables": tables,
            "threads": threads,
            "seconds": elapsed,
            "decisions": decisions,
            "deals_finished": deals,
            "decisions_per_second": decisions as f64 / elapsed,
        })
    );
    ExitCode::SUCCESS
}
