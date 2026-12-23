# Backlog

Open work only. Delete an entry when it ships.

## `below` docs call a rejection rare for every `n`

The doc of `below_u64` in `src/lib.rs` says "again only on the rare rejection",
and that of `XorShift64::below` says "one draw almost always"
(`SplitMix64::below` points at it). The rejected fraction is
`(2^64 mod n) / 2^64`, which is close to one half for `n` just over `2^63`: at
`n = 2^63 + 1`, `2^64 mod n` is `2^63 - 1`. So rejection is not rare for every
`n`, and the worst case is just over `2^63`. `below_u64`'s doc already states a
right bound (below `n / 2^64`), so there only the word "rare" changes; "almost
always" has the same fault. Found by reading, not measured. Fix the wording
only: the number of draws `below` takes is part of the promised sequence.

## Moving infr onto rngr

The move has landed: infr's `origin/main` draws from rngr (checked at
`f9f6138c`). Left there are two inline xorshift32 loops, in
`crates/infr-core/src/emulate.rs`
(`a_block_sum_takes_the_asked_order_only_where_it_rounds`) and
`crates/infr-cpu/src/emulation/int8_arm_tests.rs` (`telling_activations`). Both
are 13/17/5 with a non-zero seed, so `XorShift32::next_u32` gives the same
sequence.

Declined, as they are other generators: the LCG in
`crates/infr-vulkan/tests/dg_eb_sample.rs` (its increment is 1) and the index
hash mixers.

The search was by known constants and shift patterns, so a copy that uses others
would be missed.

## Project page on kryptic.sh

rngr has no page on kryptic.sh (https://www.kryptic.sh/projects/rngr/ returns
404), so `Cargo.toml` sets no `homepage` and crates.io links the repository
only. Once the kryptic.sh site has a project page for rngr, set `homepage` to
it. heapr has the same entry.

## `AGENTS.md` in the published crate

`exclude` in `Cargo.toml` lists `/.github/` and `/docs/` but not `/AGENTS.md`,
so the repository instructions would ship in the crate. Add `/AGENTS.md` to
`exclude`.

## Release environment

`CARGO_REGISTRY_TOKEN` is an org secret visible to all repos; there is no copy
in this repo. The `release` environment exists, created by the 0.1.0 release run
with no protection rules and no deployment branch policy, so it gates nothing.
Same as gatr's `release` environment. A tag-only deployment policy is a possible
hardening, for the owner to decide.

## Considered and declined

- `rand_core` traits (`RngCore`, `SeedableRng`) on the generators: rngr is
  dependency-free by design. An optional cargo feature could add them later if a
  user needs to plug rngr into the `rand` ecosystem.
