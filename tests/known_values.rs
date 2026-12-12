//! Each generator against values computed from its definition outside Rust (Python, from the
//! published algorithms), plus the published SplitMix64 outputs.

use rngr::{GOLDEN_GAMMA, Lcg32, SplitMix64, XorShift64, splitmix64, xorshift64_step};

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
