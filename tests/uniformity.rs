//! `below` gives a roughly even spread and stays in range; exactness is tested by the rejection
//! unit tests in `src/lib.rs`.

use rngr::{
    SplitMix64,
    XorShift64,
};

/// Pearson's chi-square statistic of `counts` against a uniform expectation.
fn chi_square(counts: &[u32]) -> f64 {
    let total: u32 = counts.iter().sum();
    let expected = f64::from(total) / counts.len() as f64;
    counts
        .iter()
        .map(|&c| (f64::from(c) - expected).powi(2) / expected)
        .sum()
}

/// With 6 buckets there are 5 degrees of freedom; the 99.99th percentile of chi-square(5) is
/// about 25.7. A fixed seed makes the run repeatable, so this bound is not a flake rate: it is
/// loose enough that a correct generator passes and tight enough that a stuck or skewed one
/// (below) does not.
const CHI_SQUARE_BOUND_DF5: f64 = 25.7;

#[test]
fn below_6_is_uniform_over_xorshift64() {
    let mut rng = XorShift64::from_mixed(2026);
    let mut counts = [0u32; 6];
    for _ in 0..60_000 {
        counts[rng.below(6) as usize] += 1;
    }
    let stat = chi_square(&counts);
    assert!(
        stat < CHI_SQUARE_BOUND_DF5,
        "chi-square {stat} over {counts:?}"
    );
}

#[test]
fn below_6_is_uniform_over_splitmix64() {
    let mut rng = SplitMix64::new(2026);
    let mut counts = [0u32; 6];
    for _ in 0..60_000 {
        counts[rng.below(6) as usize] += 1;
    }
    let stat = chi_square(&counts);
    assert!(
        stat < CHI_SQUARE_BOUND_DF5,
        "chi-square {stat} over {counts:?}"
    );
}

/// The bound can fail: a generator that always answers 0 or leans on one bucket exceeds it.
#[test]
fn the_chi_square_bound_rejects_a_skewed_count() {
    assert!(chi_square(&[20_000, 10_000, 10_000, 10_000, 5_000, 5_000]) > CHI_SQUARE_BOUND_DF5);
    assert!(chi_square(&[60_000, 0, 0, 0, 0, 0]) > CHI_SQUARE_BOUND_DF5);
}

#[test]
fn below_stays_in_range_for_awkward_n() {
    let mut rng = XorShift64::from_mixed(1);
    for n in [1, 2, 3, 7, 1000, (1 << 63) + 1, u64::MAX] {
        for _ in 0..1000 {
            assert!(rng.below(n) < n, "n = {n}");
        }
    }
}
