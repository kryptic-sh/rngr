# rngr

Tiny, dependency-free, seeded pseudo-random generators for tests and sampling.
`#![no_std]`, `#![forbid(unsafe_code)]`, and the same sequence from the same
seed on every platform and release.

Not cryptographic: never use it for keys, tokens or anything an attacker must
not predict.

## What is in it

- `XorShift64`: Marsaglia's xorshift64, 13/7/17 triple. `new(seed)` replaces a
  zero seed with `GOLDEN_GAMMA`; `from_mixed(seed)` runs the seed through
  `splitmix64` first. Draws: `next_u64`, `next_u32`, `next_f32` and `next_f64`
  in `[0, 1)`, and `below(n)`.
- `XorShift32`: Marsaglia's xorshift32, 13/17/5 triple. `new(seed)` replaces a
  zero seed with `0x9E37_79B9`. Draw: `next_u32`.
- `splitmix64(x)` and `SplitMix64`: Steele, Lea and Flood's mixer
  (<https://prng.di.unimi.it/splitmix64.c>), for seeding and as a stream.
- `Lcg32`: the `x * 1664525 + 1013904223` generator, taking bytes from bits 16
  to 23.
- `Lcg64`: the `x * 6364136223846793005 + 1442695040888963407` generator. Draws:
  `next_u64` and `next_u32` (the top 32 bits); callers pick their own bits.

`below(n)` is Lemire's multiply-shift with rejection, so it is exactly uniform.
It is not `next_u64() % n`: code moving from a modulo changes its sequence.

```rust
use rngr::XorShift64;

let mut rng = XorShift64::from_mixed(42);
let roll = rng.below(6) + 1;
assert!((1..=6).contains(&roll));
```

## Minimum Rust version

1.85, the first release with edition 2024. CI builds and tests it.

## License

MIT, see [LICENSE](LICENSE).
