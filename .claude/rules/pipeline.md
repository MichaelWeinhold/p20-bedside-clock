---
paths:
  - ".github/workflows/**"
---

# The pipeline

The `check` job in `checks.yml` runs exactly the `## Tooling` block of `CLAUDE.md`, in
that order, after its `uv sync --locked`. `scripts/check_instructions.py` compares the two
lists for **equality**, so add a flag on both sides or neither. → kit ADR 0005, D1.

**Run every check on every pull request, and let each one fail it** — never skipped,
marked `continue-on-error`, or conditional on the changed paths. Under
`main-gate = "local"`, run them only on a pull request into a branch other than `main` or
one Dependabot opened, by an `if:` on the job; `scripts/merge_gate.py` runs them on the
rest. → kit ADR 0021, D2 and D5.

## What the job stands on is pinned

- **`runs-on: ubuntu-24.04`, never a `-latest` label.** Take a new image in a pull
  request.
- **Pin every action to a commit SHA with the version in a trailing comment.**
  Dependabot's `github-actions` ecosystem bumps both.
- **`uv sync --locked`, never a bare `uv sync`**, so a missing relock reddens a pull
  request.

The `secrets` job pipes `git ls-files` through `git check-ignore`. **Let `.gitignore`
alone say what must never be tracked**, never a list of the job's own.

## One file, its entry points

The checks live in **one** `workflow_call` workflow, `checks.yml`, which the entry points
call rather than copy. Every repository has at least these two:

| Workflow | Trigger | What it does |
|---|---|---|
| `pr.yml` | PR into `main` | The checks. This is the green light on a PR under `main-gate = "ci"`. |
| `main.yml` | push to `main` | The checks. **It deploys only what a rule of this repository's own names**, and publishes nothing else. A repository on `"local"` may drop it. |

Under `"local"`, give `pr.yml`'s job the same `if:` as the kit's callers, and trigger it
on the release branch too.

**Adding a check means editing `checks.yml` and the `## Tooling` block in `CLAUDE.md`, in
the same commit.** `checks.yml` and its two entry points stay each repository's own.
→ kit ADR 0013, D4.

## The kit's reusable workflows and their callers

Four workflows are shared: `workflow_call` here, each called by a `kit-<name>.yml` of a
few lines that holds its trigger, `concurrency` and permissions. A taking repository gets
the same callers, pinned to the kit's commit. → kit ADR 0013, D1.

| Reusable | Its caller's trigger | What it does |
|---|---|---|
| `pr-closes.yml` | any PR, including on `edited` | One gate on the PR's closing references. |
| `pr-dependencies.yml` | any PR, including on `edited` | One gate: each package new in a manifest `manifests` in `[tool.agent-kit]` names has its `## Dependency:` section in the PR body. → kit ADR 0009, D1. |
| `pr-bug-test.yml` | any PR, including on `edited` | One gate: a PR closing a `bug` issue changes a test file — one under a `tests/`, `test/` or `__tests__/` directory, or named `test_*.py`, `*_test.*`, `*.test.*` or `*.spec.*` — or its body has a line `No reproduction: <why>`. |
| `close-finished-parent.yml` | an issue closed | Closes its parent, and that parent's, once every sub-issue is closed. |

- **Grant permissions in the caller.** A called workflow can only lower them, so the
  reusable one declares none.
- **Filter no caller by its base branch.** A repository that promotes `main` into a
  branch of its own gates that pull request too, under the same check names. Under
  `main-gate = "local"`, `sync` writes an `if:` on each pull-request caller's job and
  `check` asserts it; edit none by hand. → kit ADR 0021, D5.
- **Name every caller's job `kit`.** Each gate then reports as `kit / <its job>`, the name
  the ruleset requires.
- **Change a shared workflow here only.** A taking repository receives it with the next
  tag and sync.

Two kinds of check stay out of the `check` job:

- **A check that needs the network or a credential.** `scripts/check_issue_umbrellas.py`
  runs on demand. → kit ADR 0005, D3.
- **A gate that reads the pull request itself.** `pr-closes.yml`, `pr-dependencies.yml`
  and `pr-bug-test.yml` keep their own file, and their callers their own trigger and
  `concurrency` group: `checks.yml` also runs where no PR body exists. → kit ADR 0005, D2.

## Releases

A release of the kit is a tag on `production`, which takes `main` by a merge-commit pull
request on the operator's word; the kit's `production.yml` then cuts the tag.
→ kit ADR 0008, D2; kit ADR 0019. A repository that deploys, from `main.yml` or from a
branch of its own, states how in a rule of its own.

In the kit, `pr.yml` also gates a pull request into `production`, and `production.yml`
checks each push to it. **Grant `contents: write` to its `tag` job alone**, which runs
`scripts/tag_release.py` after the checks and then publishes a GitHub Release for the
tag. → kit ADR 0019, D1–D5, D8.

The operator then offers it from the kit by its `rolling-out-a-release` skill. A
repository that takes the kit receives it as one issue and one pull request, judged by its
own pipeline. → kit ADR 0015.

## Adding a check that touches history

**Scope a check that grades commits to the ones in the pull request**, never those
already on `main`.

A check that grades files as they are now is fine **if the change that adds it also
brings those files into shape** — fix first, then check.

## What is deliberately not checked

Adherence: nothing here claims to measure it. A rule that is violated and matters becomes
a hook or a setting, never a better sentence.
