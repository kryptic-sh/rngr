//! Each generator against values that did not come from rngr: the published algorithms, computed
//! outside Rust (Python), the published SplitMix64 outputs, and the outputs of infr's own step
//! code run as a standalone program.

use rngr::{
    GOLDEN_GAMMA,
    Lcg32,
    Lcg64,
    SplitMix64,
    XorShift32,
    XorShift64,
    splitmix64,
    xorshift64_step,
};

#[test]
fn xorshift64_from_seed_1_matches_the_13_7_17_definition() {
    let mut rng = XorShift64::new(1);
    for want in [
        0x4082_2041,
        0x1000_4106_0c01_1441,
        0x9b1e_842f_6e86_2629,
        0xf554_f503_555d_8025,
    ] {
        assert_eq!(rng.next_u64(), want);
    }
}

#[test]
fn xorshift64_step_is_the_same_step_as_the_generator() {
    assert_eq!(xorshift64_step(1), 0x4082_2041);
    assert_eq!(
        xorshift64_step(0),
        0,
        "zero is the fixed point the constructor avoids"
    );
}

#[test]
fn a_zero_seed_is_replaced_by_the_golden_gamma_and_no_other_seed_is() {
    assert_eq!(XorShift64::new(0).state(), 0x9E37_79B9_7F4A_7C15);
    assert_eq!(XorShift64::new(0).state(), GOLDEN_GAMMA);
    for seed in [1, 2, 3, u64::MAX] {
        assert_eq!(XorShift64::new(seed).state(), seed);
    }
}

#[test]
fn a_seed_stream_resumes_from_its_state() {
    let mut a = XorShift64::new(77);
    a.next_u64();
    let mut b = XorShift64::new(a.state());
    assert_eq!(a.next_u64(), b.next_u64());
}

#[test]
fn from_mixed_seeds_the_state_with_splitmix64_of_the_seed() {
    assert_eq!(XorShift64::from_mixed(42).state(), 0xbdd7_3226_2feb_6e95);
    let mut rng = XorShift64::from_mixed(42);
    assert_eq!(rng.next_u64(), 0xfb4d_394f_8ead_bd08);
    assert_eq!(rng.next_u64(), 0x5eca_1bf6_459a_a472);
}

/// `splitmix64` adds the gamma and then applies a finaliser that maps 0 to 0, so the seed
/// `0 - GOLDEN_GAMMA` is the one that mixes to 0, which exercises the zero remap on the mixed state.
#[test]
fn from_mixed_remaps_a_zero_mixed_state() {
    let to_zero = 0u64.wrapping_sub(GOLDEN_GAMMA);
    assert_eq!(splitmix64(to_zero), 0);
    assert_eq!(XorShift64::from_mixed(to_zero).state(), GOLDEN_GAMMA);
}

#[test]
fn xorshift64_top_bits_feed_the_narrow_draws() {
    let mut rng = XorShift64::new(1);
    rng.next_u64();
    let mut f32_rng = rng.clone();
    let mut f64_rng = rng.clone();
    let mut u32_rng = rng.clone();
    // The second output is 0x1000_4106_0c01_1441.
    assert_eq!(u32_rng.next_u32(), 0x1000_4106);
    assert_eq!(f32_rng.next_f32(), (0x0010_0041_u32) as f32 / 16_777_216.0);
    assert_eq!(
        f64_rng.next_f64(),
        0x2_0008_20c1_8022_u64 as f64 / (1u64 << 53) as f64
    );
}

#[test]
fn splitmix64_stream_from_seed_0_matches_the_reference() {
    let mut rng = SplitMix64::new(0);
    for want in [
        0xE220_A839_7B1D_CDAF,
        0x6E78_9E6A_A1B9_65F4,
        0x06C4_5D18_8009_454F,
        0xF88B_B8A8_724C_81EC,
        0x1B39_896A_51A8_749B,
    ] {
        assert_eq!(rng.next_u64(), want);
    }
}

/// The first five outputs Rosetta Code's "Pseudo-random numbers/Splitmix64" task publishes for
/// seed 1234567.
#[test]
fn splitmix64_matches_the_published_outputs_for_seed_1234567() {
    let published: [u64; 5] = [
        6457827717110365317,
        3203168211198807973,
        9817491932198370423,
        4593380528125082431,
        16408922859458223821,
    ];
    let mut rng = SplitMix64::new(1234567);
    let mut state = 1234567u64;
    for want in published {
        assert_eq!(splitmix64(state), want);
        assert_eq!(rng.next_u64(), want);
        state = state.wrapping_add(GOLDEN_GAMMA);
    }
}

#[test]
fn lcg32_from_seed_0_matches_the_recurrence() {
    let mut lcg = Lcg32::new(0);
    for (state, byte) in [
        (1_013_904_223u32, 110u8),
        (1_196_435_762, 80),
        (3_519_870_697, 204),
        (2_868_466_484, 249),
    ] {
        assert_eq!(lcg.next_u8(), byte);
        assert_eq!(lcg.state(), state);
    }
}

#[test]
fn lcg32_fill_bytes_continues_one_stream() {
    let mut buf = [0u8; 4];
    Lcg32::new(0).fill_bytes(&mut buf);
    assert_eq!(buf, [110, 80, 204, 249]);
}

/// From seed 0 the first state is the increment alone, `0 * a + c`; from seed 1 it is `a + c`
/// (6364136223846793005 + 1442695040888963407 = 7806831264735756412 = 0x6c57_6fac_43fd_007c).
#[test]
fn lcg64_first_step_is_the_multiplier_times_the_seed_plus_the_increment() {
    assert_eq!(Lcg64::new(0).next_u64(), 1_442_695_040_888_963_407);
    assert_eq!(Lcg64::new(1).next_u64(), 0x6c57_6fac_43fd_007c);
}

/// Values from running infr's copy of the step (`crates/infr-cpu/src/kernels.rs` `lcg`) as a
/// standalone program, not from rngr.
#[test]
fn lcg64_matches_values_from_the_infr_step() {
    for (seed, want) in [
        (
            0u64,
            [
                0x1405_7b7e_f767_814f,
                0x1a08_ee11_84ba_6d32,
                0x9af6_7822_2e72_8119,
                0x66b6_1ae9_7f20_99b4,
            ],
        ),
        (
            1,
            [
                0x6c57_6fac_43fd_007c,
                0x8268_86b3_864a_1b1b,
                0xa5fa_e199_2097_aa0e,
                0x6203_55cd_1193_57c5,
            ],
        ),
        (
            0x9E37_79B9_7F4A_7C15,
            [
                0x2cea_ee21_bf46_bc00,
                0xaa80_754d_1a1a_8d4f,
                0xb3c4_904a_6d27_8932,
                0xbc69_cf42_7684_6d19,
            ],
        ),
        (
            0xC0FFEE,
            [
                0xf469_0d04_75d1_9025,
                0xd573_5fff_8549_32d0,
                0x5753_9bc9_088a_9fdf,
                0x20d9_5f6a_7de0_3c82,
            ],
        ),
    ] {
        let mut lcg = Lcg64::new(seed);
        for want in want {
            assert_eq!(lcg.next_u64(), want, "seed {seed:#x}");
        }
    }
}

/// `mul_add_exact.rs` seeds with the golden gamma and reads the top half of the state.
#[test]
fn lcg64_next_u32_is_the_top_half_of_the_state() {
    let mut lcg = Lcg64::new(0x9E37_79B9_7F4A_7C15);
    for want in [0x2cea_ee21, 0xaa80_754d, 0xb3c4_904a, 0xbc69_cf42] {
        assert_eq!(lcg.next_u32(), want);
    }
}

/// From seed 1: `1 ^ 1 << 13 = 0x2001`; `>> 17` is 0, so it stays; `0x2001 << 5 = 0x40020`, and
/// `0x2001 ^ 0x40020 = 0x42021`. The second step gives 0x0408_0601.
#[test]
fn xorshift32_from_seed_1_matches_the_13_17_5_definition() {
    let mut rng = XorShift32::new(1);
    for want in [0x0004_2021, 0x0408_0601, 0x9dcc_a8c5, 0x1255_994f] {
        assert_eq!(rng.next_u32(), want);
    }
}

/// Values from running infr's copies (`ops.rs` seeds 0x2545_f491 and 0x9e37_79b9, `math_bench.rs`
/// seeds 0x85eb_ca6b and 0xc2b2_ae35) as a standalone program, not from rngr.
#[test]
fn xorshift32_matches_values_from_the_infr_seeds() {
    for (seed, want) in [
        (
            0x2545_f491u32,
            [0xe124_b63a, 0x8b9a_74ab, 0x64e1_b3ac, 0x0017_4626],
        ),
        (
            0x9e37_79b9,
            [0x510c_4619, 0xe02e_553e, 0x7bb9_8f3a, 0x0183_a8b5],
        ),
        (
            0x85eb_ca6b,
            [0x687c_5338, 0xa17f_6495, 0xf051_ae03, 0x77a4_35ab],
        ),
        (
            0xc2b2_ae35,
            [0x79fc_f46f, 0x095d_9d37, 0xe59f_290a, 0x1773_43f5],
        ),
    ] {
        let mut rng = XorShift32::new(seed);
        for want in want {
            assert_eq!(rng.next_u32(), want, "seed {seed:#x}");
        }
    }
}

/// From infr's `recorder.rs` K-row generator (seed `0x1234_5678`), run as a standalone program.
#[test]
fn xorshift32_matches_values_from_the_recorder_seed() {
    let mut rng = XorShift32::new(0x1234_5678);
    for want in [0x8798_5aa5, 0x155b_24a3, 0x4820_f4c4, 0x81b3_ac98] {
        assert_eq!(rng.next_u32(), want);
    }
}

#[test]
fn a_zero_xorshift32_seed_is_replaced_by_the_32_bit_golden_ratio_and_no_other_seed_is() {
    assert_eq!(XorShift32::new(0).state(), 0x9E37_79B9);
    for seed in [1, 2, 3, u32::MAX] {
        assert_eq!(XorShift32::new(seed).state(), seed);
    }
    assert_eq!(
        XorShift32::new(0).next_u32(),
        XorShift32::new(0x9e37_79b9).next_u32()
    );
    assert_eq!(XorShift32::new(0).next_u32(), 0x510c_4619);
}

#[test]
fn below_matches_values_computed_from_the_multiply_shift() {
    // floor(x * 10 / 2^64) for the four seed-1 outputs, computed in Python.
    let mut rng = XorShift64::new(1);
    let drawn: [u64; 4] = core::array::from_fn(|_| rng.below(10));
    assert_eq!(drawn, [0, 0, 6, 9]);
}

#[test]
fn below_a_power_of_two_is_the_top_bits_of_the_draw() {
    let mut a = XorShift64::new(99);
    let mut b = a.clone();
    for _ in 0..1000 {
        assert_eq!(a.below(1 << 5), b.next_u64() >> 59);
    }
}

#[test]
fn below_one_is_always_zero() {
    let mut rng = XorShift64::new(3);
    assert!((0..100).all(|_| rng.below(1) == 0));
}

#[test]
#[should_panic(expected = "below(0)")]
fn below_zero_panics() {
    XorShift64::new(1).below(0);
}
