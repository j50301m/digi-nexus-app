//! A tiny deterministic PRNG (SplitMix64). `engine-core`'s own SplitMix64 is `pub(crate)`,
//! so the bot subsystem carries its own ~10-line copy rather than widening the engine's API.
//! Seeded explicitly by the caller (from the match seed) — no wall clock, no global state —
//! so every bot decision is reproducible.

/// SplitMix64 — a fast, well-distributed 64-bit generator with a single `u64` of state.
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// Seed the generator. Any `u64` is a valid seed.
    pub fn seeded(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }

    /// The next 64-bit value (advances the state).
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A uniformly-random index in `0..n`. Returns `0` when `n == 0` (callers must guard the
    /// empty case themselves — this never indexes, so it cannot panic).
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    /// A random boolean.
    pub fn bool(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = SplitMix64::seeded(42);
        let mut b = SplitMix64::seeded(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let mut a = SplitMix64::seeded(1);
        let mut b = SplitMix64::seeded(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn below_is_in_range_and_zero_safe() {
        let mut r = SplitMix64::seeded(9);
        assert_eq!(r.below(0), 0);
        for _ in 0..200 {
            assert!(r.below(5) < 5);
        }
    }
}
