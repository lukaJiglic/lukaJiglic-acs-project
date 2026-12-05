//! The trained network in the module (spec 020, criteria 26 to 29): the
//! engine's forward pass (`tarok_engine::net`), weights from bytes, one
//! cache per seat. Plain Rust, tested natively; [`crate::wasm`] exports it.
//!
//! Outputs cross the boundary as one array of [`OUTPUT_LEN`] floats:
//! logits (160, -inf at illegal slots), q (160), value (10), partner (4),
//! cards (54 × 4, card-major).

use tarok_engine::encode::{self, MAX_TOKENS, N_ACTIONS, STATE_FEATURES, TOKEN_FIELDS};
use tarok_engine::net::{Cache, NetError, Network, Outputs};
use tarok_engine::{Game, Seat};

/// 160 + 160 + 10 + 4 + 216.
pub const OUTPUT_LEN: usize = 550;

/// The outputs as one array, in the order of the module text.
pub fn pack(o: &Outputs) -> Vec<f32> {
    let mut v = Vec::with_capacity(OUTPUT_LEN);
    v.extend_from_slice(&o.logits);
    v.extend_from_slice(&o.q);
    v.extend_from_slice(&o.value);
    v.extend_from_slice(&o.partner);
    v.extend_from_slice(&o.cards);
    v
}

/// What a seat sees at its decision, as the network reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    /// 128 tokens of 5 fields.
    pub tokens: Vec<i16>,
    pub n_tokens: usize,
    pub state: Vec<f32>,
    pub mask: Vec<bool>,
}

/// The observation of `seat` in `game`, written by the engine's encoder
/// (`docs/encoding.md`), as training reads it.
pub fn observe(game: &Game, seat: Seat) -> Observation {
    let mut tokens = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
    let n_tokens = encode::write_tokens(game, seat, &mut tokens);
    let mut state = vec![0f32; STATE_FEATURES];
    encode::write_state(game, seat, &mut state);
    let mut mask = vec![false; N_ACTIONS];
    encode::write_mask(game, seat, &mut mask);
    Observation {
        tokens,
        n_tokens,
        state,
        mask,
    }
}

/// A loaded network.
pub struct Model {
    net: Network,
}

impl Model {
    pub fn from_bytes(bytes: &[u8]) -> Result<Model, NetError> {
        Ok(Model {
            net: Network::from_bytes(bytes)?,
        })
    }

    pub fn network(&self) -> &Network {
        &self.net
    }

    /// One decision from its whole prefix.
    pub fn prefix(
        &self,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
        mask: &[bool],
    ) -> Result<Vec<f32>, NetError> {
        Ok(pack(
            &self.net.forward_prefix(tokens, n_tokens, state, mask)?,
        ))
    }

    pub fn new_seat(&self) -> SeatAgent {
        SeatAgent {
            cache: self.net.new_cache(),
        }
    }
}

/// One seat's agent: the cache of its tokens in the current deal.
pub struct SeatAgent {
    cache: Cache,
}

impl SeatAgent {
    pub fn step(
        &mut self,
        model: &Model,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
        mask: &[bool],
    ) -> Result<Vec<f32>, NetError> {
        Ok(pack(&model.net.step(
            &mut self.cache,
            tokens,
            n_tokens,
            state,
            mask,
        )?))
    }

    pub fn len(&self) -> usize {
        self.cache.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }

    /// Keeps the first `n` tokens (review and undo).
    pub fn truncate(&mut self, n: usize) {
        self.cache.truncate(n);
    }

    /// A new deal.
    pub fn clear(&mut self) {
        self.cache.clear();
    }
}
