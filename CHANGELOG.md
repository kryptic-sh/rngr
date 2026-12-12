# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `XorShift64`: xorshift64 with Marsaglia's 13/7/17 triple, with `new` (a zero
  seed becomes `GOLDEN_GAMMA`), `from_mixed` (the seed goes through `splitmix64`
  first), `state`, `next_u64`, `next_u32` (the top 32 bits), `next_f32` (top 24
  bits, in `[0, 1)`), `next_f64` (top 53 bits, in `[0, 1)`) and `below`; and
  `xorshift64_step` for a state kept in a bare `u64`.
- `splitmix64`, `SplitMix64` and `GOLDEN_GAMMA`: SplitMix64's output function
  and stream.
- `Lcg32`: the `x * 1664525 + 1013904223` generator, with `next_u32`, `next_u8`
  (bits 16 to 23) and `fill_bytes`.
- `below(n)` on `XorShift64` and `SplitMix64` is exactly uniform (Lemire's
  multiply-shift with rejection), not a modulo, so it gives a different sequence
  from `next_u64() % n`.

[Unreleased]: https://github.com/kryptic-sh/rngr/commits/main
