//! The seeds of a session (spec 019, readings 4 and 11): one session seed
//! from `crypto.getRandomValues` gives the cards of every deal and the
//! first dealer. No OS randomness in the module.

use tarok_engine::Seat;

/// SplitMix64's output function: a fixed mixing of 64 bits.
pub(crate) const fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The seed of the cards of deal `deal` (1, 2, …) of a session.
pub const fn deal_seed(session_seed: u64, deal: u64) -> u64 {
    mix(mix(session_seed ^ 0xDEA1_5EED_0019_0001) ^ deal.wrapping_add(0x0019_0000_0000_0002))
}

/// The dealer of the first deal of a session. Then the dealer moves one
/// seat in order of play per deal, as in the engine's runs.
pub const fn first_dealer(session_seed: u64) -> Seat {
    Seat::ALL[(mix(session_seed ^ 0xD1A1_E500_0019_0003) % 4) as usize]
}
