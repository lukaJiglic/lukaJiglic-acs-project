//! The trained network in the module (spec 020, criteria 26 to 29): the
//! engine's forward pass (`tarok_engine::net`), weights from bytes, one
//! cache per seat. Plain Rust, tested natively; [`crate::wasm`] exports it.
//!
//! Since spec 022 the model, the seat's cache and the packing live in
//! `tarok-bots` (`net.rs`), shared with the arena and the net bot. This
//! file keeps the observation of a seat from the game, for the module's
//! raw game and its tests.
//!
//! Outputs cross the boundary as one array of [`OUTPUT_LEN`] floats:
//! logits (160, -inf at illegal slots), q (160), value (10), partner (4),
//! cards (54 × 4, card-major).

pub use tarok_bots::net::{Model, OUTPUT_LEN, Observation, SeatAgent, pack};
use tarok_engine::{ActionSet, Game, Seat};

/// What `seat` sees in `game`, as the network reads it: the engine's
/// encoder from the seat's views (spec 022, criterion 1).
pub fn observe(game: &Game, seat: Seat) -> Observation {
    let legal = if game.to_act() == Some(seat) {
        game.legal_actions()
    } else {
        ActionSet::EMPTY
    };
    tarok_bots::net::observe_views(game.public(), game.private(seat), legal)
}
