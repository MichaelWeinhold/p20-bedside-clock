# AGENTS.md

Rules for any coding agent in a repository that takes agent-kit. Every line is an
instruction; the reasoning is in `docs/adr/`. The kit ships this file: what is true of
one repository alone is in its own `CLAUDE.md`, below the imports. → kit ADR 0002, D4.

## Where a new rule goes

Classify it before writing it. Nothing is stated in full in two places; the
second place gets a pointer. How it is worded → `.claude/rules/instruction-files.md`.

| It is… | It goes in |
|---|---|
| an invariant or a command for every repository that takes the kit | this file, changed in the kit |
| an invariant, a command, or anything that constrains a change in this repository alone | `CLAUDE.md`, below its imports |
| rationale, narrative, or anything explaining *why* | `README.md` |
| a decision, what was rejected, and what would reopen it | `docs/adr/`, by `writing-an-adr` |
| a multi-step procedure | `.claude/skills/<name>/SKILL.md` |
| true only inside one directory | `.claude/rules/<name>.md`, with `paths:` |
| something that must hold whatever an agent decides | `.claude/settings.json` or `.claude/hooks/` |

A security invariant stays always-on and **unscoped**, even when a directory would fit —
it must not depend on a glob matching.

`.claude/settings.json` is the **only** settings file. A second one a client
writes for itself is folded in or deleted, never left as a truth nobody sees.
→ `docs/agent-kit/CLAUDE.md`, *What Claude Code loads on its own*.

## Shipped files

**Change a file `agent-kit.lock` lists in the kit, never here**, and take it with the
next sync; `scripts/agent_kit.py check` fails on an edit here. → kit ADR 0002, D3.

**Give a shipped script a fact of this repository in `[tool.agent-kit]`** in
`pyproject.toml`; a key left out takes its default. → kit ADR 0002, D1.

| Key | What it is | Default |
|---|---|---|
| `manifests` | the manifests the dependency gate reads: `pyproject.toml`, `package.json`, `Cargo.toml` | `["pyproject.toml"]` |
| `required-checks` | the checks the branch ruleset requires; each `checks / <job>` is a job in `checks.yml` | the kit's five, below |
| `modules` | the kit's modules `sync` writes besides the core; `check` fails when `agent-kit.lock` holds others | `[]` |
| `main-gate` | what gates a pull request into `main`: `"ci"`, green CI, or `"local"`, a local merge gate; `required-checks` names CI's checks under both → kit ADR 0021, D1 | `"ci"` |

**Switch a module with `scripts/agent_kit.py modules`, `enable <name>` and
`disable <name>`**, each with `--json` for a parseable result; `check` fails on a
`modules` list edited by hand. → kit ADR 0022, D3 and D5.

**Propose a module to the operator when it fits this repository's stack.** **Enable or
disable a module only on the operator's word.** → kit ADR 0022, D4.

## Read before changing anything

**Read `docs/adr/` for any decision you are about to revisit.** It records what
was rejected and the condition that would reopen it. A `kit ADR <n>` is in
`docs/agent-kit/adr/`, or in `docs/adr/` in the kit itself; that folder's `README.md`
lists each with its status. → kit ADR 0014, D1; kit ADR 0003, D7.

**Only an `Accepted` ADR is in force.** Read a `Proposed` one as background, never as a
decision to follow.

**Start a research issue's implementation only after its ADR is accepted.**

## How work happens here

**Read the procedure before doing the thing — never reconstruct it from memory.**

| Procedure | Read it |
|---|---|
| `.claude/skills/feature-lifecycle/SKILL.md` | before starting any feature, fix or chore; before every commit; before reporting anything finished |
| `.claude/skills/picking-the-next-issue/SKILL.md` | when told to pick the next issue, before choosing one |
| `.claude/skills/grooming-an-issue/SKILL.md` | when an issue number or a description is handed over, before a branch is cut |
| `.claude/skills/writing-an-adr/SKILL.md` | before creating or editing any file in `docs/adr/` |

These are mechanisms, and hold whether or not a procedure is read:

- The branch ruleset blocks a merge until every check in `required-checks` is green on
  an up-to-date branch: at least `checks / check`, `checks / secrets`,
  `kit / closing-references`, `kit / dependencies` and `kit / bug-test`. Under
  `main-gate = "local"`, `main`'s ruleset requires the status `local / merge-gate` there
  instead, which `scripts/merge_gate.py` posts, and the release branch's ruleset requires
  `required-checks`. It permits no direct push, force push or deletion on `main`.
  → kit ADR 0021, D3.
- `main` takes **squash or rebase** merges only.
- `.claude/hooks/git_commit_guard.py` refuses a commit on `main`, a branch named none of
  `<type>/` for a Conventional Commits type, or a branch this session did not switch to;
  a message with a body; a malformed prefix; and any AI author, co-author or session
  trailer. → kit ADR 0016, D1.
- `.claude/hooks/edit_guard.py` refuses an edit in a checkout of this repository on a
  branch the commit guard would refuse a commit on. → kit ADR 0016, D3.
- `.claude/hooks/pre_push_checks.py` refuses a `git push` until
  `scripts/run_checks.py` passes, which runs the `## Tooling` block in `CLAUDE.md`.
- `.claude/hooks/format_python.py` runs `ruff format` on a `.py` file after each edit in
  a project with a `pyproject.toml` and a `.venv`. It never blocks, and never runs
  `ruff check --fix`.

**Work every issue in its own `git worktree`**, never in the shared checkout, which stays
on `main`. → kit ADR 0007, D1.

**Write a check of another toolchain as a Tooling line `uv run <binary> …`**, and one
that runs in a subdirectory as `uv --directory <dir> run <binary> …`;
`scripts/run_checks.py` refuses a line that starts anything but `uv`.
→ kit ADR 0026, D1 and D2.

**Run the `## Tooling` block locally before every push**; CI confirms a green result,
never discovers it. **Merge a PR only once its gate is green, and only through the
ruleset**: its pipeline finished green under `main-gate = "ci"`, `scripts/merge_gate.py`
passed on its head under `"local"`. → kit ADR 0001, D6. **Hand a green PR to the
operator and merge it only on their word**, kept through a rebase that leaves its own
lines as they were, or on green by itself when its own issue's *Original request* records
their waiver of the look; a waiver anywhere else holds for nothing. → kit ADR 0001, D8
and D9.
**Merge on green by itself only a PR the operator's account or Dependabot opened from a
branch of the repository**; the operator's account is the one `gh` is signed in as, and
a fork's, another bot's or a collaborator's PR waits for the operator.
→ kit ADR 0023, D4.

**Add a package only when it is worth it.** Its PR answers kit ADR 0009, D1's six
questions in a `## Dependency: <name>` section per package; a version bump needs none.

## Testing

**Keep every test off GitHub.** → `.claude/rules/testing.md`.

## Secrets

**Keep `.env` and every credential file untracked**; `checks / secrets` fails the build
if one is tracked.
