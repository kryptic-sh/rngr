# Backlog

Open work only. Delete an entry when it ships.

## Write a refactor plan: file sizes, seams and names (asked by the owner, 2026-12-23)

`AGENTS.md` now carries the org-wide rules on file size, seams, splitting and
naming. Write the plan that brings this repo in line with them, as
`docs/plan/NN-file-splits.md`, listed in `docs/plan/00-index.md`. No split
starts before the plan is reviewed.

No file is past the limits (1,500 production or 3,000 test lines) at `5d61e9a`.
The largest are `src/xorshift.rs` (213), `src/lcg.rs` (138), `src/splitmix.rs`
(87) production lines.

A read of `src/` and `tests/` found nothing for the plan to change: each source
file has one responsibility, no function needs cutting at its steps, and no
constant, test or module name breaks the naming rules. The crate has no config
keys, environment variables or CLI flags. So the plan may find nothing to do.

## Moving infr onto rngr

About 50 files in infr hand-copy xorshift64, splitmix64 or an LCG. A later slice
moves them onto rngr, keeping every sequence identical. Not started. Known
differences to handle then:

- `crates/infr-core/src/pager/shapes.rs` `XorShift64::below` is
  `next_u64() % n`; rngr's `below` is Lemire's, a different sequence. Migrate
  with `next_u64() % n` inline or re-record the traces.
- Copies that draw floats use the top 24 bits as `f32` (`next_f32`) or the top
  53 bits as `f64` (`next_f64`). Other draws, such as `(state % 1999)` in
  `crates/infr-vulkan/src/recorder.rs`, stay at the call site.
- Other generators and draws found by grep, each site read:
  - `crates/infr-vulkan/src/ops.rs` (both sites, `(seed >> 23) % 41` and
    `next() >> 8`), `crates/infr-core/tests/math_bench.rs` and
    `crates/infr-vulkan/src/recorder.rs` (`state % 1999`) use xorshift32,
    13/17/5 on a `u32` state: `XorShift32::next_u32`. Their draws stay at the
    call site. None of their seeds is `0`.
  - `crates/infr-llama/src/util.rs` (`seed % n as u64`) and
    `crates/infr-chat/src/stream.rs` (`state % 7`) are xorshift64 13/7/17 with a
    modulo draw.
  - `crates/infr-gguf/src/exl3/tests.rs` is xorshift64 13/7/17 with a
    `(self.next() >> 24) as u16` draw.
- Not yet reviewed: which of the other copies are variants (other shifts, other
  LCG constants) rather than these generators.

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
