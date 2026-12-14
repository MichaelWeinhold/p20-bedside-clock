# 13. The shared workflows are reusable, and called at the pinned commit

- **Status:** Accepted
- **Date:** 2026-12-14
- **Issue:** #1

In the context of repositories that take the kit as a pinned copy (ADR 0002), facing
action pins inside copied workflows that each repository's Dependabot moves on its own, we
decided for the shared workflows as reusable workflows here, called at the commit the lock
names, with the call's pin moved by `sync` alone, and against them as copied shared files
and as composite actions, to achieve workflows whose action pins are bumped once for every
repository, accepting a CI that depends on this public repository, required check names
that change once, and a workflow fix that waits for a tag.

## Context

- **One copy pinned `setup-uv` v10.4.0 in `pr-closes.yml`, the base v10.3.3** (issue 1,
  *Scope*).
- **A workflow can call a reusable workflow in a public repository at a commit SHA**, and
  the called workflow can only lower the caller's token permissions (GitHub, *Reuse
  workflows*; *Reusing workflow configurations*).
- **Dependabot's `github-actions` ecosystem updates references to reusable workflows**,
  as well as actions (GitHub, *Keeping your actions up to date with Dependabot*).
- **A called job reports as `<caller job> / <called job>`**: the ruleset here requires
  `checks / check`, which `pr.yml` calls from `checks.yml` (ADR 0001, D6).

## Decision

### D1 — A shared workflow is reusable here, and a taking repository calls it

The three pull-request gates, `pr-closes.yml`, `pr-dependencies.yml` and
`pr-bug-test.yml`, and `close-finished-parent.yml` become `workflow_call` workflows. A
taking repository keeps a caller of a few lines with its triggers, `concurrency` and
permissions. The action pins inside a shared workflow then live in one place.

### D2 — `sync` writes each caller with the locked commit, and `check` asserts it

A caller holds the commit, so it is generated rather than hashed as a shared file. The
workflow a repository runs is then the one its lock names.

### D3 — A taking repository's Dependabot ignores the kit

`sync` moves the callers' pin together with the lock. Two movers of one pin would
disagree, and only `sync` also moves the files the workflows run.

### D4 — `checks.yml` and the workflows that call it stay each repository's own

Its steps are that repository's `## Tooling` block (ADR 0005, D1), which differs per
repository.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| The workflows as copied shared files | each repository holds its own action pins, and its Dependabot bumps them apart, as issue 1 found | a taking repository cannot call a workflow of this repository |
| The workflows as composite actions | the caller still holds the job, its permissions and its concurrency, which is the part that drifted | a composite action can set its own permissions and concurrency |
| `checks.yml` as a reusable workflow too | its steps are each repository's own check list | every taking repository runs the same `## Tooling` block |
| Dependabot moves the callers' pin | it would move the pin and leave the shared files and the lock behind | Dependabot can run `sync` as its update |

## Consequences

- **Good:** an action pin bumped once here reaches every repository with the next sync.
- **Bad:** a taking repository's pipeline depends on this public repository being
  reachable.
- **Bad:** each gate's required check name becomes `<caller job> / <called job>`, so every
  ruleset is changed by hand once (ADR 0010).
- **Bad:** a fix to a shared workflow reaches a repository only after a tag and a sync.

## Confirmation

- D1: `.claude/rules/pipeline.md`, which lists the reusable workflows and their callers.
- D2: `scripts/agent_kit.py check`, which asserts each caller's pin equals the lock.
- D3: `scripts/agent_kit.py check`, which asserts the ignore in `.github/dependabot.yml`.
- D4: `scripts/check_instructions.py`'s parity check, as ADR 0005 has it.

## Follow-ups

Filed as sub-issues of issue 1 once this ADR is accepted:

1. The four shared workflows as reusable workflows, called from this repository by the
   same callers a taking repository gets (D1, D4).
2. `sync` writes the callers and the Dependabot ignore, and `check` asserts both (D2, D3).
3. The manual step that renames the required checks in a taking repository's ruleset
   (D1).

## Sources

Read on 2026-12-14.

- GitHub, [Reuse workflows](https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows),
  undated.
- GitHub, [Reusing workflow configurations](https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations),
  undated.
- GitHub, [Keeping your actions up to date with Dependabot](https://docs.github.com/en/code-security/dependabot/working-with-dependabot/keeping-your-actions-up-to-date-with-dependabot),
  undated.
