//! Spec 020, criteria 5 to 15: the weight file reader and the forward pass,
//! with no PyTorch. The golden comparison with PyTorch (criteria 16 to 22)
//! is `tests/golden.rs` and the `net_golden` command.
//!
//! The weight files of these tests are written here, with seeded random
//! weights, by `net::weights::write` and `net::expected_tensors`.

use std::collections::BTreeMap;

use tarok_engine::encode::{self, MAX_TOKENS, N_ACTIONS, STATE_FEATURES, TOKEN_FIELDS};
use tarok_engine::net::{
    self, Cache, Kind, NetError, Network, Sizes, Tensor,
    ops::{gelu, layer_norm, masked_softmax},
    weights,
};
use tarok_engine::{Deal, Game, Phase, Seat};

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A value in [-scale, scale) from a counter.
fn noise(seed: u64, i: u64, scale: f32) -> f32 {
    let r = splitmix(seed ^ i.wrapping_mul(0x2545_F491_4F6C_DD1D));
    ((r >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0) * scale
}

fn small_transformer() -> Sizes {
    Sizes::Transformer {
        width: 16,
        layers: 2,
        heads: 2,
        feed_forward: 32,
    }
}

fn small_mlp() -> Sizes {
    Sizes::Mlp {
        hidden: vec![24, 12],
    }
}

/// The metadata a correct file carries.
fn metadata(sizes: &Sizes) -> BTreeMap<String, String> {
    net::metadata_for(sizes, "test", 0, "0".repeat(64).as_str())
}

/// Seeded random weights for `sizes`, as F32 or F16 tensors.
fn random_tensors(sizes: &Sizes, seed: u64, f16: bool) -> Vec<(String, Tensor)> {
    net::expected_tensors(sizes)
        .into_iter()
        .enumerate()
        .map(|(t, (name, shape))| {
            let n: usize = shape.iter().product();
            // LayerNorm weights near 1, everything else small.
            let values: Vec<f32> = (0..n)
                .map(|i| {
                    let v = noise(seed + t as u64, i as u64, 0.2);
                    if name.ends_with("norm1.weight")
                        || name.ends_with("norm2.weight")
                        || name == "norm.weight"
                    {
                        1.0 + v
                    } else {
                        v
                    }
                })
                .collect();
            let tensor = if f16 {
                Tensor::f16_from_f32(shape, &values)
            } else {
                Tensor::f32(shape, values)
            };
            (name, tensor)
        })
        .collect()
}

fn file(sizes: &Sizes, seed: u64, f16: bool) -> Vec<u8> {
    weights::write(&random_tensors(sizes, seed, f16), &metadata(sizes))
}

fn network(sizes: &Sizes, seed: u64) -> Network {
    Network::from_bytes(&file(sizes, seed, false)).expect("a correct file loads")
}

/// The observation of the seat to act.
struct Obs {
    tokens: Vec<i16>,
    n: usize,
    state: Vec<f32>,
    mask: Vec<bool>,
}

fn observe(game: &Game, seat: Seat) -> Obs {
    let mut tokens = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
    let n = encode::write_tokens(game, seat, &mut tokens);
    let mut state = vec![0f32; STATE_FEATURES];
    encode::write_state(game, seat, &mut state);
    let mut mask = vec![false; N_ACTIONS];
    encode::write_mask(game, seat, &mut mask);
    Obs {
        tokens,
        n,
        state,
        mask,
    }
}

/// Plays one seeded game; calls `visit` at every decision with the game and
/// the seat to act. Actions: legal number splitmix(seed, decision) mod count.
fn play(seed: u64, mut visit: impl FnMut(&Game, Seat)) {
    let mut game = Game::new(&Deal::from_seed(seed), Seat::ALL[(seed % 4) as usize]);
    let mut decision = 0u64;
    while game.phase() != Phase::Over {
        let seat = game.to_act().expect("a seat to act");
        visit(&game, seat);
        let legal = game.legal_actions();
        let pick = (splitmix(seed ^ decision) % u64::from(legal.len())) as u32;
        game.apply(legal.nth(pick).unwrap()).unwrap();
        decision += 1;
    }
}

// ---------------------------------------------------------------------------
// Criterion 5: the reader refuses a bad file and names what is wrong.
// ---------------------------------------------------------------------------

fn refused(bytes: &[u8]) -> NetError {
    Network::from_bytes(bytes).expect_err("a bad file must be refused")
}

#[test]
fn c05_a_correct_file_of_each_kind_loads() {
    for sizes in [small_transformer(), small_mlp()] {
        for f16 in [false, true] {
            let net = Network::from_bytes(&file(&sizes, 1, f16)).unwrap();
            assert_eq!(net.sizes(), &sizes);
        }
    }
}

#[test]
fn c05_a_missing_tensor_is_named() {
    let sizes = small_transformer();
    let mut tensors = random_tensors(&sizes, 1, false);
    tensors.retain(|(name, _)| name != "blocks.1.ff2.bias");
    let error = refused(&weights::write(&tensors, &metadata(&sizes)));
    assert!(
        matches!(&error, NetError::Missing(name) if name == "blocks.1.ff2.bias"),
        "{error}"
    );
}

#[test]
fn c05_an_extra_tensor_is_named() {
    let sizes = small_mlp();
    let mut tensors = random_tensors(&sizes, 1, false);
    tensors.push((
        "critic.net.0.weight".into(),
        Tensor::f32(vec![2], vec![0.0, 0.0]),
    ));
    let error = refused(&weights::write(&tensors, &metadata(&sizes)));
    assert!(
        matches!(&error, NetError::Extra(name) if name == "critic.net.0.weight"),
        "{error}"
    );
}

#[test]
fn c05_a_wrong_shape_is_named() {
    let sizes = small_transformer();
    let mut tensors = random_tensors(&sizes, 1, false);
    for (name, tensor) in &mut tensors {
        if name == "heads.policy.weight" {
            *tensor = Tensor::f32(vec![N_ACTIONS - 1, 16], vec![0.0; (N_ACTIONS - 1) * 16]);
        }
    }
    let error = refused(&weights::write(&tensors, &metadata(&sizes)));
    assert!(
        matches!(&error, NetError::Shape { name, .. } if name == "heads.policy.weight"),
        "{error}"
    );
}

#[test]
fn c05_a_wrong_type_is_named() {
    let sizes = small_mlp();
    let mut tensors = random_tensors(&sizes, 1, false);
    for (name, tensor) in &mut tensors {
        if name == "heads.value.bias" {
            *tensor = Tensor::i32(vec![encode::N_SCORE_PARTS], vec![0; encode::N_SCORE_PARTS]);
        }
    }
    let error = refused(&weights::write(&tensors, &metadata(&sizes)));
    assert!(
        matches!(&error, NetError::Dtype { name, .. } if name == "heads.value.bias"),
        "{error}"
    );
}

/// Spec 034, criterion 3: a weight file of encoding version 1 or 2 loads
/// and says which it reads.
#[test]
fn s034_encoding_versions_1_and_2_load() {
    let sizes = small_transformer();
    let tensors = random_tensors(&sizes, 1, false);
    for version in [1u32, 2] {
        let mut meta = metadata(&sizes);
        meta.insert("encoding_version".into(), version.to_string());
        let net = Network::from_bytes(&weights::write(&tensors, &meta)).expect("loads");
        assert_eq!(net.encoding_version(), version);
    }
}

#[test]
fn c05_another_format_version_or_encoding_version_or_sizes_are_refused() {
    let sizes = small_transformer();
    let tensors = random_tensors(&sizes, 1, false);
    let cases: [(&str, &str); 6] = [
        ("format", "other-weights"),
        ("format_version", "2"),
        ("encoding_version", "3"),
        ("state_features", "1381"),
        ("token_field_sizes", "288,5,13,5,127"),
        ("actions", "161"),
    ];
    for (key, value) in cases {
        let mut meta = metadata(&sizes);
        meta.insert(key.into(), value.into());
        let error = refused(&weights::write(&tensors, &meta));
        assert!(error.to_string().contains(key), "{key}: {error}");
    }
    let mut meta = metadata(&sizes);
    meta.remove("kind");
    assert!(
        refused(&weights::write(&tensors, &meta))
            .to_string()
            .contains("kind")
    );
    assert!(matches!(refused(b"not a weight file"), NetError::Format(_)));
    assert!(matches!(refused(&[]), NetError::Format(_)));
}

// ---------------------------------------------------------------------------
// Criterion 6: an f16 file becomes f32 once, at load.
// ---------------------------------------------------------------------------

#[test]
fn c06_f16_weights_are_the_f32_of_their_halves() {
    for (bits, value) in [
        (0x3C00u16, 1.0f32),
        (0xC000, -2.0),
        (0x0001, 5.960_464_5e-8),
        (0x7BFF, 65504.0),
        (0x8000, -0.0),
        (0x3555, 0.333_251_95),
    ] {
        assert_eq!(
            weights::f16_to_f32(bits).to_bits(),
            value.to_bits(),
            "{bits:#06x}"
        );
    }
    assert!(weights::f16_to_f32(0x7C00).is_infinite());
    assert!(weights::f16_to_f32(0x7E00).is_nan());
    // The same network from f16 and from f32 rounded through f16 gives the same outputs.
    let sizes = small_mlp();
    let half = Network::from_bytes(&file(&sizes, 3, true)).unwrap();
    let rounded: Vec<(String, Tensor)> = random_tensors(&sizes, 3, true)
        .into_iter()
        .map(|(name, t)| (name, Tensor::f32(t.shape().to_vec(), t.to_f32())))
        .collect();
    let full = Network::from_bytes(&weights::write(&rounded, &metadata(&sizes))).unwrap();
    let mut seen = 0;
    for seed in 5..15 {
        play(seed, |game, seat| {
            let o = observe(game, seat);
            let a = half
                .forward_prefix(&o.tokens, o.n, &o.state, &o.mask)
                .unwrap();
            let b = full
                .forward_prefix(&o.tokens, o.n, &o.state, &o.mask)
                .unwrap();
            assert!(a.bits_equal(&b));
            seen += 1;
        });
    }
    assert!(seen > 100, "{seen}");
}

// ---------------------------------------------------------------------------
// Criterion 7: the module's dependencies.
// ---------------------------------------------------------------------------

#[test]
fn c07_the_engine_adds_only_two_libraries_and_nothing_with_threads_or_bindings() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let deps = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap()
        .split("\n[")
        .next()
        .unwrap();
    let names: Vec<&str> = deps
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split([' ', '=']).next().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "rand_chacha",
            "serde",
            "serde_json",
            "rayon",
            "libm",
            "wide"
        ],
        "{names:?}"
    );
    assert!(deps.contains("libm = \"=0.2.16\""), "{deps}");
    // D386: the second library of the criterion is `wide`.
    assert!(
        deps.contains("wide = { version = \"=1.8.0\", default-features = false }"),
        "{deps}"
    );
    for forbidden in ["pyo3", "wasm-bindgen", "safetensors", "half"] {
        assert!(!manifest.contains(forbidden), "{forbidden}");
    }
    // The module uses no thread pool and no std floating functions that differ by target.
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/net");
    for entry in std::fs::read_dir(dir).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for needle in [
            "rayon",
            ".exp()",
            ".tanh()",
            ".powf(",
            ".ln()",
            "std::thread",
        ] {
            assert!(!text.contains(needle), "{needle}");
        }
    }
}

// ---------------------------------------------------------------------------
// Criteria 10 to 12: the cached path, its limits, the outputs.
// ---------------------------------------------------------------------------

#[test]
fn c11_the_cached_path_equals_the_prefix_path_bit_for_bit_in_200_games() {
    let net = network(&small_transformer(), 7);
    let mut decisions = 0;
    for seed in 0..200u64 {
        let mut caches: Vec<Cache> = (0..4).map(|_| net.new_cache()).collect();
        play(1_000 + seed, |game, seat| {
            let o = observe(game, seat);
            let cached = net
                .step(&mut caches[seat.index()], &o.tokens, o.n, &o.state, &o.mask)
                .unwrap();
            let prefix = net
                .forward_prefix(&o.tokens, o.n, &o.state, &o.mask)
                .unwrap();
            assert!(
                cached.bits_equal(&prefix),
                "game {seed}, decision {decisions}"
            );
            decisions += 1;
        });
    }
    assert!(decisions > 5_000, "{decisions}");
}

#[test]
fn c10_truncate_and_the_limit_of_128_tokens() {
    let net = network(&small_transformer(), 8);
    let tokens = vec![1i16; MAX_TOKENS * TOKEN_FIELDS];
    let state = vec![0.5f32; STATE_FEATURES];
    let mut mask = vec![false; N_ACTIONS];
    mask[3] = true;
    let mut cache = net.new_cache();
    let at_40 = net.step(&mut cache, &tokens, 40, &state, &mask).unwrap();
    assert_eq!(cache.len(), 40);
    net.step(&mut cache, &tokens, 100, &state, &mask).unwrap();
    cache.truncate(40);
    assert_eq!(cache.len(), 40);
    let again = net.step(&mut cache, &tokens, 40, &state, &mask).unwrap();
    assert!(again.bits_equal(&at_40));
    // Truncate keeps exactly n tokens: the 41st must be computed again.
    cache.truncate(39);
    assert!(
        net.step(&mut cache, &tokens, 40, &state, &mask)
            .unwrap()
            .bits_equal(&at_40)
    );
    assert!(
        net.step(&mut cache, &tokens, MAX_TOKENS, &state, &mask)
            .is_ok()
    );
    assert!(matches!(
        net.step(&mut cache, &tokens, MAX_TOKENS + 1, &state, &mask),
        Err(NetError::Input(_))
    ));
    // A step back without truncate is refused, not answered wrongly.
    assert!(net.step(&mut cache, &tokens, 10, &state, &mask).is_err());
}

#[test]
fn c12_every_output_has_its_size_and_illegal_slots_are_minus_infinity() {
    for sizes in [small_transformer(), small_mlp()] {
        let net = network(&sizes, 9);
        play(11, |game, seat| {
            let o = observe(game, seat);
            let out = net
                .forward_prefix(&o.tokens, o.n, &o.state, &o.mask)
                .unwrap();
            assert_eq!(out.logits.len(), N_ACTIONS);
            assert_eq!(out.q.len(), N_ACTIONS);
            assert_eq!(out.value.len(), encode::N_SCORE_PARTS);
            assert_eq!(out.partner.len(), 4);
            assert_eq!(out.cards.len(), 54 * 4);
            for (slot, &legal) in o.mask.iter().enumerate() {
                if legal {
                    assert!(out.logits[slot].is_finite());
                } else {
                    assert_eq!(out.logits[slot], f32::NEG_INFINITY);
                }
            }
        });
    }
}

#[test]
fn c08_the_mlp_reads_no_tokens() {
    let net = network(&small_mlp(), 12);
    assert_eq!(net.kind(), Kind::Mlp);
    let state = vec![0.25f32; STATE_FEATURES];
    let mask = vec![true; N_ACTIONS];
    let a = net
        .forward_prefix(&vec![0i16; MAX_TOKENS * TOKEN_FIELDS], 1, &state, &mask)
        .unwrap();
    let b = net
        .forward_prefix(&vec![2i16; MAX_TOKENS * TOKEN_FIELDS], 90, &state, &mask)
        .unwrap();
    assert!(a.bits_equal(&b));
}

// ---------------------------------------------------------------------------
// Criterion 14: hand-computed values.
// ---------------------------------------------------------------------------

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + b.abs())
}

#[test]
fn c14_layer_norm_gelu_and_the_masked_softmax_by_hand() {
    let mut out = [0f32; 4];
    layer_norm(&[1.0, 2.0, 3.0, 4.0], &[1.0; 4], &[0.0; 4], 1e-5, &mut out);
    // mean 2.5, variance 1.25: (x - 2.5) / sqrt(1.25 + 1e-5)
    for (x, y) in [1.0f32, 2.0, 3.0, 4.0].iter().zip(out) {
        assert!(close(y, (x - 2.5) / (1.25f32 + 1e-5).sqrt()), "{y}");
    }
    layer_norm(&[1.0, 2.0, 3.0, 4.0], &[2.0; 4], &[1.0; 4], 1e-5, &mut out);
    assert!(close(out[3], 2.0 * 1.5 / (1.25f32 + 1e-5).sqrt() + 1.0));
    // GELU in its erf form: x / 2 * (1 + erf(x / sqrt 2)); erf(1/sqrt 2) = 0.682689492.
    assert!(close(gelu(1.0), 0.5 * (1.0 + 0.682_689_5)));
    assert!(close(gelu(-1.0), -0.5 * (1.0 - 0.682_689_5)));
    assert_eq!(gelu(0.0), 0.0);
    // erf(3 / sqrt 2) = 0.997300204; the tanh form gives 2.996363 here, the erf form 2.995950.
    assert!(close(gelu(3.0), 1.5 * (1.0 + 0.997_300_2)));
    assert!((gelu(3.0) - 2.996_363).abs() > 1e-4);
    let p = masked_softmax(&[1.0, 2.0, f32::NEG_INFINITY, 3.0]);
    let z = (-2.0f32).exp() + (-1.0f32).exp() + 1.0;
    assert!(
        close(p[0], (-2.0f32).exp() / z)
            && close(p[1], (-1.0f32).exp() / z)
            && close(p[3], 1.0 / z)
    );
    assert_eq!(p[2], 0.0);
    // Large logits do not overflow: the maximum is taken off first.
    let p = masked_softmax(&[1000.0, 1000.0]);
    assert!(close(p[0], 0.5));
}

/// A transformer of width 4, one block, two heads, with hand-set weights.
fn tiny(set: impl Fn(&str, &mut Vec<f32>)) -> Network {
    let sizes = Sizes::Transformer {
        width: 4,
        layers: 1,
        heads: 2,
        feed_forward: 8,
    };
    let tensors: Vec<(String, Tensor)> = net::expected_tensors(&sizes)
        .into_iter()
        .map(|(name, shape)| {
            let mut v = vec![0f32; shape.iter().product()];
            if name.ends_with("norm1.weight")
                || name.ends_with("norm2.weight")
                || name == "norm.weight"
            {
                v.fill(1.0);
            }
            set(&name, &mut v);
            (name, Tensor::f32(shape, v))
        })
        .collect();
    Network::from_bytes(&weights::write(&tensors, &metadata(&sizes))).unwrap()
}

#[test]
fn c14_a_tiny_transformer_computed_by_hand() {
    // All block weights zero: the residual stream passes through unchanged, so the
    // state token's hidden state is state_type = (1, 2, 3, 4). After the final
    // LayerNorm it is (x - 2.5) / sqrt(1.25 + 1e-5). The policy head's row 5 reads
    // feature 3 with weight 2 and bias 0.5; the value head's row 0 reads feature 0.
    let net = tiny(|name, v| match name {
        "state_type" => v.copy_from_slice(&[1.0, 2.0, 3.0, 4.0]),
        "heads.policy.weight" => v[5 * 4 + 3] = 2.0,
        "heads.policy.bias" => v[5] = 0.5,
        "heads.value.weight" => v[0] = 1.0,
        "heads.cards.bias" => v[215] = -7.0,
        _ => {}
    });
    let tokens = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
    let state = vec![0f32; STATE_FEATURES];
    let mut mask = vec![false; N_ACTIONS];
    mask[5] = true;
    mask[6] = true;
    let out = net.forward_prefix(&tokens, 3, &state, &mask).unwrap();
    let n = |x: f32| (x - 2.5) / (1.25f32 + 1e-5).sqrt();
    assert!(close(out.logits[5], 2.0 * n(4.0) + 0.5));
    assert_eq!(out.logits[6], 0.0);
    assert_eq!(out.logits[7], f32::NEG_INFINITY);
    assert!(close(out.value[0], n(1.0)));
    assert_eq!(out.cards[215], -7.0);

    // Attention by hand. norm1 has weight 0 and bias (1, 0, 0, 0), so it gives (1, 0, 0, 0)
    // at every position. q and k are zero, so every score is 0 and the weights are uniform.
    // qkv row 8 (the first value row of head 0) reads feature 0: v = (1, 0, 0, 0) at every
    // position, and their average is (1, 0, 0, 0). proj copies feature 0. The feed-forward
    // weights are zero. The state token starts at zero (state_proj and state_type zero), so
    // its hidden state before the final LayerNorm is exactly (1, 0, 0, 0).
    let net = tiny(|name, v| match name {
        "blocks.0.qkv.weight" => v[8 * 4] = 1.0,
        "blocks.0.norm1.weight" => v.fill(0.0),
        "blocks.0.norm1.bias" => v.copy_from_slice(&[1.0, 0.0, 0.0, 0.0]),
        "blocks.0.proj.weight" => v[0] = 1.0,
        _ => {}
    });
    let out = net.forward_prefix(&tokens, 3, &state, &mask).unwrap();
    assert!(out.logits[5].is_finite());
    let hidden = net.trace_state_hidden(&tokens, 3, &state).unwrap();
    assert_eq!(hidden, vec![1.0, 0.0, 0.0, 0.0]);
}

// ---------------------------------------------------------------------------
// Criterion 15: bad input is an error, never a panic.
// ---------------------------------------------------------------------------

#[test]
fn c15_bad_input_is_an_error() {
    for sizes in [small_transformer(), small_mlp()] {
        let net = network(&sizes, 13);
        let good_tokens = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
        let state = vec![0f32; STATE_FEATURES];
        let mut mask = vec![false; N_ACTIONS];
        mask[0] = true;
        let is_input = |r: Result<net::Outputs, NetError>| matches!(r, Err(NetError::Input(_)));
        assert!(is_input(net.forward_prefix(
            &good_tokens,
            MAX_TOKENS + 1,
            &state,
            &mask
        )));
        assert!(is_input(net.forward_prefix(
            &good_tokens[1..],
            3,
            &state,
            &mask
        )));
        assert!(is_input(net.forward_prefix(
            &good_tokens,
            3,
            &state[1..],
            &mask
        )));
        assert!(is_input(net.forward_prefix(
            &good_tokens,
            3,
            &state,
            &mask[1..]
        )));
        assert!(is_input(net.forward_prefix(
            &good_tokens,
            3,
            &state,
            &[false; N_ACTIONS]
        )));
        if net.kind() == Kind::Transformer {
            for field in 0..TOKEN_FIELDS {
                let mut bad = good_tokens.clone();
                bad[TOKEN_FIELDS + field] = encode::TOKEN_FIELD_SIZES[field] as i16;
                assert!(
                    is_input(net.forward_prefix(&bad, 3, &state, &mask)),
                    "field {field}"
                );
                bad[TOKEN_FIELDS + field] = -1;
                assert!(
                    is_input(net.forward_prefix(&bad, 3, &state, &mask)),
                    "field {field}"
                );
            }
            // A bad token after the count is not read.
            let mut late = good_tokens.clone();
            late[10 * TOKEN_FIELDS] = 9999;
            assert!(net.forward_prefix(&late, 3, &state, &mask).is_ok());
        }
    }
}

#[test]
fn c15_a_cache_of_another_network_is_an_error() {
    let a = network(&small_transformer(), 13);
    let b = network(
        &Sizes::Transformer {
            width: 16,
            layers: 3,
            heads: 2,
            feed_forward: 32,
        },
        14,
    );
    let c = network(
        &Sizes::Transformer {
            width: 8,
            layers: 2,
            heads: 2,
            feed_forward: 32,
        },
        15,
    );
    let tokens = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
    let state = vec![0f32; STATE_FEATURES];
    let mut mask = vec![false; N_ACTIONS];
    mask[0] = true;
    for other in [&b, &c] {
        let mut cache = a.new_cache();
        let r = other.step(&mut cache, &tokens, 3, &state, &mask);
        assert!(matches!(r, Err(NetError::Input(_))), "{r:?}");
    }
    let mut own = a.new_cache();
    assert!(a.step(&mut own, &tokens, 3, &state, &mask).is_ok());
}

#[test]
fn c05_zero_or_huge_sizes_are_refused_at_load() {
    let zero_width = Sizes::Transformer {
        width: 0,
        layers: 1,
        heads: 1,
        feed_forward: 8,
    };
    let zero_ff = Sizes::Transformer {
        width: 4,
        layers: 1,
        heads: 2,
        feed_forward: 0,
    };
    let zero_layers = Sizes::Transformer {
        width: 4,
        layers: 0,
        heads: 2,
        feed_forward: 8,
    };
    let zero_hidden = Sizes::Mlp { hidden: vec![8, 0] };
    let no_hidden = Sizes::Mlp { hidden: vec![] };
    for sizes in [zero_width, zero_ff, zero_layers, zero_hidden, no_hidden] {
        let bytes = weights::write(&random_tensors(&sizes, 1, false), &metadata(&sizes));
        assert!(matches!(refused(&bytes), NetError::Format(_)), "{sizes:?}");
    }
    // A huge layer count is refused from the metadata alone, before any tensor is read.
    let mut meta = metadata(&small_transformer());
    meta.insert("layers".into(), "1000000000".into());
    let bytes = weights::write(&random_tensors(&small_transformer(), 1, false), &meta);
    assert!(matches!(refused(&bytes), NetError::Format(_)));
}
