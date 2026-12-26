//! Cross-checks against the generators infr hand-copied, which this crate replaces. Each `mod`
//! is a verbatim copy of the function named in its source path (doc comments dropped, visibility
//! and unused methods trimmed); the tests compare 10,000 outputs per seed.

use rngr::{
    Lcg32,
    Lcg64,
    SplitMix64,
    XorShift32,
    XorShift64,
    splitmix64,
};

/// The first six are the shared base; the rest are the plain literal seeds infr's 64-bit LCG
/// sites use (`turbo.rs`, `mmq_wide_bn_determinism.rs`).
const SEEDS: [u64; 9] = [
    0,
    1,
    2,
    0x9E37_79B9_7F4A_7C15,
    0xC0FFEE,
    u64::MAX,
    0x1234_5678,
    0xBEEF,
    0x5eed,
];
const DRAWS: usize = 10_000;

/// The xorshift32 seeds infr uses (`ops.rs`, `math_bench.rs`, `recorder.rs`), then 1, 2 and the
/// 64-bit seeds above truncated to 32 bits (`u64::MAX` becomes `u32::MAX`). A zero seed is left
/// out of the copy comparisons: infr's copies would sit at the fixed point, forever `0`, while
/// rngr replaces it; the replacement is pinned in `known_values.rs` instead.
const SEEDS_32: [u32; 10] = [
    0x1234_5678,
    0x2545_f491,
    0x9e37_79b9,
    0x85eb_ca6b,
    0xc2b2_ae35,
    1,
    2,
    0xC0FFEE,
    0x7F4A_7C15,
    u32::MAX,
];

/// Copy of `XorShift64` in infr `crates/infr-core/src/pager/shapes.rs`, without `below` (a
/// modulo, which rngr's `below` deliberately is not).
mod shapes {
    pub struct XorShift64(u64);

    impl XorShift64 {
        pub fn new(seed: u64) -> Self {
            Self(if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            })
        }

        pub fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        pub fn next_f64(&mut self) -> f64 {
            (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
        }
    }
}

/// Copies from infr `crates/infr-llama/src/sampling.rs`: `SPLITMIX64_GAMMA`, `splitmix64`,
/// `legal_xorshift_state`, `next_uniform`, and `resolve_seed`'s explicit-seed arm
/// (`legal_xorshift_state(splitmix64(s))`).
mod sampling {
    const SPLITMIX64_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

    pub fn splitmix64(x: u64) -> u64 {
        let mut z = x.wrapping_add(SPLITMIX64_GAMMA);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn legal_xorshift_state(seed: u64) -> u64 {
        if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        }
    }

    pub fn next_uniform(rng: &mut u64) -> f32 {
        let mut x = *rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *rng = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn explicit_seed_state(s: u64) -> u64 {
        legal_xorshift_state(splitmix64(s))
    }
}

/// Copy of `lcg_bytes` in infr `crates/infr-testkit/src/lib.rs`.
fn lcg_bytes(mut seed: u32, n: usize) -> Vec<u8> {
    (0..n)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as u8
        })
        .collect()
}

/// Copy of `Rng` in infr `crates/infr-vulkan/tests/kq_fma_gemv.rs`, which other test files
/// repeat: the state is stepped, then its bits 33 to 40 are read.
mod kq_fma_gemv {
    pub struct Rng(pub u64);

    impl Rng {
        pub fn byte(&mut self) -> u8 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 33) as u8
        }
    }
}

/// Copy of `lcg` in infr `crates/infr-cpu/src/kernels.rs` (and
/// `crates/infr-cpu/src/dequant_row.rs`, `crates/infr-metal/tests/parity.rs`): the state is
/// stepped in place and returned.
fn kernels_lcg(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

/// Copy of the `next` closure in infr `crates/infr-cpu/tests/mul_add_exact.rs`.
fn mul_add_exact_stream(n: usize, seed: u64) -> Vec<u32> {
    let mut s: u64 = seed;
    let mut next = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 32) as u32
    };
    (0..n).map(|_| next()).collect()
}

/// Copy of the xorshift32 body in `scattered` in infr `crates/infr-core/tests/math_bench.rs`.
fn math_bench_xorshift32(n: usize, seed: u32) -> Vec<u32> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            s
        })
        .collect()
}

/// Copy of the `next` closure in infr `crates/infr-vulkan/src/ops.rs` (the other one there has
/// the same body, with seed `0x2545_f491`).
fn ops_xorshift32(n: usize, seed: u32) -> Vec<u32> {
    let mut seed = seed;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    (0..n).map(|_| next()).collect()
}

/// Copy of the K-row generator in infr `crates/infr-vulkan/src/recorder.rs` (seed
/// `0x1234_5678`): the xorshift32 step and its `% 1999` draw.
fn recorder_xorshift32_draws(n: usize, seed: u32) -> Vec<f32> {
    let mut state = seed;
    let mut ki = Vec::with_capacity(n);
    for _ in 0..n {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        ki.push(((state % 1999) as f32 - 999.0) / 1024.0);
    }
    ki
}

#[test]
fn xorshift64_matches_the_pager_shapes_copy() {
    for seed in SEEDS {
        let mut ours = XorShift64::new(seed);
        let mut theirs = shapes::XorShift64::new(seed);
        for i in 0..DRAWS {
            assert_eq!(
                ours.next_u64(),
                theirs.next_u64(),
                "seed {seed:#x}, draw {i}"
            );
        }
    }
}

#[test]
fn next_f64_matches_the_pager_shapes_copy() {
    for seed in SEEDS {
        let mut ours = XorShift64::new(seed);
        let mut theirs = shapes::XorShift64::new(seed);
        for i in 0..DRAWS {
            assert_eq!(
                ours.next_f64().to_bits(),
                theirs.next_f64().to_bits(),
                "seed {seed:#x}, draw {i}"
            );
        }
    }
}

#[test]
fn next_f32_matches_the_samplers_next_uniform() {
    for seed in SEEDS {
        let mut ours = XorShift64::new(sampling::legal_xorshift_state(seed));
        let mut state = sampling::legal_xorshift_state(seed);
        for i in 0..DRAWS {
            assert_eq!(
                ours.next_f32().to_bits(),
                sampling::next_uniform(&mut state).to_bits(),
                "seed {seed:#x}, draw {i}"
            );
            assert_eq!(ours.state(), state);
        }
    }
}

#[test]
fn from_mixed_matches_the_samplers_explicit_seed_state() {
    for seed in SEEDS {
        assert_eq!(
            XorShift64::from_mixed(seed).state(),
            sampling::explicit_seed_state(seed)
        );
    }
}

#[test]
fn splitmix64_matches_the_sampler_copy() {
    for seed in SEEDS {
        let mut x = seed;
        let mut stream = SplitMix64::new(seed);
        for i in 0..DRAWS {
            let want = sampling::splitmix64(x);
            assert_eq!(splitmix64(x), want, "seed {seed:#x}, input {i}");
            assert_eq!(stream.next_u64(), want, "seed {seed:#x}, draw {i}");
            x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        }
    }
}

#[test]
fn lcg32_bytes_match_the_testkit_copy() {
    for seed in SEEDS {
        let seed = seed as u32;
        let want = lcg_bytes(seed, DRAWS);
        let mut got = vec![0u8; DRAWS];
        Lcg32::new(seed).fill_bytes(&mut got);
        assert_eq!(got, want, "seed {seed:#x}");
    }
}

#[test]
fn lcg64_bytes_match_the_vulkan_test_rng_copy() {
    for seed in SEEDS {
        let mut ours = Lcg64::new(seed);
        let mut theirs = kq_fma_gemv::Rng(seed);
        for i in 0..DRAWS {
            assert_eq!(
                (ours.next_u64() >> 33) as u8,
                theirs.byte(),
                "seed {seed:#x}, draw {i}"
            );
            assert_eq!(ours.state(), theirs.0, "seed {seed:#x}, draw {i}");
        }
    }
}

#[test]
fn lcg64_matches_the_kernels_copy_that_returns_the_state() {
    for seed in SEEDS {
        let mut ours = Lcg64::new(seed);
        let mut state = seed;
        for i in 0..DRAWS {
            assert_eq!(
                ours.next_u64(),
                kernels_lcg(&mut state),
                "seed {seed:#x}, draw {i}"
            );
        }
    }
}

#[test]
fn lcg64_next_u32_matches_the_mul_add_exact_copy() {
    for seed in SEEDS {
        let want = mul_add_exact_stream(DRAWS, seed);
        let mut ours = Lcg64::new(seed);
        let got: Vec<u32> = (0..DRAWS).map(|_| ours.next_u32()).collect();
        assert_eq!(got, want, "seed {seed:#x}");
    }
}

#[test]
fn xorshift32_matches_the_math_bench_copy() {
    for seed in SEEDS_32 {
        let want = math_bench_xorshift32(DRAWS, seed);
        let mut ours = XorShift32::new(seed);
        let got: Vec<u32> = (0..DRAWS).map(|_| ours.next_u32()).collect();
        assert_eq!(got, want, "seed {seed:#x}");
    }
}

#[test]
fn xorshift32_matches_the_ops_copy() {
    for seed in SEEDS_32 {
        let want = ops_xorshift32(DRAWS, seed);
        let mut ours = XorShift32::new(seed);
        let got: Vec<u32> = (0..DRAWS).map(|_| ours.next_u32()).collect();
        assert_eq!(got, want, "seed {seed:#x}");
    }
}

#[test]
fn xorshift32_states_give_the_recorder_copys_draws() {
    for seed in SEEDS_32 {
        let want = recorder_xorshift32_draws(DRAWS, seed);
        let mut ours = XorShift32::new(seed);
        let got: Vec<f32> = (0..DRAWS)
            .map(|_| ((ours.next_u32() % 1999) as f32 - 999.0) / 1024.0)
            .collect();
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got), bits(&want), "seed {seed:#x}");
    }
}
