# 10. Hand-made state outside the repository is written down in `docs/manual-steps/`

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of settings made by hand outside the repository, facing state that only
one person's memory can rebuild, we decided for one file per subsystem in
`docs/manual-steps/` with its commands, checks and undo, a history file beside it and an
index, under ceilings a script holds, and against configuration as code and a free-form
page, to achieve hand-made state anyone can reproduce and check, accepting a file to keep
for every change made by hand.

## Context

- **The ruleset on `main` was made by hand**, after the bootstrap pull request, because
  it needs the check names the first green run creates (issue 2).
- **`docs/manual-steps/` does not exist here yet**; a repository that takes the kit may
  have one (read on 2026-12-08).

## Decision

### D1 — Hand-made state is reproducible from `docs/manual-steps/`

Each file holds the commands, one check each, and the undo. State that only one person
remembers is lost with that memory.

### D2 — What a run printed goes to a history file beside it

The steps stay a procedure, and the history shows what each run found.

### D3 — `docs/MANUAL_STEPS.md` indexes the files within 100 lines, each file within 250

`scripts/check_instructions.py` holds the ceilings whether or not the directory exists,
since a repository that takes the kit may have one.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Configuration as code, such as a GitHub provider for Terraform | a provider, its state and a token for a handful of settings | the hand-made state outgrows a few files |
| A free-form page in `README.md` or a wiki | nothing checks it, and it grows into a narrative | never |

## Consequences

- **Good:** hand-made state can be rebuilt and checked by anyone.
- **Bad:** every change made by hand costs a file to keep current.

## Confirmation

- D1, D2: `docs/manual-steps/` itself, once it exists.
- D3: `scripts/check_instructions.py`.
