# Two inline xorshift32 loops left in infr

2026-12-13

Two inline xorshift32 loops in infr could still draw from rngr:
`crates/infr-core/src/emulate.rs`
(`a_block_sum_takes_the_asked_order_only_where_it_rounds`) and
`crates/infr-cpu/src/emulation/int8_arm_tests.rs` (`telling_activations`). Both
are 13/17/5 with a non-zero seed, so `XorShift32::next_u32` gives the same
sequence. Checked on infr's `origin/main` at `a3921475`.

The search was by known constants and shift patterns, so a copy that uses others
would be missed. The generators left out on purpose are in
[declined ideas](../declined.md).
