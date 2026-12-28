//! The forward pass of the trained networks, by hand (spec 020; D54).
//!
//! Two networks, as `src/train/tarok_train/model.py` defines them:
//!
//! - **MLP** (`MLPNet.forward`): the 1,382 state features through ReLU
//!   layers, then the heads.
//! - **Transformer** (`TransformerNet.forward_prefix`, layout L2, D116): each
//!   token is the sum of five field embeddings; the state token is
//!   `state_proj(state) + state_type`, placed after the decision's tokens.
//!   Pre-norm blocks (LayerNorm, attention with `qkv` as one linear layer,
//!   scale 1/sqrt(head size), the output projection; LayerNorm, GELU in its
//!   erf form between two linear layers), LayerNorm epsilon 1e-5, a final
//!   LayerNorm, then the heads at the state token. A token attends to itself
//!   and the tokens before it; the state token to every token and itself.
//!
//! The cached path ([`Network::step`]) keeps each token's keys and values per
//! seat, so a decision computes only its new tokens and its state token. The
//! prefix path ([`Network::forward_prefix`]) is the cached path run on a new
//! cache, so the two are equal bit for bit by construction (criterion 11).
//!
//! Weights come from a safetensors file ([`weights`]) and are kept as f32;
//! an f16 file is converted once, at load (criterion 6).

pub mod belief;
pub mod ops;
pub mod weights;

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;

use crate::encode::{
    ENCODING_VERSION, MAX_TOKENS, N_ACTIONS, N_SCORE_PARTS, STATE_FEATURES, TOKEN_FIELD_SIZES,
    TOKEN_FIELDS,
};
pub use weights::{Dtype, Tensor};

/// The format name and version in every weight file's metadata (criterion 2).
pub const FORMAT: &str = "tarok-weights";
pub const FORMAT_VERSION: &str = "1";
/// Partner seat classes and card location classes of the heads (spec 007).
pub const PARTNER_CLASSES: usize = 4;
pub const N_CARDS: usize = 54;
pub const CARD_LOCATION_CLASSES: usize = 4;
/// LayerNorm epsilon of every LayerNorm of the transformer (PyTorch's default).
pub const LAYER_NORM_EPS: f32 = 1e-5;

/// Why a file or an input is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetError {
    /// Not a safetensors file, or a metadata key missing or wrong.
    Format(String),
    /// A tensor the network needs is not in the file.
    Missing(String),
    /// The file holds a tensor the network does not have.
    Extra(String),
    Shape {
        name: String,
        expected: Vec<usize>,
        found: Vec<usize>,
    },
    Dtype {
        name: String,
        found: String,
    },
    /// A bad input to a forward pass.
    Input(String),
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetError::Format(what) => write!(f, "weight file: {what}"),
            NetError::Missing(name) => write!(f, "weight file: tensor {name} is missing"),
            NetError::Extra(name) => {
                write!(f, "weight file: tensor {name} is not part of the network")
            }
            NetError::Shape {
                name,
                expected,
                found,
            } => {
                write!(
                    f,
                    "weight file: tensor {name} has shape {found:?}, the network needs {expected:?}"
                )
            }
            NetError::Dtype { name, found } => {
                write!(
                    f,
                    "weight file: tensor {name} is {found}, the network reads F32 or F16"
                )
            }
            NetError::Input(what) => write!(f, "input: {what}"),
        }
    }
}

impl std::error::Error for NetError {}

/// The two network kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Transformer,
    Mlp,
}

/// A network's sizes: everything that is not an encoding constant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sizes {
    Transformer {
        width: usize,
        layers: usize,
        heads: usize,
        feed_forward: usize,
    },
    Mlp {
        hidden: Vec<usize>,
    },
}

impl Sizes {
    pub fn kind(&self) -> Kind {
        match self {
            Sizes::Transformer { .. } => Kind::Transformer,
            Sizes::Mlp { .. } => Kind::Mlp,
        }
    }

    /// The width the heads read.
    fn head_width(&self) -> usize {
        match self {
            Sizes::Transformer { width, .. } => *width,
            Sizes::Mlp { hidden } => hidden.last().copied().unwrap_or(STATE_FEATURES),
        }
    }
}

fn joined(values: &[usize]) -> String {
    values
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// The metadata of a weight file for these sizes (criterion 2). The export
/// in Python writes the same keys.
pub fn metadata_for(
    sizes: &Sizes,
    engine_version: &str,
    updates: u64,
    checkpoint_sha256: &str,
) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let mut put = |k: &str, v: String| {
        m.insert(k.to_string(), v);
    };
    put("format", FORMAT.into());
    put("format_version", FORMAT_VERSION.into());
    put("encoding_version", ENCODING_VERSION.to_string());
    put("token_field_sizes", joined(&TOKEN_FIELD_SIZES));
    put("state_features", STATE_FEATURES.to_string());
    put("actions", N_ACTIONS.to_string());
    put("max_tokens", MAX_TOKENS.to_string());
    put("score_parts", N_SCORE_PARTS.to_string());
    put("engine_version", engine_version.into());
    put("updates", updates.to_string());
    put("checkpoint_sha256", checkpoint_sha256.into());
    match sizes {
        Sizes::Transformer {
            width,
            layers,
            heads,
            feed_forward,
        } => {
            put("kind", "transformer".into());
            put("width", width.to_string());
            put("layers", layers.to_string());
            put("heads", heads.to_string());
            put("feed_forward", feed_forward.to_string());
            put("activation", "gelu-erf".into());
            put("layer_norm_eps", "1e-05".into());
        }
        Sizes::Mlp { hidden } => {
            put("kind", "mlp".into());
            put("mlp_hidden", joined(hidden));
            put("activation", "relu".into());
        }
    }
    m
}

/// Every tensor of a network with these sizes, by its PyTorch `state_dict`
/// name, with its shape, in the order of the `state_dict`.
pub fn expected_tensors(sizes: &Sizes) -> Vec<(String, Vec<usize>)> {
    let mut out: Vec<(String, Vec<usize>)> = Vec::new();
    let linear = |out: &mut Vec<(String, Vec<usize>)>, name: &str, rows: usize, cols: usize| {
        out.push((format!("{name}.weight"), vec![rows, cols]));
        out.push((format!("{name}.bias"), vec![rows]));
    };
    match sizes {
        Sizes::Transformer {
            width,
            layers,
            feed_forward,
            ..
        } => {
            let (w, ff) = (*width, *feed_forward);
            for (i, size) in TOKEN_FIELD_SIZES.iter().enumerate() {
                out.push((format!("fields.{i}.weight"), vec![*size, w]));
            }
            linear(&mut out, "state_proj", w, STATE_FEATURES);
            out.push(("state_type".into(), vec![w]));
            for l in 0..*layers {
                let p = format!("blocks.{l}");
                out.push((format!("{p}.norm1.weight"), vec![w]));
                out.push((format!("{p}.norm1.bias"), vec![w]));
                linear(&mut out, &format!("{p}.qkv"), 3 * w, w);
                linear(&mut out, &format!("{p}.proj"), w, w);
                out.push((format!("{p}.norm2.weight"), vec![w]));
                out.push((format!("{p}.norm2.bias"), vec![w]));
                linear(&mut out, &format!("{p}.ff1"), ff, w);
                linear(&mut out, &format!("{p}.ff2"), w, ff);
            }
            out.push(("norm.weight".into(), vec![w]));
            out.push(("norm.bias".into(), vec![w]));
        }
        Sizes::Mlp { hidden } => {
            let mut cols = STATE_FEATURES;
            for (i, &rows) in hidden.iter().enumerate() {
                // nn.Sequential numbers Linear and ReLU together: 0, 2, 4, ...
                linear(&mut out, &format!("trunk.{}", 2 * i), rows, cols);
                cols = rows;
            }
        }
    }
    let hw = sizes.head_width();
    linear(&mut out, "heads.policy", N_ACTIONS, hw);
    linear(&mut out, "heads.q", N_ACTIONS, hw);
    linear(&mut out, "heads.value", N_SCORE_PARTS, hw);
    linear(&mut out, "heads.partner", PARTNER_CLASSES, hw);
    linear(&mut out, "heads.cards", N_CARDS * CARD_LOCATION_CLASSES, hw);
    out
}

/// What the heads give for one decision (criterion 12).
#[derive(Clone, Debug, PartialEq)]
pub struct Outputs {
    /// 160 policy logits, exactly -inf at illegal slots.
    pub logits: Vec<f32>,
    /// 160 action values (D15).
    pub q: Vec<f32>,
    /// The value, one per score part (10).
    pub value: Vec<f32>,
    /// Partner seat, one logit per relative seat (4).
    pub partner: Vec<f32>,
    /// Card location, 54 cards times 4 classes, card-major.
    pub cards: Vec<f32>,
}

impl Outputs {
    /// Equal bit for bit (so -inf equals -inf and NaN would equal itself).
    pub fn bits_equal(&self, other: &Outputs) -> bool {
        let same = |a: &[f32], b: &[f32]| {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
        };
        same(&self.logits, &other.logits)
            && same(&self.q, &other.q)
            && same(&self.value, &other.value)
            && same(&self.partner, &other.partner)
            && same(&self.cards, &other.cards)
    }
}

/// A linear layer: weights row-major (rows, cols) and a bias per row.
#[derive(Clone, Debug)]
struct Linear {
    w: Vec<f32>,
    b: Vec<f32>,
    rows: usize,
}

impl Linear {
    fn apply(&self, x: &[f32]) -> Vec<f32> {
        let mut out = vec![0f32; self.rows];
        ops::linear(&self.w, &self.b, x, &mut out);
        out
    }

    /// [`Linear::apply`] for many inputs, one after the other.
    fn apply_all(&self, xs: &[f32]) -> Vec<f32> {
        let cols = self.w.len() / self.rows;
        let mut out = vec![0f32; xs.len() / cols * self.rows];
        ops::linear_all(&self.w, &self.b, cols, xs, &mut out);
        out
    }
}

#[derive(Clone, Debug)]
struct Norm {
    w: Vec<f32>,
    b: Vec<f32>,
}

impl Norm {
    /// [`Norm::apply`] for many inputs, one after the other.
    fn apply_all(&self, xs: &[f32]) -> Vec<f32> {
        (xs.chunks_exact(self.w.len()))
            .flat_map(|x| self.apply(x))
            .collect()
    }

    fn apply(&self, x: &[f32]) -> Vec<f32> {
        let mut out = vec![0f32; x.len()];
        ops::layer_norm(x, &self.w, &self.b, LAYER_NORM_EPS, &mut out);
        out
    }
}

#[derive(Clone, Debug)]
struct Heads {
    policy: Linear,
    q: Linear,
    value: Linear,
    partner: Linear,
    cards: Linear,
}

impl Heads {
    fn apply(&self, h: &[f32], mask: &[bool]) -> Outputs {
        let mut logits = self.policy.apply(h);
        for (l, &legal) in logits.iter_mut().zip(mask) {
            if !legal {
                *l = f32::NEG_INFINITY;
            }
        }
        Outputs {
            logits,
            q: self.q.apply(h),
            value: self.value.apply(h),
            partner: self.partner.apply(h),
            cards: self.cards.apply(h),
        }
    }
}

#[derive(Clone, Debug)]
struct Block {
    norm1: Norm,
    qkv: Linear,
    proj: Linear,
    norm2: Norm,
    ff1: Linear,
    ff2: Linear,
}

#[derive(Clone, Debug)]
enum Body {
    Transformer {
        fields: Vec<Vec<f32>>,
        state_proj: Linear,
        state_type: Vec<f32>,
        blocks: Vec<Block>,
        norm: Norm,
    },
    Mlp {
        trunk: Vec<Linear>,
    },
}

/// A loaded network.
#[derive(Clone, Debug)]
pub struct Network {
    sizes: Sizes,
    metadata: BTreeMap<String, String>,
    /// 1, or 2 for a network that reads the canonical suit order (spec 034).
    encoding_version: u32,
    body: Body,
    heads: Heads,
}

/// The keys and values of the tokens a seat has seen in its current deal,
/// per layer (criterion 10). Make one per seat with [`Network::new_cache`].
#[derive(Clone, Debug)]
pub struct Cache {
    len: usize,
    width: usize,
    keys: Vec<Vec<f32>>,
    values: Vec<Vec<f32>>,
}

impl Cache {
    /// Tokens in the cache.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Keep only the first `n` tokens (for review and undo). More than the
    /// cache holds changes nothing.
    pub fn truncate(&mut self, n: usize) {
        self.len = self.len.min(n);
    }

    /// Forget every token (a new deal).
    pub fn clear(&mut self) {
        self.len = 0;
    }
}

/// One decision of one seat for [`Network::step_many`]: what
/// [`Network::step`] takes.
pub struct Step<'a> {
    pub cache: &'a mut Cache,
    pub tokens: &'a [i16],
    pub n_tokens: usize,
    pub state: &'a [f32],
    pub mask: &'a [bool],
}

/// The largest sizes a weight file may name: far above the networks of this
/// project, low enough that a wrong file cannot ask for unbounded memory.
const MAX_WIDTH: usize = 4096;
const MAX_LAYERS: usize = 64;

/// A size from the metadata must be at least 1 and at most `max`.
fn within(key: &str, value: usize, max: usize) -> Result<(), NetError> {
    if value == 0 || value > max {
        return Err(NetError::Format(format!(
            "metadata {key} ({value}) must be from 1 to {max}"
        )));
    }
    Ok(())
}

fn meta<'a>(m: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, NetError> {
    m.get(key)
        .map(String::as_str)
        .ok_or_else(|| NetError::Format(format!("metadata {key} is missing")))
}

fn meta_usize(m: &BTreeMap<String, String>, key: &str) -> Result<usize, NetError> {
    meta(m, key)?
        .parse()
        .map_err(|_| NetError::Format(format!("metadata {key} is not a whole number")))
}

fn expect_meta(m: &BTreeMap<String, String>, key: &str, want: &str) -> Result<(), NetError> {
    let found = meta(m, key)?;
    if found == want {
        Ok(())
    } else {
        Err(NetError::Format(format!(
            "metadata {key} is {found}, this engine reads {want}"
        )))
    }
}

impl Network {
    /// Loads a network from the bytes of a weight file (criteria 5 and 6).
    pub fn from_bytes(bytes: &[u8]) -> Result<Network, NetError> {
        let file = weights::parse(bytes).map_err(|e| NetError::Format(e.0))?;
        let m = &file.metadata;
        expect_meta(m, "format", FORMAT)?;
        expect_meta(m, "format_version", FORMAT_VERSION)?;
        let encoding_version = meta(m, "encoding_version")?;
        let encoding_version = crate::encode::ENCODING_VERSIONS
            .into_iter()
            .find(|v| v.to_string() == encoding_version)
            .ok_or_else(|| {
                NetError::Format(format!(
                    "metadata encoding_version is {encoding_version}, this engine reads 1 and 2"
                ))
            })?;
        expect_meta(m, "token_field_sizes", &joined(&TOKEN_FIELD_SIZES))?;
        expect_meta(m, "state_features", &STATE_FEATURES.to_string())?;
        expect_meta(m, "actions", &N_ACTIONS.to_string())?;
        expect_meta(m, "max_tokens", &MAX_TOKENS.to_string())?;
        expect_meta(m, "score_parts", &N_SCORE_PARTS.to_string())?;
        let sizes = match meta(m, "kind")? {
            "transformer" => {
                expect_meta(m, "activation", "gelu-erf")?;
                expect_meta(m, "layer_norm_eps", "1e-05")?;
                let sizes = Sizes::Transformer {
                    width: meta_usize(m, "width")?,
                    layers: meta_usize(m, "layers")?,
                    heads: meta_usize(m, "heads")?,
                    feed_forward: meta_usize(m, "feed_forward")?,
                };
                if let Sizes::Transformer {
                    width,
                    layers,
                    heads,
                    feed_forward,
                } = sizes
                {
                    within("width", width, MAX_WIDTH)?;
                    within("layers", layers, MAX_LAYERS)?;
                    within("feed_forward", feed_forward, MAX_WIDTH * 8)?;
                    if heads == 0 || !width.is_multiple_of(heads) {
                        return Err(NetError::Format(format!(
                            "metadata heads ({heads}) must divide width ({width})"
                        )));
                    }
                }
                sizes
            }
            "mlp" => {
                expect_meta(m, "activation", "relu")?;
                let text = meta(m, "mlp_hidden")?;
                let hidden = text
                    .split(',')
                    .map(|s| s.trim().parse::<usize>())
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| {
                        NetError::Format(format!(
                            "metadata mlp_hidden {text:?} is not a list of numbers"
                        ))
                    })?;
                if hidden.is_empty() || hidden.len() > MAX_LAYERS {
                    return Err(NetError::Format(format!(
                        "metadata mlp_hidden {text:?} must name 1 to {MAX_LAYERS} layers"
                    )));
                }
                for &rows in &hidden {
                    within("mlp_hidden", rows, MAX_WIDTH * 8)?;
                }
                Sizes::Mlp { hidden }
            }
            other => {
                return Err(NetError::Format(format!(
                    "metadata kind {other:?} is neither transformer nor mlp"
                )));
            }
        };
        let expected = expected_tensors(&sizes);
        for name in file.tensors.keys() {
            if !expected.iter().any(|(n, _)| n == name) {
                return Err(NetError::Extra(name.clone()));
            }
        }
        let mut values: BTreeMap<String, Vec<f32>> = BTreeMap::new();
        for (name, shape) in &expected {
            let tensor = file
                .tensors
                .get(name)
                .ok_or_else(|| NetError::Missing(name.clone()))?;
            if tensor.dtype() != Dtype::F32 && tensor.dtype() != Dtype::F16 {
                return Err(NetError::Dtype {
                    name: name.clone(),
                    found: tensor.dtype().to_string(),
                });
            }
            if tensor.shape() != shape.as_slice() {
                return Err(NetError::Shape {
                    name: name.clone(),
                    expected: shape.clone(),
                    found: tensor.shape().to_vec(),
                });
            }
            values.insert(name.clone(), tensor.to_f32());
        }
        let body = match &sizes {
            Sizes::Transformer {
                width,
                layers,
                feed_forward,
                ..
            } => {
                let (w, ff) = (*width, *feed_forward);
                let fields = (0..TOKEN_FIELDS)
                    .map(|i| values_take(&mut values, &format!("fields.{i}.weight")))
                    .collect();
                let state_proj = lin_from(&mut values, "state_proj", w);
                let state_type = values_take(&mut values, "state_type");
                let blocks = (0..*layers)
                    .map(|l| {
                        let p = format!("blocks.{l}");
                        Block {
                            norm1: norm_from(&mut values, &format!("{p}.norm1")),
                            qkv: lin_from(&mut values, &format!("{p}.qkv"), 3 * w),
                            proj: lin_from(&mut values, &format!("{p}.proj"), w),
                            norm2: norm_from(&mut values, &format!("{p}.norm2")),
                            ff1: lin_from(&mut values, &format!("{p}.ff1"), ff),
                            ff2: lin_from(&mut values, &format!("{p}.ff2"), w),
                        }
                    })
                    .collect();
                let norm = norm_from(&mut values, "norm");
                Body::Transformer {
                    fields,
                    state_proj,
                    state_type,
                    blocks,
                    norm,
                }
            }
            Sizes::Mlp { hidden } => Body::Mlp {
                trunk: hidden
                    .iter()
                    .enumerate()
                    .map(|(i, &rows)| lin_from(&mut values, &format!("trunk.{}", 2 * i), rows))
                    .collect(),
            },
        };
        let heads = Heads {
            policy: lin_from(&mut values, "heads.policy", N_ACTIONS),
            q: lin_from(&mut values, "heads.q", N_ACTIONS),
            value: lin_from(&mut values, "heads.value", N_SCORE_PARTS),
            partner: lin_from(&mut values, "heads.partner", PARTNER_CLASSES),
            cards: lin_from(&mut values, "heads.cards", N_CARDS * CARD_LOCATION_CLASSES),
        };
        Ok(Network {
            sizes,
            metadata: file.metadata,
            encoding_version,
            body,
            heads,
        })
    }

    pub fn kind(&self) -> Kind {
        self.sizes.kind()
    }

    /// The encoding the network reads: 1, or 2 for the canonical suit order
    /// of the seat (spec 034). The caller maps the observation and the
    /// outputs; see [`crate::encode::suits`].
    pub fn encoding_version(&self) -> u32 {
        self.encoding_version
    }

    pub fn sizes(&self) -> &Sizes {
        &self.sizes
    }

    /// The transformer's width; 0 for the MLP.
    fn width(&self) -> usize {
        match &self.sizes {
            Sizes::Transformer { width, .. } => *width,
            Sizes::Mlp { .. } => 0,
        }
    }

    /// The weight file's metadata.
    pub fn metadata(&self) -> &BTreeMap<String, String> {
        &self.metadata
    }

    /// A cache for one seat. For the MLP it stays empty.
    pub fn new_cache(&self) -> Cache {
        let (layers, width) = match &self.sizes {
            Sizes::Transformer { layers, width, .. } => (*layers, *width),
            Sizes::Mlp { .. } => (0, 0),
        };
        Cache {
            len: 0,
            width,
            // One position more than the longest sequence: the state token.
            keys: vec![vec![0f32; (MAX_TOKENS + 1) * width]; layers],
            values: vec![vec![0f32; (MAX_TOKENS + 1) * width]; layers],
        }
    }

    /// One decision computed from its whole prefix: the first `n_tokens`
    /// tokens, then the state token (criteria 8 and 9). `tokens` holds 128
    /// tokens of 5 fields, as `encode::write_tokens` writes them.
    pub fn forward_prefix(
        &self,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
        mask: &[bool],
    ) -> Result<Outputs, NetError> {
        let mut cache = self.new_cache();
        self.step(&mut cache, tokens, n_tokens, state, mask)
    }

    /// One decision with a cache (criterion 10). The cache holds the keys and
    /// values of the seat's first `cache.len()` tokens; this step adds tokens
    /// `cache.len()..n_tokens`, then computes the state token, whose keys and
    /// values are not kept. A step back needs `truncate` first.
    pub fn step(
        &self,
        cache: &mut Cache,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
        mask: &[bool],
    ) -> Result<Outputs, NetError> {
        let mut steps = [Step {
            cache,
            tokens,
            n_tokens,
            state,
            mask,
        }];
        Ok(self.step_many(&mut steps)?.remove(0))
    }

    /// [`Network::step`] for many seats at once, with the same bits. The
    /// weights are read from memory once and not once per seat, so many
    /// games side by side go much faster.
    pub fn step_many(&self, steps: &mut [Step<'_>]) -> Result<Vec<Outputs>, NetError> {
        for s in steps.iter() {
            self.check(s.tokens, s.n_tokens, s.state, s.mask)?;
        }
        match &self.body {
            Body::Mlp { trunk } => Ok((steps.iter())
                .map(|s| {
                    let mut h = s.state.to_vec();
                    for layer in trunk {
                        h = layer.apply(&h).into_iter().map(ops::relu).collect();
                    }
                    self.heads.apply(&h, s.mask)
                })
                .collect()),
            Body::Transformer { norm, blocks, .. } => {
                // A cache made by another network would be read out of its bounds.
                for s in steps.iter() {
                    if s.cache.keys.len() != blocks.len() || s.cache.width != self.width() {
                        return Err(NetError::Input(format!(
                            "the cache was made for {} layers of width {}, this network has {} of width {}",
                            s.cache.keys.len(),
                            s.cache.width,
                            blocks.len(),
                            self.width()
                        )));
                    }
                }
                let h = self.state_hidden(steps)?;
                Ok((h.chunks_exact(self.width()).zip(steps.iter()))
                    .map(|(h, s)| self.heads.apply(&norm.apply(h), s.mask))
                    .collect())
            }
        }
    }

    /// The state token's hidden state before the final LayerNorm, from a new
    /// cache. For tests (criterion 14). Transformer only.
    pub fn trace_state_hidden(
        &self,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
    ) -> Result<Vec<f32>, NetError> {
        let mut mask = vec![false; N_ACTIONS];
        mask[0] = true;
        self.check(tokens, n_tokens, state, &mask)?;
        if self.kind() != Kind::Transformer {
            return Err(NetError::Input("the MLP has no state token".into()));
        }
        let mut cache = self.new_cache();
        self.state_hidden(&mut [Step {
            cache: &mut cache,
            tokens,
            n_tokens,
            state,
            mask: &mask,
        }])
    }

    fn check(
        &self,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
        mask: &[bool],
    ) -> Result<(), NetError> {
        let input = |what: String| Err(NetError::Input(what));
        if tokens.len() != MAX_TOKENS * TOKEN_FIELDS {
            return input(format!(
                "{} token values, need {}",
                tokens.len(),
                MAX_TOKENS * TOKEN_FIELDS
            ));
        }
        if n_tokens > MAX_TOKENS {
            return input(format!("{n_tokens} tokens, at most {MAX_TOKENS}"));
        }
        if state.len() != STATE_FEATURES {
            return input(format!(
                "{} state features, need {STATE_FEATURES}",
                state.len()
            ));
        }
        if mask.len() != N_ACTIONS {
            return input(format!("{} mask entries, need {N_ACTIONS}", mask.len()));
        }
        if !mask.iter().any(|&m| m) {
            return input("the mask has no legal slot".into());
        }
        if self.kind() == Kind::Transformer {
            for (t, token) in tokens.chunks_exact(TOKEN_FIELDS).take(n_tokens).enumerate() {
                for (field, (&value, &size)) in token.iter().zip(&TOKEN_FIELD_SIZES).enumerate() {
                    if value < 0 || value as usize >= size {
                        return input(format!(
                            "token {t}, field {field}: {value} is outside 0..{size}"
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// Runs the new tokens and the state token of every step through the
    /// blocks; returns the hidden states of the state tokens before the final
    /// LayerNorm, one after the other.
    fn state_hidden(&self, steps: &mut [Step<'_>]) -> Result<Vec<f32>, NetError> {
        let Body::Transformer {
            fields,
            state_proj,
            state_type,
            blocks,
            ..
        } = &self.body
        else {
            unreachable!("called for the transformer only");
        };
        let Sizes::Transformer { width, heads, .. } = self.sizes else {
            unreachable!()
        };
        // The new tokens of a step and then its state token, all together
        // through one layer after the other: a token's input to a layer
        // depends only on the tokens up to it.
        let mut x: Vec<f32> = Vec::new();
        let mut spans = Vec::with_capacity(steps.len());
        for s in steps.iter_mut() {
            let first = s.cache.len;
            if s.n_tokens < first {
                return Err(NetError::Input(format!(
                    "the cache holds {first} tokens and this step has {}: truncate first",
                    s.n_tokens
                )));
            }
            let new = &s.tokens[first * TOKEN_FIELDS..s.n_tokens * TOKEN_FIELDS];
            for token in new.chunks_exact(TOKEN_FIELDS) {
                let at = x.len();
                x.resize(at + width, 0.0);
                for (table, &index) in fields.iter().zip(token) {
                    let row = &table[index as usize * width..(index as usize + 1) * width];
                    for (xi, &e) in x[at..].iter_mut().zip(row) {
                        *xi += e;
                    }
                }
            }
            let state = state_proj.apply(s.state);
            x.extend(state.iter().zip(state_type).map(|(x, t)| x + t));
            // The state token sits at position n_tokens; its keys and values
            // are written there and dropped (the next token overwrites them).
            spans.push(first..s.n_tokens + 1);
        }
        for (layer, block) in blocks.iter().enumerate() {
            let last = layer + 1 == blocks.len();
            x = attend(block, steps, &spans, layer, x, heads, last);
        }
        for s in steps {
            s.cache.len = s.n_tokens;
        }
        Ok(x)
    }
}

/// One block for the rows `x`, the positions `spans` of each step: writes
/// their keys and values into the caches; each row attends to the positions
/// of its own step up to itself; then the feed-forward part. After the last
/// layer only the last row of a step, the state token, is read: with
/// `only_last` the others are left out.
fn attend(
    block: &Block,
    steps: &mut [Step<'_>],
    spans: &[Range<usize>],
    layer: usize,
    x: Vec<f32>,
    heads: usize,
    only_last: bool,
) -> Vec<f32> {
    let width = block.norm1.w.len();
    let head_dim = width / heads;
    let scale = 1.0 / libm::sqrtf(head_dim as f32);
    let qkv = block.qkv.apply_all(&block.norm1.apply_all(&x));
    let mut rows = x.chunks_exact(width).zip(qkv.chunks_exact(3 * width));
    let mut kept: Vec<f32> = Vec::with_capacity(x.len());
    let mut attn: Vec<f32> = Vec::with_capacity(x.len());
    let mut scores: Vec<f32> = Vec::new();
    for (step, span) in steps.iter_mut().zip(spans) {
        let keys = &mut step.cache.keys[layer];
        let values = &mut step.cache.values[layer];
        for position in span.clone() {
            let (x, qkv) = rows.next().expect("a row per position");
            let (q, kv) = qkv.split_at(width);
            let at = position * width;
            keys[at..at + width].copy_from_slice(&kv[..width]);
            values[at..at + width].copy_from_slice(&kv[width..]);
            if only_last && position + 1 != span.end {
                continue;
            }
            kept.extend_from_slice(x);
            let from = attn.len();
            attn.resize(from + width, 0.0);
            scores.resize(position + 1, 0.0);
            for h in 0..heads {
                let part = h * head_dim..(h + 1) * head_dim;
                let qh = &q[part.clone()];
                for (j, s) in scores.iter_mut().enumerate() {
                    let kj = &keys[j * width + part.start..j * width + part.end];
                    *s = ops::dot(qh, kj) * scale;
                }
                ops::softmax_in_place(&mut scores);
                let out = &mut attn[from + part.start..from + part.end];
                for (j, &p) in scores.iter().enumerate() {
                    let vj = &values[j * width + part.start..j * width + part.end];
                    for (o, &vv) in out.iter_mut().zip(vj) {
                        *o += p * vv;
                    }
                }
            }
        }
    }
    let mut x = kept;
    for (xi, p) in x.iter_mut().zip(block.proj.apply_all(&attn)) {
        *xi += p;
    }
    let mut hidden = block.ff1.apply_all(&block.norm2.apply_all(&x));
    hidden.iter_mut().for_each(|h| *h = ops::gelu(*h));
    for (xi, f) in x.iter_mut().zip(block.ff2.apply_all(&hidden)) {
        *xi += f;
    }
    x
}

fn values_take(values: &mut BTreeMap<String, Vec<f32>>, name: &str) -> Vec<f32> {
    values.remove(name).expect("checked at load")
}

fn lin_from(values: &mut BTreeMap<String, Vec<f32>>, name: &str, rows: usize) -> Linear {
    Linear {
        w: values_take(values, &format!("{name}.weight")),
        b: values_take(values, &format!("{name}.bias")),
        rows,
    }
}

fn norm_from(values: &mut BTreeMap<String, Vec<f32>>, name: &str) -> Norm {
    Norm {
        w: values_take(values, &format!("{name}.weight")),
        b: values_take(values, &format!("{name}.bias")),
    }
}
