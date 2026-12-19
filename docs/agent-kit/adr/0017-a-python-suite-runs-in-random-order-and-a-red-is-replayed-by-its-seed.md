# 17. A Python suite runs in random order, and a red is replayed by its seed

- **Status:** Accepted
- **Date:** 2026-12-16

In the context of tests that agents add to a repository every week, facing a test that
passes only because another one ran before it and left state behind, we decided for every
`pytest` run in a random order by `pytest-randomly` and a red replayed with the seed it
printed, and against a fixed order and a rerun until green, to achieve an order-dependent
test that fails in the pull request that adds it, accepting a plugin in each Python
repository's dev group and a red that a plain rerun may not reproduce.

## Context

- **`pytest` runs tests in file and definition order by default**, so a test that relies
  on another's leftover state passes until the order changes (pytest).
- **`pytest-randomly` shuffles the order on every run once installed**, prints the seed it
  used, replays it with `--randomly-seed=<n>`, and is turned off by `-p no:randomly`
  (pytest-randomly README).
- **The base has run its suite in random order since its ADR 0025, D2**, which found its
  suite of about 1,500 tests green in three random orders when it switched.
- **A suite that passes in any order can later run on several workers or shards with no
  test changed** (the base's ADR 0025, D2 and D5).
- **The kit's own `pyproject.toml` lists `pytest-randomly`**, and the shipped
  `.claude/rules/testing.md` already tells an agent to replay a red by its seed.

## Decision

### D1 — Every `pytest` run is in random order, with `pytest-randomly` on by default

It is a dev dependency, active without a flag, so a local run and the CI run both shuffle.
A test that shares state then fails in the pull request that adds it, not months later.

### D2 — A red is replayed with the seed it printed, and the test is fixed to pass in any order

`--randomly-seed=<n>` reproduces the failing order, and `-p no:randomly` serves only to
debug one test. A test pinned to an order or a run retried until green hides the bug D1
exists to show.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A fixed order | a test that depends on another's state passes until someone reorders or splits a file | never |
| Rerunning a red until green (`pytest-rerunfailures`) | it turns an order bug into a flake nobody fixes | a test must depend on something outside the repository, which `testing.md` forbids |
| Parallel workers (`pytest-xdist`) as a kit decision | it pays only for a suite whose serial run is long, and a repository adds it for itself | a suite in the kit or a taking repository passes a minute serially |
| A per-test timeout (`pytest-timeout`) as a kit decision | the same: a repository adds it for its own hanging tests | a hang runs out a CI job in a taking repository |

## Consequences

- **Good:** an order-dependent test fails at once, in the change that wrote it.
- **Good:** any suite that follows this can be split across workers later with no test
  changed.
- **Bad:** a red may need its seed to reproduce, so a plain rerun can come back green.
- **Bad:** each Python repository carries one more dev dependency, admitted by kit ADR
  0009 where it is added.
- **Bad:** it holds for `pytest` alone; a repository testing in another language keeps
  that runner's order.

## Confirmation

- D1: the dev group in `pyproject.toml`.
- D1, D2: `.claude/rules/testing.md`, *Running the suite*.
