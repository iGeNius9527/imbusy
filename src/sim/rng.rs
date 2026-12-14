use std::time::{SystemTime, UNIX_EPOCH};

/// Lightweight, zero-dependency `Xoshiro256++` pseudo-random number generator.
///
/// Designed for deterministic simulation (`--seed`), zero heap allocations,
/// and negligible CPU cost across thousands of simulated ticks.
#[derive(Debug, Clone)]
pub struct FastRng {
    s: [u64; 4],
}

impl FastRng {
    /// Creates a deterministic PRNG from a 64-bit seed via `SplitMix64` expansion.
    pub fn from_seed(seed: u64) -> Self {
        let mut sm = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut next_sm = || {
            sm = sm.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = sm;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let mut s = [next_sm(), next_sm(), next_sm(), next_sm()];
        if s == [0; 4] {
            s[0] = 1;
        }
        Self { s }
    }

    /// Creates a PRNG seeded from high-resolution wall-clock entropy and process ID.
    pub fn from_entropy() -> (Self, u64) {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xCAFE_BABE_DEAD_BEEF);
        let pid = u64::from(std::process::id());
        let seed = nanos ^ pid.rotate_left(29) ^ 0xD1B5_4A32_D192_ED03;
        (Self::from_seed(seed), seed)
    }

    /// Forks an independent child RNG stream.
    pub fn fork(&mut self) -> Self {
        Self::from_seed(self.next_u64())
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let result = (self.s[0].wrapping_add(self.s[3]))
            .rotate_left(23)
            .wrapping_add(self.s[0]);

        let t = self.s[1] << 17;

        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];

        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);

        result
    }

    /// Returns a uniformly distributed integer in `0..upper` (returns 0 if `upper == 0`).
    #[inline]
    pub fn gen_below(&mut self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        (self.next_u64() % (upper as u64)) as usize
    }

    /// Returns a uniformly distributed integer in the inclusive range `low..=high`.
    #[inline]
    pub fn range_inclusive(&mut self, low: usize, high: usize) -> usize {
        if low >= high {
            return low;
        }
        let span = high - low + 1;
        low + self.gen_below(span)
    }

    /// Returns a float in `0.0..1.0`.
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    /// Returns `true` with probability `numerator / denominator`.
    #[inline]
    pub fn ratio(&mut self, numerator: u32, denominator: u32) -> bool {
        if denominator == 0 {
            return false;
        }
        (self.next_u64() % u64::from(denominator)) < u64::from(numerator)
    }

    /// Picks a random element from a non-empty slice.
    #[inline]
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        debug_assert!(!items.is_empty(), "FastRng::choose called on empty slice");
        let idx = self.gen_below(items.len());
        &items[idx]
    }

    /// In-place Fisher-Yates shuffle.
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = self.gen_below(i + 1);
            slice.swap(i, j);
        }
    }
}
