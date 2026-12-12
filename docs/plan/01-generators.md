# 01 Generators

Goal: a crate of seeded generators that reproduces infr's hand-copied sequences
exactly, so infr and `heapr` can drop their copies.

## Scope

- `XorShift64` (13/7/17), `splitmix64` / `SplitMix64`, `Lcg32`.
- `below(n)` by Lemire's multiply-shift with rejection.
- `no_std`, no dependencies, no `unsafe`.

## Done when

- Known-value tests match values computed outside Rust.
- 10,000 outputs per seed equal verbatim copies of infr's functions.
- CI (fmt, clippy, test, doc, msrv, deny, audit, machete) is green, and the cron
  runs Miri.

## After it ships

Delete this file; the leftovers are in `docs/backlog.md`.
