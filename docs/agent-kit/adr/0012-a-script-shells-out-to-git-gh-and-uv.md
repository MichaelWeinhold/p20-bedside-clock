# 12. A script shells out to git, gh and uv

- **Status:** Accepted
- **Date:** 2026-12-28

In the context of scripts and hooks every repository that takes the kit runs, facing a
pre-push hook that has to run the local checks, which are `uv` commands, we decided for
`git`, `gh` and `uv` as the only binaries a script starts, and against keeping `git` and
`gh` alone or allowing any binary, to achieve one checked command before every push with
no new requirement on a taking repository, accepting a third binary in the rule.

## Context

- **Architecture rule 3 came in with the bootstrap**, `3861baa`, with no ADR behind it
  (read by `git log -S` on `AGENTS.md` and `git grep` over `docs/`).
- **Rule 2 already requires `uv`** in every repository that takes the kit, `AGENTS.md`.
- **Every line of the `## Tooling` block starts with `uv`**, and the CI `check` job runs
  the same list, `scripts/check_instructions.py`'s parity check.
- **The operator asked for the local checks as code** before every push, issue 25.

## Decision

### D1 — A script or hook starts `git`, `gh` and `uv`, each named once in a constant

`scripts/run_checks.py` runs the `## Tooling` block with `uv`, and
`.claude/hooks/pre_push_checks.py` starts it with `uv run`. `uv` is already a requirement
of every taking repository, so the rule widens what may run without widening what must be
installed.

### D2 — The runner refuses a Tooling line whose binary is not `uv`

A line naming any other binary exits `2` before anything runs, so the runner starts `uv`
and nothing else. Which binary a line starts through `uv run` is the block's review's to
decide, by ADR 0026, D3.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Keep `git` and `gh` only, running the checks through `sys.executable -m` | the hook runs outside the project's environment, so ruff, mypy and pytest are not importable there | a client runs hooks inside the project's environment |
| Any binary the Tooling block names | the block becomes a way to start anything on every push | never |
| A git `pre-push` hook instead of a client hook | it lives in `.git/hooks/`, outside version control, and needs installing per clone | the kit installs git hooks for a taking repository |

## Consequences

- **Good:** a push with a failing check is refused before it reaches CI.
- **Good:** the list of checks stays in the `## Tooling` block alone.
- **Bad:** every push waits for the whole block, about 15 s here.
- **Bad:** a script may now start `uv`, so a slow or broken `uv` blocks a push.

## Confirmation

- D1: `AGENTS.md`, *Architecture rules*, rule 3.
- D2: `tests/test_run_checks.py`.
