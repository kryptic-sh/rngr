use crate::below_u64;

/// SplitMix64's state increment: the odd 64-bit approximation of the golden ratio. It is also
/// what [`XorShift64::new`](crate::XorShift64::new) puts in place of a zero seed.
pub const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64's output for state `x` (G. Steele, D. Lea and C. Flood, "Fast splittable
/// pseudorandom number generators", OOPSLA 2014; the reference code is
/// <https://prng.di.unimi.it/splitmix64.c>): add [`GOLDEN_GAMMA`], then apply the finaliser.
///
/// A bijection on `u64` that spreads nearby inputs across the whole range, which is what a seed
/// needs before it seeds a weaker generator. The `k`-th output (from 1) of a [`SplitMix64`]
/// seeded `s` is `splitmix64(s + (k - 1) * GOLDEN_GAMMA)`, wrapping.
///
/// ```
/// assert_eq!(rngr::splitmix64(0), 0xE220_A839_7B1D_CDAF);
/// ```
#[must_use]
pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(GOLDEN_GAMMA);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The SplitMix64 generator (see [`splitmix64`] for the reference): any seed is legal, `0`
/// included, and its stream is the published one.
///
/// ```
/// use rngr::SplitMix64;
///
/// let mut rng = SplitMix64::new(0);
/// assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
/// assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    /// A generator from `seed`, any value.
    ///
    /// ```
    /// assert_eq!(rngr::SplitMix64::new(3).state(), 3);
    /// ```
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The current state: the seed advanced by one [`GOLDEN_GAMMA`] per draw.
    ///
    /// ```
    /// let mut rng = rngr::SplitMix64::new(0);
    /// rng.next_u64();
    /// assert_eq!(rng.state(), rngr::GOLDEN_GAMMA);
    /// ```
    #[must_use]
    pub fn state(&self) -> u64 {
        self.0
    }

    /// The next 64 bits.
    ///
    /// ```
    /// let mut rng = rngr::SplitMix64::new(0);
    /// assert_eq!(rng.next_u64(), rngr::splitmix64(0));
    /// ```
    pub fn next_u64(&mut self) -> u64 {
        let out = splitmix64(self.0);
        self.0 = self.0.wrapping_add(GOLDEN_GAMMA);
        out
    }

    /// Exactly uniform in `0..n`, as [`XorShift64::below`](crate::XorShift64::below) is.
    ///
    /// # Panics
    ///
    /// Panics if `n` is `0`.
    ///
    /// ```
    /// let mut rng = rngr::SplitMix64::new(1);
    /// assert!(rng.below(4) < 4);
    /// ```
    pub fn below(&mut self, n: u64) -> u64 {
        below_u64(n, || self.next_u64())
    }
}
