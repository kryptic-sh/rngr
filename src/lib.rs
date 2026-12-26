//! Tiny, dependency-free, seeded pseudo-random generators for tests and sampling.
//!
//! Every generator is a few lines of integer arithmetic with a published definition, so a seed
//! gives the same sequence on every platform and every release. They are **not** cryptographic:
//! never use them for keys, tokens or anything an attacker must not predict.
//!
//! - [`XorShift64`]: Marsaglia's xorshift64 with the 13/7/17 triple, the workhorse.
//! - [`XorShift32`]: the 32-bit xorshift with the 13/17/5 triple, for sequences that need it.
//! - [`SplitMix64`] and [`splitmix64`]: Steele, Lea and Flood's mixer, for seeding.
//! - [`Lcg32`]: the 32-bit linear congruential generator that makes cheap byte payloads.
//! - [`Lcg64`]: the 64-bit linear congruential generator (Knuth's MMIX constants).
//!
//! ```
//! use rngr::XorShift64;
//!
//! let mut rng = XorShift64::from_mixed(42);
//! let roll = rng.below(6) + 1;
//! assert!((1..=6).contains(&roll));
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod lcg;
mod splitmix;
mod xorshift;

pub use lcg::{
    Lcg32,
    Lcg64,
};
pub use splitmix::{
    GOLDEN_GAMMA,
    SplitMix64,
    splitmix64,
};
pub use xorshift::{
    XorShift32,
    XorShift64,
    xorshift64_step,
};

/// An unbiased draw in `0..n` from a source of uniform `u64`s: Lemire's multiply-shift with
/// rejection ("Fast Random Integer Generation in an Interval", ACM TOMACS 2019).
///
/// `next` is called once per attempt, and again only on the rare rejection (fewer than `n` of
/// the `2^64` values, so the odds are below `n / 2^64`).
fn below_u64(n: u64, mut next: impl FnMut() -> u64) -> u64 {
    assert!(n > 0, "below(0) has no value to return");
    let mut m = u128::from(next()) * u128::from(n);
    // The low half is the position inside this value's bucket; a low half under `2^64 mod n`
    // is in the short bucket that would make some values likelier than others.
    if (m as u64) < n {
        let threshold = n.wrapping_neg() % n;
        while (m as u64) < threshold {
            m = u128::from(next()) * u128::from(n);
        }
    }
    (m >> 64) as u64
}

#[cfg(test)]
mod tests {
    use super::below_u64;

    /// `2^64 mod 3` is 1, so a draw of 0 lands in the short bucket (low half 0 < 1) and is
    /// thrown away; the next draw, 1, is kept and maps to 0.
    #[test]
    fn a_draw_in_the_short_bucket_is_rejected_and_redrawn() {
        let mut script = [0u64, 1].into_iter();
        let mut calls = 0;
        let got = below_u64(3, || {
            calls += 1;
            script.next().unwrap()
        });
        assert_eq!((got, calls), (0, 2));
    }

    /// A draw whose low half is at or above the threshold is kept at once.
    #[test]
    fn a_draw_outside_the_short_bucket_is_kept() {
        let mut calls = 0;
        let got = below_u64(3, || {
            calls += 1;
            u64::MAX
        });
        assert_eq!((got, calls), (2, 1));
    }
}
