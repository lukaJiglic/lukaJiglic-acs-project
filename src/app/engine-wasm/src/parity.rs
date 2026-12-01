//! Helpers of the parity tests (spec 019, criterion 8). The Node test
//! does the same in JavaScript, so both sides make the same choices and
//! the same digests.

use crate::seeds::mix;

/// A seeded picker: SplitMix64. `index(n)` is the next number mod `n`; the
/// small bias does not matter, both sides share it.
#[derive(Clone, Debug)]
pub struct Picker {
    state: u64,
}

impl Picker {
    pub fn new(seed: u64) -> Picker {
        Picker { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        // mix() adds the golden gamma itself, so this is SplitMix64.
        let out = mix(self.state);
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        out
    }

    /// A position in `0..n`.
    pub fn index(&mut self, n: usize) -> usize {
        assert!(n > 0, "no legal action");
        (self.next_u64() % n as u64) as usize
    }
}

/// FNV-1a over 16-bit values, two bytes each, low byte first.
#[derive(Clone, Copy, Debug)]
pub struct Digest(u64);

impl Default for Digest {
    fn default() -> Digest {
        Digest(0xCBF2_9CE4_8422_2325)
    }
}

impl Digest {
    pub fn push(&mut self, value: u16) {
        for byte in value.to_le_bytes() {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }

    pub fn extend(&mut self, values: &[u16]) {
        for &v in values {
            self.push(v);
        }
    }

    /// 16 lower-case hex digits.
    pub fn hex(self) -> String {
        format!("{:016x}", self.0)
    }
}
