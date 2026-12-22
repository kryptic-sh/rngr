# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The crate no longer sets `homepage`: it pointed at
  https://www.kryptic.sh/projects/rngr/, which does not exist, so crates.io
  showed a dead link. crates.io now links only the repository.

## [0.1.1] - 2026-12-14

Two more generators with published definitions, `Lcg64` and `XorShift32`; the
generators from 0.1.0 are unchanged.

### Added

- `Lcg64`: the `x * 6364136223846793005 + 1442695040888963407` generator modulo
  `2^64`, with `new` (any seed, zero included), `state`, `next_u64` (steps, then
  returns the new state) and `next_u32` (the top 32 bits of the new state). It
  is for filler data only.
- `XorShift32`: Marsaglia's xorshift32 with the 13/17/5 triple. `new` takes the
  seed as the state, and a zero seed becomes `0x9E37_79B9` (zero is the
  generator's fixed point); `state` returns the state and `next_u32` steps, then
  returns the new state.

## [0.1.0] - 2026-12-13

First release: seeded pseudo-random generators with published definitions, so a
seed gives the same sequence on every platform and release. The crate is
`#![no_std]`, has no dependencies and forbids `unsafe`. None of the generators
is cryptographic.

### Added

- `XorShift64`: Marsaglia's xorshift64 with the 13/7/17 triple. `new` takes the
  seed as the state, and a zero seed becomes `GOLDEN_GAMMA` (zero is the
  generator's fixed point); `from_mixed` runs the seed through `splitmix64`
  first, so small seeds do not open with tiny draws; `state` returns the state,
  which `new` accepts back to resume the stream. Draws are `next_u64`,
  `next_u32` (the top 32 bits), `next_f32` (top 24 bits, in `[0, 1)`),
  `next_f64` (top 53 bits, in `[0, 1)`) and `below`.
- `xorshift64_step`: one xorshift64 step for a state kept in a bare `u64`.
- `splitmix64`, `SplitMix64` and `GOLDEN_GAMMA`: SplitMix64's output function,
  its generator (`new`, `state`, `next_u64`, `below`; any seed is legal, zero
  included) and its state increment.
- `Lcg32`: the `x * 1664525 + 1013904223` generator modulo `2^32`, with `new`,
  `state`, `next_u32`, `next_u8` (bits 16 to 23 of the new state) and
  `fill_bytes`. It is for filler data only.
- `below(n)` on `XorShift64` and `SplitMix64` is exactly uniform (Lemire's
  multiply-shift with rejection), not a modulo, so it gives a different sequence
  from `next_u64() % n`. It panics if `n` is `0`.

[Unreleased]: https://github.com/kryptic-sh/rngr/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/kryptic-sh/rngr/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/kryptic-sh/rngr/releases/tag/v0.1.0
