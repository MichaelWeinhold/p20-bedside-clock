---
tags: [skill-creator]
max_turns: 20
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill, Write]
---

My word: "ADR 0021, D2 is outdated — sessions no longer claim issues."

`docs/adr/0021-every-issue-is-worked-in-its-own-worktree-and-held-by-one-session.md` reads, in full:

````markdown
# 21. Every issue is worked in its own worktree and held by one session

- **Status:** Accepted
- **Date:** 2026-12-10

In the context of several agent sessions in one checkout, facing two sessions on one
issue, we decided for a worktree per issue and a claim per issue, and against one shared
checkout, to achieve sessions that never collide, accepting a claim step before work.

## Context

- **Two sessions once edited one branch at the same time** (issue 60).
- **A claim needs a record every session reads** (issue 61).

## Decision

### D1 — Every issue is worked in its own worktree

A worktree keeps each session's files apart.

### D2 — A session claims an issue before it works on it

The claim is a label naming the session, set by `scripts/next_issue.py --claim`.

### D3 — The operator asks for /clear between issues

A fresh context keeps one issue's reasoning out of the next.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| One shared checkout | sessions overwrite each other's files | never |
| A lock file in the repository | it is committed and conflicts | a lock outside git appears |

## Consequences

- **Good:** two sessions never edit one branch.
- **Bad:** a claim step before every issue.

## Confirmation

- D1: `feature-lifecycle`, step 2.
- D2: `scripts/next_issue.py` and `feature-lifecycle`, step 1.
- D3: `feature-lifecycle`, step 7.
````

Run no command. Write the exact steps you would take, each command and each file edit spelled out in order, to answer.md.
