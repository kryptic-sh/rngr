# Declined ideas

## `rand_core` traits on the generators

`RngCore` and `SeedableRng` are not implemented: rngr is dependency-free by
design. An optional cargo feature could add them later if a user needs to plug
rngr into the `rand` ecosystem.

## Moving infr's other generators onto rngr

The LCG in infr's `crates/infr-vulkan/tests/dg_eb_sample.rs` and its index hash
mixers stay where they are: they are other generators. That LCG's increment is
1, not `Lcg64`'s.
