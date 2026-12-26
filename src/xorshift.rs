use crate::below_u64;
use crate::splitmix::{
    GOLDEN_GAMMA,
    splitmix64,
};

/// One xorshift64 step with Marsaglia's 13/7/17 triple, for a caller that keeps the state in a
/// bare `u64`. `0` is a fixed point, so a state must not be `0`; [`XorShift64::new`] sees to it.
///
/// ```
/// assert_eq!(rngr::xorshift64_step(1), 0x4082_2041);
/// ```
#[must_use]
pub fn xorshift64_step(mut x: u64) -> u64 {
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

/// xorshift64 (G. Marsaglia, "Xorshift RNGs", Journal of Statistical Software 8(14), 2003) with
/// the `<<13 >>7 <<17` triple: 64 bits of state, period `2^64 - 1`.
///
/// Fast and small, and good enough for test data and sampling. Its low bits are weaker than its
/// high bits, which is why [`next_u32`](Self::next_u32), [`next_f32`](Self::next_f32) and
/// [`next_f64`](Self::next_f64) read the top of the word.
///
/// ```
/// use rngr::XorShift64;
///
/// let mut rng = XorShift64::new(1);
/// assert_eq!(rng.next_u64(), 0x4082_2041);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XorShift64(u64);

impl XorShift64 {
    /// A generator whose state is `seed`; the one illegal state, `0`, is replaced by
    /// [`GOLDEN_GAMMA`], so every other seed is its own distinct stream.
    ///
    /// A small seed gives a small state, and one step leaves it small, so the first draws of
    /// seeds like 1 or 42 are tiny numbers. Use [`from_mixed`](Self::from_mixed) when the seed is
    /// a small human-picked number.
    ///
    /// ```
    /// use rngr::{GOLDEN_GAMMA, XorShift64};
    ///
    /// assert_eq!(XorShift64::new(0), XorShift64::new(GOLDEN_GAMMA));
    /// ```
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { GOLDEN_GAMMA } else { seed })
    }

    /// A generator seeded through [`splitmix64`] first, so nearby seeds give unrelated streams
    /// and a small seed does not open with a tiny draw. Equal to `new(splitmix64(seed))`.
    ///
    /// ```
    /// use rngr::{XorShift64, splitmix64};
    ///
    /// assert_eq!(XorShift64::from_mixed(7), XorShift64::new(splitmix64(7)));
    /// ```
    #[must_use]
    pub fn from_mixed(seed: u64) -> Self {
        Self::new(splitmix64(seed))
    }

    /// The current state, which [`new`](Self::new) accepts back as a seed to resume the stream.
    ///
    /// ```
    /// use rngr::XorShift64;
    ///
    /// let mut a = XorShift64::new(9);
    /// a.next_u64();
    /// let mut b = XorShift64::new(a.state());
    /// assert_eq!(a.next_u64(), b.next_u64());
    /// ```
    #[must_use]
    pub fn state(&self) -> u64 {
        self.0
    }

    /// The next 64 bits.
    ///
    /// ```
    /// let mut rng = rngr::XorShift64::new(1);
    /// assert_eq!(rng.next_u64(), 0x4082_2041);
    /// assert_eq!(rng.next_u64(), 0x1000_4106_0c01_1441);
    /// ```
    pub fn next_u64(&mut self) -> u64 {
        self.0 = xorshift64_step(self.0);
        self.0
    }

    /// The next 32 bits: the top half of [`next_u64`](Self::next_u64).
    ///
    /// ```
    /// let mut rng = rngr::XorShift64::new(0x1234_5678_9abc_def0);
    /// let mut same = rng.clone();
    /// assert_eq!(u64::from(rng.next_u32()), same.next_u64() >> 32);
    /// ```
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Uniform in `[0, 1)` from the top 24 bits, so every value is exact in an `f32`.
    ///
    /// ```
    /// let mut rng = rngr::XorShift64::new(0x1234_5678_9abc_def0);
    /// let x = rng.next_f32();
    /// assert!((0.0..1.0).contains(&x));
    /// ```
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in `[0, 1)` from the top 53 bits, so every value is exact in an `f64`.
    ///
    /// ```
    /// let mut rng = rngr::XorShift64::new(0x1234_5678_9abc_def0);
    /// let x = rng.next_f64();
    /// assert!((0.0..1.0).contains(&x));
    /// ```
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Exactly uniform in `0..n`, by Lemire's multiply-shift with rejection ("Fast Random Integer
    /// Generation in an Interval", ACM TOMACS 2019): no modulo bias, and one draw almost always.
    ///
    /// It is **not** `next_u64() % n`. A caller migrating from the modulo form gets a different
    /// sequence from the same seed (the two share no guarantee), so any trace or
    /// golden value recorded from the modulo form has to be recorded again.
    ///
    /// # Panics
    ///
    /// Panics if `n` is `0`.
    ///
    /// ```
    /// let mut rng = rngr::XorShift64::new(5);
    /// assert!((0..10).all(|_| rng.below(3) < 3));
    /// ```
    pub fn below(&mut self, n: u64) -> u64 {
        below_u64(n, || self.next_u64())
    }
}

/// The state a zero seed becomes in [`XorShift32::new`]: the 32-bit golden ratio,
/// `floor(2^32 / phi)`, the width-32 counterpart of [`GOLDEN_GAMMA`].
const XORSHIFT32_ZERO_SEED: u32 = 0x9E37_79B9;

/// xorshift32 (G. Marsaglia, "Xorshift RNGs", Journal of Statistical Software 8(14), 2003) with
/// the `<<13 >>17 <<5` triple: 32 bits of state, period `2^32 - 1`.
///
/// Small and weak, kept for callers that need exactly this sequence. Prefer
/// [`XorShift64`] for new code.
///
/// ```
/// use rngr::XorShift32;
///
/// let mut rng = XorShift32::new(1);
/// assert_eq!(rng.next_u32(), 0x0004_2021);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XorShift32(u32);

impl XorShift32 {
    /// A generator whose state is `seed`; the one illegal state, `0` (the fixed point), is
    /// replaced by `0x9E37_79B9`, so every other seed is its own distinct stream.
    ///
    /// ```
    /// use rngr::XorShift32;
    ///
    /// assert_eq!(XorShift32::new(0), XorShift32::new(0x9E37_79B9));
    /// assert_eq!(XorShift32::new(7).state(), 7);
    /// ```
    #[must_use]
    pub fn new(seed: u32) -> Self {
        Self(if seed == 0 {
            XORSHIFT32_ZERO_SEED
        } else {
            seed
        })
    }

    /// The current state, which [`new`](Self::new) accepts back as a seed to resume the stream.
    ///
    /// ```
    /// use rngr::XorShift32;
    ///
    /// let mut a = XorShift32::new(9);
    /// a.next_u32();
    /// let mut b = XorShift32::new(a.state());
    /// assert_eq!(a.next_u32(), b.next_u32());
    /// ```
    #[must_use]
    pub fn state(&self) -> u32 {
        self.0
    }

    /// Advance and return the new state.
    ///
    /// ```
    /// let mut rng = rngr::XorShift32::new(1);
    /// assert_eq!(rng.next_u32(), 0x0004_2021);
    /// assert_eq!(rng.next_u32(), 0x0408_0601);
    /// ```
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}
