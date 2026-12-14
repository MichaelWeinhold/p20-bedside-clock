# 5. The local checks and the CI `check` job are one list

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of sessions that push without a person watching the pipeline, facing a CI
that discovers what a session never ran, we decided for one list of checks run locally
and compared for equality with the `check` job, gates on the pull request in workflows of
their own, and network checks run on demand, and against two lists kept by hand and gates
as steps of the `check` job, to achieve a green local run that CI only confirms, accepting
two files edited for every new check.

## Context

- **Editing a pull request's description triggers no push**, so a gate that reads the
  body runs on `edited` as well (`pr-closes.yml`).
- **`checks.yml` also runs on a push to `main`**, where no pull request body exists
  (`main.yml`).

## Decision

### D1 — The `## Tooling` block and the `check` job list the same commands, in order

`scripts/check_instructions.py` compares the two for equality, so a flag is added on both
sides or neither, and `scripts/run_checks.py` runs that block before every `git push`. The
checks a session runs before a push are then the checks the pipeline confirms.

### D2 — A gate that reads the pull request runs in a workflow of its own

`pr-closes.yml`, `pr-dependencies.yml` and `pr-bug-test.yml` run on `edited` too, each in
its own `concurrency` group. Inside `checks.yml`, every edit of a description would re-run
every offline check, and the push to `main` would have no body to read.

### D3 — A check that needs the network or a credential runs on demand

`scripts/check_issue_umbrellas.py` stays out of the `check` job. The job runs offline,
from a locked sync, with no token to spend.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A CI list kept apart from the local one | the two drift, and CI discovers what the session never ran | never |
| A pre-push git hook running the checks | it is installed per clone and skipped by `--no-verify`, so it sits beside the list rather than replacing it | sessions push branches the `check` job turns red |
| The PR gates as steps of `checks.yml` | every description edit re-runs every offline check, and a push to `main` has no body | GitHub lets one step run on `edited` alone |

## Consequences

- **Good:** a green local run is green in CI.
- **Bad:** a new check edits `checks.yml` and `AGENTS.md` in the same commit.
- **Bad:** the umbrella audit runs only when someone runs it.

## Confirmation

- D1: `scripts/check_instructions.py`, and `.claude/hooks/pre_push_checks.py`.
- D2, D3: `.claude/rules/pipeline.md`, *One file, two entry points*.
