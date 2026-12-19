# 8. `main` takes every change, and a release is a tag on `production`

- **Status:** Accepted
- **Date:** 2026-12-19

In the context of a kit that nothing deploys and other repositories pin, facing a release
the operator should choose while its tag is cut for them, we decided for `main` taking
every change and a `production` branch that takes `main` by a merge-commit pull request
on the operator's word, a release being a tag on `production`, and against `main` as the
one branch, tagged by hand or on every push, to achieve a release the operator chooses in
one merge, accepting a second branch with a ruleset of its own.

## Context

- **The base repository keeps a `production` branch** because it runs on a host, and
  promotes `main` into it by a merge-commit pull request; the kit was bootstrapped
  without one (issue 2, *Scope*).
- **How other repositories take and pin the kit** is issue 1's question, open on PR 4.
- **The hand cut was skipped**: 19 commits reached `main` untagged after `v0.2.0`
  (issue 66, *Context*).
- **The operator asked for a `production` branch on 2026-12-19**, the branch where every
  merge gets the tag (issue 66, *Original request*).

## Decision

### D2 — `main` takes every change, and `production` takes `main` on the operator's word

A pull request from `main` into `production`, merged with a merge commit, is the one way
`production` moves, and a release is a tag on `production`. A merge commit leaves
`main`'s commits as they are, so each promotion starts where the last one ended. How the
tag is cut is ADR 0019.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| `main` as the one branch, tagged by hand | the hand cut was skipped for 19 commits | never |
| `main` as the one branch, each green push tagged | about five tags a day, and releases the operator never chose | promotions are skipped the way hand cuts were |
| A promotion by squash or rebase merge | it rewrites `main`'s commits on `production`, so the branches drift apart and the next promotion conflicts | never |
| `production` moved by a fast-forward push | it passes by the pull request and its checks, and needs a bypass in the ruleset | GitHub merges a pull request by fast-forward |

## Consequences

- **Good:** a release is one merge, chosen by the operator.
- **Good:** `main` keeps its squash and rebase merges and its linear history.
- **Bad:** a second branch, whose ruleset is set up by hand in this repository.
- **Bad:** a promotion's pull request repeats the `## Dependency:` section of every
  package added since the last one, since the gate compares `production` with `main`.

## Confirmation

- D2: the rulesets on `main` and `production`, written down in `docs/manual-steps/`; and
  `.claude/rules/pipeline.md`, *Releases*.
