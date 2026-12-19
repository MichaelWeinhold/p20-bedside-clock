# 10. Hand-made state outside the repository is written down in `docs/manual-steps/`

- **Status:** Accepted
- **Date:** 2026-12-16

In the context of settings made by hand outside the repository, facing state that only
one person's memory can rebuild, we decided for one file per subsystem in
`docs/manual-steps/` with its commands, checks and undo, and an index, under ceilings a
script holds, with what a run printed written down only where it changes the work, and
against configuration as code, a free-form page and a history file beside each file, to
achieve hand-made state anyone can reproduce and check, accepting a file to keep for every
change made by hand.

## Context

- **The ruleset on `main` was made by hand**, after the bootstrap pull request, because
  it needs the check names the first green run creates (issue 2).
- **`docs/manual-steps/` does not exist here yet**; a repository that takes the kit may
  have one (read on 2026-12-08).
- **A history file beside a manual-steps file grew to about 2,900 lines** in one
  repository that takes the kit, and became where a device's facts live (read on
  2026-12-15, issue 77).

## Decision

### D1 — Hand-made state is reproducible from `docs/manual-steps/`

Each file holds the commands, one check each, and the undo. State that only one person
remembers is lost with that memory.

### D3 — `docs/MANUAL_STEPS.md` indexes the files within 100 lines, each file within 250

`scripts/check_instructions.py` holds the ceilings whether or not the directory exists,
since a repository that takes the kit may have one.

### D4 — What a run printed is written down only where it changes the work

Output that changes how the issue is handled goes in the issue, and output that changes
what the pull request delivers goes in its body, by its template. The rest is dropped.

A manual-steps file holds how its steps are done now, and git holds how they got there.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Configuration as code, such as a GitHub provider for Terraform | a provider, its state and a token for a handful of settings | the hand-made state outgrows a few files |
| A free-form page in `README.md` or a wiki | nothing checks it, and it grows into a narrative | never |
| A history file beside each manual-steps file | it grows without bound, turns into where the facts live, and repeats what git already holds | a run's output is needed where no issue or pull request exists |

## Consequences

- **Good:** hand-made state can be rebuilt and checked by anyone.
- **Bad:** every change made by hand costs a file to keep current.
- **Bad:** a past run's output is found through its issue, its pull request or git, not
  beside the steps.

## Confirmation

- D1: `docs/manual-steps/` itself, once it exists.
- D3: `scripts/check_instructions.py`.
- D4: `docs/MANUAL_STEPS.md`.
