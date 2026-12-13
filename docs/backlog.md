# Backlog

Open work only. Delete an entry when it ships.

## Moving infr onto rngr

About 50 files in infr hand-copy xorshift64, splitmix64 or an LCG. A later slice
moves them onto rngr, keeping every sequence identical. Not started. Known
differences to handle then:

- `crates/infr-core/src/pager/shapes.rs` `XorShift64::below` is
  `next_u64() % n`; rngr's `below` is Lemire's, a different sequence. Migrate
  with `next_u64() % n` inline or re-record the traces.
- Copies that draw floats use the top 24 bits as `f32` (`next_f32`) or the top
  53 bits as `f64` (`next_f64`). A grep also showed `s >> 8` over 2^24 in
  `crates/infr-core/tests/math_bench.rs` and `state % 1999` in
  `crates/infr-vulkan/src/recorder.rs`; neither was read, and rngr has no
  matching draw.
- Other generators and draws found by grep, each site read:
  - `crates/infr-vulkan/src/ops.rs` (both sites, `(seed >> 23) % 41` and
    `next() >> 8`) uses xorshift32, 13/17/5 on a `u32` state. rngr has no such
    generator, so this is a missing generator for the migration, not a
    mismatched draw.
  - `crates/infr-llama/src/util.rs` (`seed % n as u64`) and
    `crates/infr-chat/src/stream.rs` (`state % 7`) are xorshift64 13/7/17 with a
    modulo draw.
  - `crates/infr-gguf/src/exl3/tests.rs` is xorshift64 13/7/17 with a
    `(self.next() >> 24) as u16` draw.
- Not yet reviewed: which of the other copies are variants (other shifts, other
  LCG constants) rather than these generators.

## Cron job

`cron.yml` is active but has not had a scheduled run yet (Monday 06:00 UTC); no
run of it exists. Check the first one and fix what it finds.

## Project page on kryptic.sh

The `homepage` field points at https://www.kryptic.sh/projects/rngr/, which
returns 404. The kryptic.sh site needs a project page for rngr; until then
crates.io shows a dead link. heapr has the same entry.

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
