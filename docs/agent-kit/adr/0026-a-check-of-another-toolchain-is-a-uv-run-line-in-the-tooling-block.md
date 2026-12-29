# 26. A check of another toolchain is a `uv run` line in the Tooling block

- **Status:** Accepted
- **Date:** 2026-12-27
- **Issue:** #196

In the context of taking repositories whose checks need npm, cargo or another toolchain
besides `uv`'s, facing a runner that refuses a Tooling line not starting with `uv` and two
repositories that already start other binaries through `uv run`, we decided for
`uv run <binary>` as the one form of such a line, `uv --directory <dir> run` for one in a
subdirectory, and the block's review as what decides which binaries it starts, and against
a key naming further binaries, any binary run directly, a runner that refuses binaries
outside `.venv`, a wrapper script per toolchain and a module per toolchain, to achieve
another toolchain's checks in the block and the merge gate with no change for a repository
that runs only `uv`, accepting a first-word check that limits what the runner starts and
not what a line starts.

## Context

- **`scripts/run_checks.py` refuses a Tooling line whose first word is not `uv`**, kit
  ADR 0012, D2, which says the block "cannot start a binary the rule does not name" and
  rejects "any binary the Tooling block names" with `never`.
- **Kit ADR 0021, D2 has a repository gate any other check by putting it in its
  `## Tooling` block**, and `scripts/merge_gate.py` runs the block through
  `run_checks.py`.
- **One copy runs `uv run cargo …` and one smaller repository `uv run npm …` and
  `uv run npx …`**, in their blocks and their `check` jobs, since taking kit v0.2.0 on
  2026-12-14 and 2026-12-16, read from their `CLAUDE.md`, `checks.yml` and `git log -S`.
  Their `check` jobs install Node and Rust in setup steps, which the parity check ignores.
- **The base repository accepted an ADR on 2026-12-27 that moves its UI's `npm ci`,
  `npm run check` and `npm run build` into its block**, from a `frontend/` subdirectory.
- **`uv run <binary>` starts any binary on `PATH`, with the project's `.venv/bin`
  first**, and `uv --directory frontend run …` runs in `frontend/` with the root's
  environment, probed with uv 0.13.10 on 2026-12-27.
- **A binary that is not installed makes `uv` exit 2 with `Failed to spawn`**, which
  `run_checks.py` reports as a failed check, probed the same day.
- **`uv run` adds about 10 ms to a line once the environment is synced**, timed the same
  day.
- **The operator asked that a repository with no UI need no Node** (issue 196).

## Decision

### D1 — A check of another toolchain is a Tooling line `uv run <binary> …`

The runner, the pre-push hook, the merge gate and the parity check accept it unchanged,
and the `check` job installs the toolchain in a setup step before the compared lines. A
repository that writes no such line starts no other binary and needs nothing new.

### D2 — A line that runs in a subdirectory starts `uv --directory <dir> run`

The block and the `check` job both run from the repository root and are compared as
strings, so the directory belongs in the line. `uv`'s own flag works for every toolchain,
where npm's `--prefix` and cargo's `--manifest-path` each work for one.

### D3 — The block's review decides which binaries it starts

The first-word check holds that `run_checks.py` starts `uv` and nothing else, as
architecture rule 3 asks; a line's binary is chosen in the reviewed `CLAUDE.md` like the
code it checks. `uv run` already reaches any binary, so a narrower claim would not hold.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A `[tool.agent-kit]` key naming binaries the runner starts directly | `uv run` still reaches any binary, so the key guards nothing, and two repositories rewrite working lines | the runner can limit what `uv run` starts |
| Any binary the block names, run directly | widens architecture rule 3 for every taking repository, for lines no shorter in effect | the kit drops `uv` as its runner |
| A runner that refuses `uv run` of a binary outside `.venv/bin` | breaks the cargo and npm checks two repositories run today, and pushes them to wrappers | a Tooling line starts a binary no reviewer of the block saw |
| A wrapper script per toolchain, `uv run python scripts/check_<x>.py` | the block stops listing the checks, kit ADR 0005, D1, and it reaches the same binaries | never |
| A module per toolchain that writes its lines and setup | the kit would own each repository's npm or cargo scripts and versions | three taking repositories check one toolchain with the same lines |
| Each toolchain's own directory flag, `--prefix` or `--manifest-path` | one flag per toolchain, and some have none | never |

## Consequences

- **Good:** no taking repository changes; the two that start other binaries already
  follow D1.
- **Good:** the base repository can put its UI's checks in its block on the current tag.
- **Good:** a repository with no such line needs only `uv` and Python, as before.
- **Bad:** the first-word check no longer stands for a limit on what the block runs; the
  block's review carries that.
- **Bad:** a toolchain missing on the machine reads as a failed check, not as could not
  run, and the merge gate on the operator's machine needs every toolchain installed.
- **Bad:** each such line is a few words longer and pays about 10 ms for `uv run`.

## Confirmation

- D1, D2: `AGENTS.md`, and a test in `tests/test_run_checks.py` that the runner accepts
  both forms.
- D3: `AGENTS.md`, *Architecture rules* in `CLAUDE.md`, rule 3, and kit ADR 0012, D2.

## Follow-ups

Filed as sub-issues of issue 196.

1. #199: `AGENTS.md` states D1 and D2, and `tests/test_run_checks.py` holds both forms
   accepted (D1, D2).
2. #200: kit ADR 0012, D2 says what the first-word check holds, once the operator calls
   that part outdated (D3).

## Sources

Read on 2026-12-27.

- Astral, [uv: running commands in projects](https://docs.astral.sh/uv/concepts/projects/run/), 2026-12-27.
- Astral, [uv CLI reference, `uv run` and `--directory`](https://docs.astral.sh/uv/reference/cli/#uv-run), 2026-12-27.
