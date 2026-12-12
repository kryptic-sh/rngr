# Backlog

Open work only. Delete an entry when it ships.

## Release and publish jobs (waiting on kryptic-sh/actions)

`.github/workflows/ci.yml` has the checks only. The tag-triggered release and
`publish-crates` jobs are left out on purpose: they come in a follow-up slice
using the shared `kryptic-sh/actions` repo, which is being built. Until then
there is no release path, so no `v*` tag is cut. When they land, the `ci-result`
job needs the same release-tag gate gatr's `ci.yml` has, and `ci.yml` needs the
`tags: ['v*']` push trigger back.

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

## Not verified

- The `cron.yml` and `ci.yml` workflows have not run on GitHub; only
  `cargo miri test --lib` and `--doc`, `cargo deny`, `cargo machete` and the
  MSRV build were run locally. `cargo audit` needs the network and was not run.

## Considered and declined

- `rand_core` traits (`RngCore`, `SeedableRng`) on the generators: rngr is
  dependency-free by design. An optional cargo feature could add them later if a
  user needs to plug rngr into the `rand` ecosystem.
