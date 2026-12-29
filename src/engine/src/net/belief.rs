//! The belief network of spec 044, part 2, form "cards": where does every
//! hidden card lie? It plays no card.
//!
//! One token per card, four for the seats, one for the table. Their numbers
//! come from the state and the tokens of the decision and from nothing else
//! (`docs/encoding.md`, section 9b), as `card_facts`, `seat_facts` and
//! `table_facts` of `src/train/tarok_train/belief_data.py` make them. Three
//! pre-norm blocks in which every token attends to all, a last LayerNorm,
//! and four numbers per card: out of play, then the three other seats. The
//! places a card cannot lie at are left out by the reader.

use std::collections::BTreeMap;

use super::{
    Block, CARD_LOCATION_CLASSES, Dtype, Linear, MAX_LAYERS, MAX_WIDTH, N_CARDS, NetError, Norm,
    lin_from, meta, norm_from, ops, values_take, weights, within,
};
use crate::encode::{EVENT_GROUPS, MAX_TOKENS, STATE_BLOCKS, STATE_FEATURES, TOKEN_FIELDS};

/// The format name in the file's metadata.
pub const FORMAT: &str = "tarok-belief";
/// The end of the name of a packed matrix's scales.
const SCALE: &str = ".scale";
/// Numbers per card, per seat and for the table.
pub const CARD_WIDTH: usize = 46;
pub const SEAT_WIDTH: usize = 41;
pub const TABLE_WIDTH: usize = 134;
/// Numbers of an answer: 54 cards times 4 places, card-major.
pub const ANSWER: usize = N_CARDS * CARD_LOCATION_CLASSES;

const N_TAROKS: usize = 22;
const N_SEATS: usize = 4;
const TOKENS: usize = N_CARDS + N_SEATS + 1;
const TABLE_BLOCKS: [&str; 12] = [
    "B1", "B2", "B4", "B5", "B7", "C1", "D1", "D2", "D3", "E4", "G1", "G2",
];

/// The rows of one decision.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    /// 54 rows of [`CARD_WIDTH`].
    pub cards: Vec<f32>,
    /// 4 rows of [`SEAT_WIDTH`], from the observer on.
    pub seats: Vec<f32>,
    /// One row of [`TABLE_WIDTH`].
    pub table: Vec<f32>,
}

fn block<'a>(state: &'a [f32], name: &str) -> &'a [f32] {
    let &(_, start, width) = STATE_BLOCKS
        .iter()
        .find(|b| b.0 == name)
        .expect("a block of the state");
    &state[start..start + width]
}

/// The number of `event` in its group, if it is of that group.
fn within_group(event: i16, name: &str) -> Option<usize> {
    let &(_, first, count) = EVENT_GROUPS
        .iter()
        .find(|g| g.0 == name)
        .expect("a group of events");
    usize::try_from(event)
        .ok()?
        .checked_sub(first)
        .filter(|&n| n < count)
}

impl Facts {
    /// From the observation of a card decision, in the order it is written in.
    pub fn new(tokens: &[i16], n_tokens: usize, state: &[f32]) -> Facts {
        let tokens: Vec<&[i16]> = tokens.chunks_exact(TOKEN_FIELDS).take(n_tokens).collect();
        Facts {
            cards: card_facts(&tokens, state),
            seats: seat_facts(&tokens, state),
            table: table_facts(state),
        }
    }
}

fn card_facts(tokens: &[&[i16]], state: &[f32]) -> Vec<f32> {
    let mut rows = vec![0f32; N_CARDS * CARD_WIDTH];
    let mut column = 0;
    for name in [
        "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "F2", "F3", "F4", "F5",
    ] {
        for part in block(state, name).chunks_exact(N_CARDS) {
            for (card, &value) in part.iter().enumerate() {
                rows[card * CARD_WIDTH + column] = value;
            }
            column += 1;
        }
    }
    let (trick_at, position_at, won_at) = (column, column + 12, column + 16);
    let (talon_at, suit_at, king_at) = (column + 17, column + 23, column + 24);
    debug_assert_eq!(king_at + 1, CARD_WIDTH);

    // Who won a trick leads the next one; the leader of the trick on the
    // table is in B9.
    let plays: Vec<(usize, usize, usize, usize)> = tokens
        .iter()
        .filter_map(|t| {
            let card = within_group(t[0], "PLAY")?;
            Some((card, t[1] as usize, t[2] as usize, t[3] as usize))
        })
        .collect();
    let now = plays.len() / 4 + 1;
    let mut leader = [None; 14];
    for &(_, seat, trick, position) in &plays {
        if position == 1 {
            leader[trick] = Some(seat);
        }
    }
    if let Some(seat) = block(state, "B9").iter().position(|&x| x > 0.5) {
        leader[now] = Some(seat);
    }
    for &(card, seat, trick, position) in &plays {
        let row = &mut rows[card * CARD_WIDTH..(card + 1) * CARD_WIDTH];
        row[trick_at + trick - 1] = 1.0;
        row[position_at + position - 1] = 1.0;
        if trick < now && leader[trick + 1] == Some(seat) {
            row[won_at] = 1.0;
        }
    }
    let talon = tokens
        .iter()
        .filter_map(|t| within_group(t[0], "TALON_SHOWN"));
    for (place, card) in talon.enumerate() {
        rows[card * CARD_WIDTH + talon_at + place] = 1.0;
    }
    for (suit, &called) in block(state, "B5").iter().enumerate() {
        for card in 0..8 {
            rows[(N_TAROKS + 8 * suit + card) * CARD_WIDTH + suit_at] = called;
        }
        rows[(N_TAROKS + 8 * suit + 7) * CARD_WIDTH + king_at] = called;
    }
    rows
}

fn seat_facts(tokens: &[&[i16]], state: &[f32]) -> Vec<f32> {
    let mut rows = vec![0f32; N_SEATS * SEAT_WIDTH];
    let dealer = block(state, "B8");
    let ones = [
        block(state, "B3"),
        block(state, "B6"),
        &dealer[..4],
        &dealer[4..],
        block(state, "B9"),
        block(state, "C2"),
        block(state, "C3"),
        block(state, "E1"),
        block(state, "E2"),
        block(state, "E3"),
        block(state, "G3"),
    ];
    let bids_at = ones.len();
    let (voids_at, taroks_at, said_at) = (bids_at + 13, bids_at + 18, bids_at + 19);
    debug_assert_eq!(said_at + 11, SEAT_WIDTH);
    let (bids, voids) = (block(state, "C4"), block(state, "F1"));
    let most_taroks = &block(state, "F6")[13..];
    for (seat, row) in rows.chunks_exact_mut(SEAT_WIDTH).enumerate() {
        for (x, values) in row.iter_mut().zip(ones) {
            *x = values[seat];
        }
        row[bids_at..voids_at].copy_from_slice(&bids[13 * seat..13 * seat + 13]);
        if let Some(other) = seat.checked_sub(1) {
            row[voids_at..taroks_at].copy_from_slice(&voids[5 * other..5 * other + 5]);
            row[taroks_at] = most_taroks[other];
        }
    }
    for (name, offset) in [("ANNOUNCE", 0), ("KONTRA", 5)] {
        for t in tokens {
            let seat = t[1] as usize;
            if let Some(n) = within_group(t[0], name).filter(|_| seat < N_SEATS) {
                rows[seat * SEAT_WIDTH + said_at + offset + n] = 1.0;
            }
        }
    }
    rows
}

fn table_facts(state: &[f32]) -> Vec<f32> {
    let mut row = Vec::with_capacity(TABLE_WIDTH);
    for name in TABLE_BLOCKS {
        row.extend_from_slice(block(state, name));
    }
    row.extend_from_slice(&block(state, "F6")[..13]);
    row
}

/// A loaded belief network.
#[derive(Clone, Debug)]
pub struct BeliefNet {
    width: usize,
    heads: usize,
    card_in: Linear,
    seat_in: Linear,
    table_in: Linear,
    names: Vec<f32>,
    blocks: Vec<Block>,
    norm: Norm,
    out: Linear,
}

impl BeliefNet {
    /// From the bytes of a weight file of `tarok_train.belief`: f32, f16, or
    /// packed with 8 bits a weight (`python -m tarok_train.belief pack`). In
    /// a packed file a matrix holds whole numbers from -127 to 127 (I8) and
    /// `NAME.scale` one f32 per row; a weight is their product, worked out
    /// once here.
    pub fn from_bytes(bytes: &[u8]) -> Result<BeliefNet, NetError> {
        let file = weights::parse(bytes).map_err(|e| NetError::Format(e.0))?;
        let wrong = |what: String| Err(NetError::Format(what));
        for (key, want) in [("format", FORMAT), ("form", "cards")] {
            let found = meta(&file.metadata, key)?;
            if found != want {
                return wrong(format!("metadata {key} is {found}, this reads {want}"));
            }
        }
        let config: serde_json::Value = serde_json::from_str(meta(&file.metadata, "config")?)
            .map_err(|e| NetError::Format(format!("metadata config: {e}")))?;
        let size = |key: &str, max: usize| -> Result<usize, NetError> {
            let n = config["network"][key].as_u64().unwrap_or(0) as usize;
            within(key, n, max).map(|()| n)
        };
        let (w, layers) = (size("width", MAX_WIDTH)?, size("layers", MAX_LAYERS)?);
        let (heads, ff) = (size("heads", w)?, size("feed_forward", MAX_WIDTH * 8)?);
        if !w.is_multiple_of(heads) {
            return wrong(format!("heads ({heads}) must divide width ({w})"));
        }
        let mut values: BTreeMap<String, Vec<f32>> = BTreeMap::new();
        let expected = expected_tensors(w, layers, ff);
        let packed = |name: &str| (file.tensors.get(name)).is_some_and(|t| t.dtype() == Dtype::I8);
        for name in file.tensors.keys() {
            let of = name.strip_suffix(SCALE).filter(|of| packed(of));
            let of = of.unwrap_or(name);
            if !expected.iter().any(|(e, _)| e == of) {
                return Err(NetError::Extra(name.clone()));
            }
        }
        for (name, shape) in expected {
            let tensor = (file.tensors.get(&name)).ok_or(NetError::Missing(name.clone()))?;
            let is_packed = tensor.dtype() == Dtype::I8 && shape.len() == 2;
            if !(is_packed || matches!(tensor.dtype(), Dtype::F32 | Dtype::F16)) {
                let found = tensor.dtype().to_string();
                return Err(NetError::Dtype { name, found });
            }
            if tensor.shape() != shape.as_slice() {
                return Err(NetError::Shape {
                    name,
                    expected: shape,
                    found: tensor.shape().to_vec(),
                });
            }
            let mut numbers = tensor.to_f32();
            if is_packed {
                let scale_name = format!("{name}{SCALE}");
                let scale =
                    (file.tensors.get(&scale_name)).ok_or(NetError::Missing(scale_name.clone()))?;
                if scale.dtype() != Dtype::F32 {
                    let found = scale.dtype().to_string();
                    return Err(NetError::Dtype {
                        name: scale_name,
                        found,
                    });
                }
                if scale.shape() != &shape[..1] {
                    return Err(NetError::Shape {
                        name: scale_name,
                        expected: shape[..1].to_vec(),
                        found: scale.shape().to_vec(),
                    });
                }
                for (row, scale) in numbers.chunks_exact_mut(shape[1]).zip(scale.to_f32()) {
                    row.iter_mut().for_each(|x| *x *= scale);
                }
            }
            values.insert(name, numbers);
        }
        let v = &mut values;
        Ok(BeliefNet {
            width: w,
            heads,
            card_in: lin_from(v, "card_in", w),
            seat_in: lin_from(v, "seat_in", w),
            table_in: lin_from(v, "table_in", w),
            names: values_take(v, "names"),
            blocks: (0..layers)
                .map(|l| Block {
                    norm1: norm_from(v, &format!("blocks.{l}.norm1")),
                    qkv: lin_from(v, &format!("blocks.{l}.qkv"), 3 * w),
                    proj: lin_from(v, &format!("blocks.{l}.proj"), w),
                    norm2: norm_from(v, &format!("blocks.{l}.norm2")),
                    ff1: lin_from(v, &format!("blocks.{l}.ff1"), ff),
                    ff2: lin_from(v, &format!("blocks.{l}.ff2"), w),
                })
                .collect(),
            norm: norm_from(v, "norm"),
            out: lin_from(v, "out", CARD_LOCATION_CLASSES),
        })
    }

    /// The raw card rows of one card decision, four per card in the order
    /// of the observation.
    pub fn answer(
        &self,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
    ) -> Result<Vec<f32>, NetError> {
        if tokens.len() != MAX_TOKENS * TOKEN_FIELDS
            || n_tokens > MAX_TOKENS
            || state.len() != STATE_FEATURES
        {
            return Err(NetError::Input(format!(
                "{} token values, {n_tokens} tokens, {} state features",
                tokens.len(),
                state.len()
            )));
        }
        Ok(self.forward(&Facts::new(tokens, n_tokens, state)))
    }

    fn forward(&self, facts: &Facts) -> Vec<f32> {
        let w = self.width;
        let mut x = Vec::with_capacity(TOKENS * w);
        for row in facts.cards.chunks_exact(CARD_WIDTH) {
            x.extend(self.card_in.apply(row));
        }
        for row in facts.seats.chunks_exact(SEAT_WIDTH) {
            x.extend(self.seat_in.apply(row));
        }
        for (xi, name) in x.iter_mut().zip(&self.names) {
            *xi += name;
        }
        x.extend(self.table_in.apply(&facts.table));
        for block in &self.blocks {
            self.attend_all(block, &mut x);
        }
        x.chunks_exact(w)
            .take(N_CARDS)
            .flat_map(|row| self.out.apply(&self.norm.apply(row)))
            .collect()
    }

    /// One block; every token attends to all.
    fn attend_all(&self, block: &Block, x: &mut [f32]) {
        let w = self.width;
        let size = w / self.heads;
        let scale = 1.0 / libm::sqrtf(size as f32);
        let qkv = block.qkv.apply_all(&block.norm1.apply_all(x));
        let row = |i: usize| &qkv[3 * w * i..3 * w * (i + 1)];
        let mut scores = [0f32; TOKENS];
        let mut seen = vec![0f32; x.len()];
        for (i, seen) in seen.chunks_exact_mut(w).enumerate() {
            for h in 0..self.heads {
                let (a, b) = (h * size, (h + 1) * size);
                for (j, s) in scores.iter_mut().enumerate() {
                    *s = ops::dot(&row(i)[a..b], &row(j)[w + a..w + b]) * scale;
                }
                ops::softmax_in_place(&mut scores);
                for (j, &p) in scores.iter().enumerate() {
                    for (o, &v) in seen[a..b].iter_mut().zip(&row(j)[2 * w + a..2 * w + b]) {
                        *o += p * v;
                    }
                }
            }
        }
        for (xi, y) in x.iter_mut().zip(block.proj.apply_all(&seen)) {
            *xi += y;
        }
        let mut hidden = block.ff1.apply_all(&block.norm2.apply_all(x));
        hidden.iter_mut().for_each(|h| *h = ops::gelu(*h));
        for (xi, y) in x.iter_mut().zip(block.ff2.apply_all(&hidden)) {
            *xi += y;
        }
    }
}

/// Every tensor of the network by its PyTorch name, with its shape.
fn expected_tensors(w: usize, layers: usize, ff: usize) -> Vec<(String, Vec<usize>)> {
    let mut out = vec![("names".to_string(), vec![N_CARDS + N_SEATS, w])];
    let mut linear = |name: String, rows: usize, cols: usize| {
        out.push((format!("{name}.weight"), vec![rows, cols]));
        out.push((format!("{name}.bias"), vec![rows]));
    };
    linear("card_in".into(), w, CARD_WIDTH);
    linear("seat_in".into(), w, SEAT_WIDTH);
    linear("table_in".into(), w, TABLE_WIDTH);
    linear("out".into(), CARD_LOCATION_CLASSES, w);
    for l in 0..layers {
        linear(format!("blocks.{l}.qkv"), 3 * w, w);
        linear(format!("blocks.{l}.proj"), w, w);
        linear(format!("blocks.{l}.ff1"), ff, w);
        linear(format!("blocks.{l}.ff2"), w, ff);
    }
    let norms =
        (0..layers).flat_map(|l| [format!("blocks.{l}.norm1"), format!("blocks.{l}.norm2")]);
    for name in norms.chain(["norm".to_string()]) {
        out.push((format!("{name}.weight"), vec![w]));
        out.push((format!("{name}.bias"), vec![w]));
    }
    out
}
