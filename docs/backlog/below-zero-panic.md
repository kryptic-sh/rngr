# Keep `below(0)` panicking, or take `NonZeroU64`

2026-12-23

`below` on `XorShift64` and `SplitMix64` panics when `n` is `0` (the `assert!`
in `below_u64`, `src/lib.rs`).

- (a) Keep it, documented under `# Panics`: a zero range is a caller's bug, like
  division by zero.
- (b) Take `NonZeroU64`: the same sequences, but breaking (0.2.0). rngr's
  `below` tests, doctests and README example change, and `below_zero_panics`
  goes. `heapr`'s tests call `below` often
  (`git grep -E 'rng\.below\(' origin/main`), and `infr`'s
  `crates/infr-vulkan/src/pool/gpu_tests.rs` calls `SplitMix64::below`. A caller
  with a runtime length needs its own check, so the panic mostly moves to the
  callers.

Recommended: (a).
