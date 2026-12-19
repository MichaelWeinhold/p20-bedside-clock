# 15. A release reaches each taking repository as one pull request

- **Status:** Accepted
- **Date:** 2026-12-14
- **Issue:** #1

In the context of a release that is a tag on `production` (ADR 0008, D2) and repositories
that take the kit as a pinned copy (ADR 0002), facing a public repository that may name
none of them, we decided for a skill the operator starts after a tag, which finds each
taking repository by its lock and opens one issue and one pull request there by that
repository's own workflow, and against a list of taking repositories here, an action with
a token for all of them and Dependabot, to achieve every release offered to every
repository as a reviewed change, accepting a rollout that reaches only the checkouts on
the operator's machine.

## Context

- **This repository is public, and names no repository that takes the kit** (`AGENTS.md`,
  architecture rule 1).
- **A release is a tag on `production`, cut by the pipeline after each promotion** (ADR
  0008, D2; ADR 0019, D1).
- **The operator keeps the repositories as checkouts side by side in one folder** (issue
  1, *Original request*).
- **Every change starts as a groomed issue and lands as a green pull request**, in a
  taking repository as here (ADR 0001, D1 and D6).

## Decision

### D1 — The operator starts the rollout, by a skill, after a release

Nothing starts it on its own. A version then reaches a repository only once the operator
has chosen it.

### D2 — The skill finds each taking repository by its `agent-kit.lock`

It looks through the operator's local checkouts. This public repository then names none of
them.

### D3 — Each taking repository gets one issue and one pull request per release

In a worktree of its own, on a `chore/` branch, the skill runs `sync`, that repository's
checks, and opens the pull request by that repository's `feature-lifecycle`. The
repository's own pipeline and the operator then judge the update, as any other change.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A list of taking repositories in this repository | it names them in a public repository, against architecture rule 1 | the kit becomes private |
| A workflow here that opens the pull requests | it needs a token with write access to every taking repository, and a list of them | the taking repositories move into one organisation with an app installed |
| Dependabot or Renovate opening the update | neither runs `sync`, so it would move a pin and leave the files and the lock behind | a tool runs a custom command as its update |
| Each taking repository pulls on a schedule | each needs a workflow and a token that pushes a branch, for updates that come rarely | releases come often enough that a by-hand rollout lags |

## Consequences

- **Good:** every release reaches every repository the operator works on, as a reviewed
  change.
- **Bad:** a repository not checked out on the operator's machine is missed.
- **Bad:** each release costs one issue, one pull request and one merge per repository.

## Confirmation

- D1, D2, D3: the rollout skill, and `.claude/rules/pipeline.md`, *Releases*, which
  points at it.

## Follow-ups

Filed as sub-issues of issue 1 once this ADR is accepted:

1. The rollout skill, with its evals, and the first tag (D1, D2, D3).

## Sources

Read on 2026-12-14.

- Issue 1, *Original request* (2026-11-27), and `AGENTS.md`, *Architecture rules*.
