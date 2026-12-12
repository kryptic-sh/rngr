//! Cross-checks against the generators infr hand-copied, which this crate replaces. Each `mod`
//! is a verbatim copy of the function named in its source path (doc comments dropped, visibility
//! and unused methods trimmed); the tests compare 10,000 outputs per seed.

use rngr::{Lcg32, SplitMix64, XorShift64, splitmix64};

const SEEDS: [u64; 6] = [0, 1, 2, 0x9E37_79B9_7F4A_7C15, 0xC0FFEE, u64::MAX];
const DRAWS: usize = 10_000;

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
