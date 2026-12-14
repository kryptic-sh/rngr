/// A 32-bit linear congruential generator, `x' = x * 1664525 + 1013904223` modulo `2^32` (the
/// constants of Numerical Recipes, "Quick and Dirty" generator), as test payload makers use it.
///
/// Its low bits have tiny periods, so the byte it hands out comes from the high half of the
/// state. It is for filler data only; reach for [`XorShift64`](crate::XorShift64) otherwise.
///
/// ```
/// use rngr::Lcg32;
///
/// let mut lcg = Lcg32::new(0);
/// assert_eq!(lcg.next_u32(), 1_013_904_223);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lcg32(u32);

impl Lcg32 {
    /// A generator from `seed`, any value (`0` included).
    ///
    /// ```
    /// assert_eq!(rngr::Lcg32::new(5).state(), 5);
    /// ```
    #[must_use]
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// The current state.
    ///
    /// ```
    /// let mut lcg = rngr::Lcg32::new(0);
    /// lcg.next_u32();
    /// assert_eq!(lcg.state(), 1_013_904_223);
    /// ```
    #[must_use]
    pub fn state(&self) -> u32 {
        self.0
    }

    /// Advance and return the new state.
    ///
    /// ```
    /// let mut lcg = rngr::Lcg32::new(1);
    /// assert_eq!(lcg.next_u32(), 1_015_568_748);
    /// ```
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }

    /// Advance and return bits 16 to 23 of the new state.
    ///
    /// ```
    /// let mut lcg = rngr::Lcg32::new(1);
    /// assert_eq!(lcg.next_u8(), (1_015_568_748u32 >> 16) as u8);
    /// ```
    pub fn next_u8(&mut self) -> u8 {
        (self.next_u32() >> 16) as u8
    }

    /// Fill `buf` with bytes, one [`next_u8`](Self::next_u8) each.
    ///
    /// ```
    /// let mut buf = [0u8; 4];
    /// rngr::Lcg32::new(1).fill_bytes(&mut buf);
    /// assert_eq!(buf[0], (1_015_568_748u32 >> 16) as u8);
    /// ```
    pub fn fill_bytes(&mut self, buf: &mut [u8]) {
        for byte in buf {
            *byte = self.next_u8();
        }
    }
}

/// A 64-bit linear congruential generator, `x' = x * 6364136223846793005 + 1442695040888963407`
/// modulo `2^64` (the multiplier of Knuth's MMIX and of PCG's default stream), as test payload
/// makers use it.
///
/// Its low bits have short periods, so callers read the high bits of the state: a byte from
/// bits 33 to 40, say, or [`next_u32`](Self::next_u32), the top half. Mapping the state to a
/// float is left to the caller, since sites differ in which bits they take. It is for filler
/// data only; reach for [`XorShift64`](crate::XorShift64) otherwise.
///
/// ```
/// use rngr::Lcg64;
///
/// let mut lcg = Lcg64::new(0);
/// assert_eq!(lcg.next_u64(), 1_442_695_040_888_963_407);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lcg64(u64);

impl Lcg64 {
    /// A generator from `seed`, any value (`0` included).
    ///
    /// ```
    /// assert_eq!(rngr::Lcg64::new(5).state(), 5);
    /// ```
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The current state.
    ///
    /// ```
    /// let mut lcg = rngr::Lcg64::new(0);
    /// lcg.next_u64();
    /// assert_eq!(lcg.state(), 1_442_695_040_888_963_407);
    /// ```
    #[must_use]
    pub fn state(&self) -> u64 {
        self.0
    }

    /// Advance and return the new state.
    ///
    /// ```
    /// let mut lcg = rngr::Lcg64::new(1);
    /// assert_eq!(lcg.next_u64(), 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407);
    /// ```
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }

    /// Advance and return the top 32 bits of the new state.
    ///
    /// ```
    /// let mut lcg = rngr::Lcg64::new(0);
    /// assert_eq!(lcg.next_u32(), (1_442_695_040_888_963_407u64 >> 32) as u32);
    /// ```
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }
}
