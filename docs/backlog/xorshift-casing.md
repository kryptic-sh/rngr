# `XorShift` or `Xorshift` casing

2026-12-23

The API Guidelines could be read to want `Xorshift64` and `Xorshift32` in place
of `XorShift64` and `XorShift32`, as the paper writes "xorshift" as one word.

- (a) Keep: `rand_xorshift` spells its type `XorShiftRng` too.
- (b) Rename: breaking (0.2.0), and every `infr` and `heapr` use follows. A
  leftover old name is a compile error, not a silent one. The best argument for
  it: the crate already writes `xorshift64_step` as one word beside
  `XorShift64`.

Recommended: (a).
