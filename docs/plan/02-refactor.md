# 02 — Refactor: names, lints and packaging

## Status

Planned 2026-12-23, asked by the owner. Nothing done. No slice starts until the
owner says so. The rules are in [AGENTS.md](../../AGENTS.md).

No slice may change a generated sequence. None edits a function body, and
`tests/known_values.rs`, `tests/infr_copies.rs` and `tests/uniformity.rs` stay
as they are.

## Survey

Measured at `81ed1d7`, production / test lines. Nothing is past a limit or over
1,000 production lines, so nothing moves.

| File         | Prod / tests | Verdict                                                                                                   |
| ------------ | ------------ | --------------------------------------------------------------------------------------------------------- |
| `src/lib.rs` | 51 / 28      | leave: crate doc, re-exports and the rejection step `below_u64`, as the project section of AGENTS.md says |

The other files in `src/` and `tests/`, and both workflows, were read in full
and have nothing to split. There is no other code.

## Long functions

None to cut.

## Names

| Old   | New        | Kind                             | Users see it |
| ----- | ---------- | -------------------------------- | ------------ |
| `TAG` | `RNGR_TAG` | environment variable in `ci.yml` | no           |

It breaks the rule that every variable the project defines carries its prefix.
No public item, test or file needs a rename. The crate has no config keys, flags
or environment variables.

## Rust idiom

- `Cargo.toml` has no `[lints.clippy]` with the shared lints. From reading the
  code, none of them should fire. Clippy was not run.
- `src/lcg.rs`, `src/splitmix.rs` and `src/xorshift.rs` have no `//!` module doc
  (`grep -L '^//!' src/*.rs`).
- `XorShift64`, `XorShift32`, `SplitMix64`, `Lcg32` and `Lcg64` do not implement
  `Hash`, which the API Guidelines ask for with the other common traits
  (`grep 'derive(' src/*.rs`).

Nothing else found: no fallible functions, `allow`s, `unsafe`, bool pairs or
needless clones, and the one `unwrap` is in a test.

## Slices, in build order

The rename comes before the idiom changes. No slice depends on another.

1. **Keep `AGENTS.md` out of the package.** Add `/AGENTS.md` to `exclude` in
   `Cargo.toml`, widen the comment above it ("CI and plans"), name the file in
   the project section's line about `exclude`, and delete the backlog entry
   "`AGENTS.md` in the published crate". Proof: `cargo package --list` shows the
   file before and not after. Must not break: no code or test reads it.
2. **`TAG` to `RNGR_TAG`** in the two `env:` blocks of `publish-crates` and
   every read of them. Proof: `grep -nw TAG .github/workflows/ci.yml` finds
   nothing. Run the tag check step's script by hand with `RNGR_TAG` set to the
   crate's version (passes) and to another (fails). Run the confirm step's
   script too, with `RNGR_TAG=v0.1.1`: in CI it fails only after an irreversible
   publish. Must not break: the publish.
3. **Shared clippy lints** in `[lints.clippy]`, as AGENTS.md "Rust" lists them.
   Proof: clippy is clean, and a planted `use_self` breach fails it, then is
   removed. Must not break: the `msrv` job.
4. **Module docs**: one short `//!` in each of the three generator modules.
   Proof: only `//!` lines and the blank line after each module doc are added;
   fmt and doc are clean.
5. **Derive `Hash`** on the five generators, with a `CHANGELOG.md` entry under
   `Added`. Proof: a new `tests/traits.rs` that requires `Debug`, `Clone`, `Eq`,
   `Hash`, `Send` and `Sync` of each. It does not compile before the derive.

## What breaks silently here

- The publish job runs only on a `v*` tag, so CI on `main` never exercises
  slice 2. A missed `TAG` read expands to nothing: the version check then fails
  before the publish, but the confirm step would fail after it.
- The code block in `README.md` is not compiled by any test, so a changed name
  there goes unnoticed.
- `tests/infr_copies.rs` defines its own `XorShift64` and `splitmix64`. A
  search-and-replace rename would rewrite the copies, which must stay verbatim.
- `Cargo.toml`'s `exclude`: code and tests must not read an excluded file.

No script here lists tracked files or checks citations, and nothing is
generated.

## Checks

Each slice runs the commands in the project section of
[AGENTS.md](../../AGENTS.md). Only CI proves Windows, macOS, the `msrv` job and
the publish rehearsal (on `main`). Only a release tag proves the publish job.

## Order against other plans and branches

No other plan is open, and no pull request. The one other remote branch,
`office/rngr-0.1.1`, is already in `main`. `infr` requires `0.1.1` and `heapr`
`0.1`; every slice here is compatible with both. `infr`'s `origin/main` already
draws from rngr. What is left there is in the backlog entry "Moving infr onto
rngr" and touches no file of this plan.

## Left alone

- No `Copy`: a silently copied generator repeats its stream. No `Default`: no
  seed is a natural one. No `Ord`: an order on states means nothing.
- No `Iterator`: each draw method already names its width, and
  `core::iter::from_fn` makes an iterator where a caller wants one.
- The published constants stay as literals: they are fixed outside this code.
- The copies in `tests/infr_copies.rs`: the duplication is the check.

## Decisions for the owner

1. **`below(0)` panics.** (a) Keep it, documented under `# Panics`: a zero range
   is a caller's bug, like division by zero. (b) Take `NonZeroU64`: the same
   sequences, but breaking (0.2.0). rngr's `below` tests, doctests and README
   example change, and `below_zero_panics` goes. `heapr`'s tests call `below`
   often (`git grep -E 'rng\.below\(' origin/main`), and `infr`'s
   `crates/infr-vulkan/src/pool/gpu_tests.rs` calls `SplitMix64::below`. A
   caller with a runtime length needs its own check, so the panic mostly moves
   to the callers. Recommended: (a).
2. **`XorShift64` and `XorShift32` casing.** The API Guidelines could be read to
   want `Xorshift64`, as the paper writes "xorshift" as one word. (a) Keep:
   `rand_xorshift` spells its type `XorShiftRng` too. (b) Rename: breaking
   (0.2.0), and every `infr` and `heapr` use follows. A leftover old name is a
   compile error, not a silent one. The best argument for (b): the crate already
   writes `xorshift64_step` as one word beside `XorShift64`. Recommended: (a).
