# Move `CARGO_REGISTRY_TOKEN` into the `release` environment

2026-12-13

`publish-crates` in `ci.yml` reads `CARGO_REGISTRY_TOKEN` from the organisation
secret, which every job can see: the `release` environment has a `v*` tag policy
but holds no secrets, and only an environment secret is limited to the jobs that
name it.

The owner has decided to move publish secrets into each repository's `release`
environment (the actions repository's backlog, "Publish secrets move into each
repo's `release` environment"). Here that is one step, by the owner, who holds
the value:
`gh secret set CARGO_REGISTRY_TOKEN --env release -R kryptic-sh/rngr`.
