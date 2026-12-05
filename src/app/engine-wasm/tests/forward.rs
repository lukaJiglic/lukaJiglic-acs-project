//! Spec 020, criteria 28 and 30, the native side: the agent of the module
//! gives the engine's outputs; the games of criterion 30 replay to the same
//! actions, records, entries and encoding arrays as Python wrote them.
//!
//! The games file is written by `python -m tarok_train.golden --games N`
//! into `TAROK_GOLDEN_DIR` (forward.yml). Without it that test is skipped and
//! says so; with `TAROK_REQUIRE_GOLDEN=1` a missing file fails.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};
use tarok_engine::encode::{MAX_TOKENS, N_ACTIONS, STATE_FEATURES, TOKEN_FIELDS};
use tarok_engine::net::{self, Sizes, Tensor, weights};
use tarok_engine::record::Record;
use tarok_engine::{Action, Deal, Game, Phase, Seat};
use tarok_wasm::agent::{self, Model, OUTPUT_LEN};

const MASK: u64 = u64::MAX;

fn splitmix64(z: u64) -> u64 {
    let mut z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Criterion 16's action function, as `golden.choose` in Python.
fn choose(seed: u64, game: u64, decision: u64, legal: &[usize]) -> usize {
    const LOW_BIDS: [usize; 4] = [0, 2, 3, 4];
    let mut pool: Vec<usize> = legal.to_vec();
    if game % 2 == 1 && legal.iter().any(|s| LOW_BIDS.contains(s)) {
        pool.retain(|s| LOW_BIDS.contains(s) || *s >= 13);
    }
    let r = splitmix64(seed.wrapping_add(game << 20).wrapping_add(decision) & MASK);
    pool[(r % pool.len() as u64) as usize]
}

fn arrays_bytes(o: &agent::Observation) -> Vec<u8> {
    let mut b =
        Vec::with_capacity(MAX_TOKENS * TOKEN_FIELDS * 2 + 4 + STATE_FEATURES * 4 + N_ACTIONS);
    for t in &o.tokens {
        b.extend_from_slice(&t.to_le_bytes());
    }
    b.extend_from_slice(&(o.n_tokens as u32).to_le_bytes());
    for s in &o.state {
        b.extend_from_slice(&s.to_le_bytes());
    }
    b.extend(o.mask.iter().map(|&m| u8::from(m)));
    b
}

fn small_weights() -> Vec<u8> {
    let sizes = Sizes::Transformer {
        width: 16,
        layers: 1,
        heads: 2,
        feed_forward: 16,
    };
    let tensors: Vec<(String, Tensor)> = net::expected_tensors(&sizes)
        .into_iter()
        .enumerate()
        .map(|(i, (name, shape))| {
            let n: usize = shape.iter().product();
            let v = (0..n)
                .map(|j| {
                    ((splitmix64((i * 1_000_003 + j) as u64) >> 41) as f32 / (1u64 << 23) as f32
                        - 1.0)
                        * 0.2
                })
                .collect();
            (name, Tensor::f32(shape, v))
        })
        .collect();
    weights::write(
        &tensors,
        &net::metadata_for(&sizes, "test", 0, &"0".repeat(64)),
    )
}

#[test]
fn c28_the_agent_gives_the_engines_outputs_packed_and_its_cache_equals_the_prefix() {
    let bytes = small_weights();
    let model = Model::from_bytes(&bytes).unwrap();
    let engine = net::Network::from_bytes(&bytes).unwrap();
    let mut seats: Vec<_> = (0..4).map(|_| model.new_seat()).collect();
    let mut game = Game::new(&Deal::from_seed(99), Seat::ALL[1]);
    let mut decision = 0u64;
    while game.phase() != Phase::Over {
        let seat = game.to_act().unwrap();
        let o = agent::observe(&game, seat);
        let packed = model
            .prefix(&o.tokens, o.n_tokens, &o.state, &o.mask)
            .unwrap();
        assert_eq!(packed.len(), OUTPUT_LEN);
        let direct = agent::pack(
            &engine
                .forward_prefix(&o.tokens, o.n_tokens, &o.state, &o.mask)
                .unwrap(),
        );
        assert_eq!(
            packed.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            direct.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        let cached = seats[seat.index()]
            .step(&model, &o.tokens, o.n_tokens, &o.state, &o.mask)
            .unwrap();
        assert_eq!(
            cached.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            direct.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        let legal: Vec<usize> = game.legal_actions().iter().map(|a| a.slot()).collect();
        let slot = choose(5, 0, decision, &legal);
        game.apply(Action::from_slot(slot).unwrap()).unwrap();
        decision += 1;
    }
    assert!(decision > 10);
}

#[test]
fn c30_the_games_of_python_replay_natively() {
    let Ok(dir) = std::env::var("TAROK_GOLDEN_DIR") else {
        if std::env::var("TAROK_REQUIRE_GOLDEN").as_deref() == Ok("1") {
            panic!("TAROK_GOLDEN_DIR is not set and TAROK_REQUIRE_GOLDEN=1");
        }
        eprintln!("skipped: TAROK_GOLDEN_DIR is not set");
        return;
    };
    // games.json in the folder or in one of its network subfolders.
    let root = std::path::Path::new(&dir);
    let path = std::iter::once(root.join("games.json"))
        .chain(
            std::fs::read_dir(root)
                .unwrap()
                .map(|e| e.unwrap().path().join("games.json")),
        )
        .find(|p| p.is_file())
        .unwrap_or_else(|| panic!("no games.json under {dir}"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file: serde_json::Value = serde_json::from_str(&text).unwrap();
    let seed = file["seed"].as_u64().unwrap();
    let games = file["games"].as_array().unwrap();
    assert!(games.len() >= 1000, "{}", games.len());
    let mut by_contract: BTreeMap<String, usize> = BTreeMap::new();
    for g in games {
        let n = g["game"].as_u64().unwrap();
        let deal_seed: u64 = g["deal_seed"].as_str().unwrap().parse().unwrap();
        let dealer = Seat::ALL[g["dealer"].as_u64().unwrap() as usize];
        let slots: Vec<usize> = g["slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_u64().unwrap() as usize)
            .collect();
        let mut game = Game::new(&Deal::from_seed(deal_seed), dealer);
        let mut digest = Sha256::new();
        for (d, &slot) in slots.iter().enumerate() {
            let o = agent::observe(&game, game.to_act().unwrap());
            digest.update(arrays_bytes(&o));
            let legal: Vec<usize> = game.legal_actions().iter().map(|a| a.slot()).collect();
            assert_eq!(
                choose(seed, n, d as u64, &legal),
                slot,
                "game {n}, decision {d}"
            );
            game.apply(Action::from_slot(slot).unwrap()).unwrap();
        }
        assert_eq!(game.phase(), Phase::Over, "game {n}");
        let hex: String = digest
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            hex,
            g["arrays_sha256"].as_str().unwrap(),
            "game {n}: the encoding arrays differ"
        );
        assert_eq!(
            Record::of_game(deal_seed, &game).unwrap().to_json(),
            g["record"].as_str().unwrap(),
            "game {n}: record"
        );
        let entries: Vec<i64> = game
            .score()
            .unwrap()
            .entries()
            .iter()
            .map(|&e| i64::from(e))
            .collect();
        let want: Vec<i64> = g["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e.as_i64().unwrap())
            .collect();
        assert_eq!(entries, want, "game {n}: entries");
        *by_contract
            .entry(format!("{:?}", game.public().contract()))
            .or_default() += 1;
    }
    eprintln!("{} games replayed; contracts: {by_contract:?}", games.len());
}
