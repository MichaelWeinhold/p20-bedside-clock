# 16. The hooks hold a session to the branch it switched to

- **Status:** Accepted
- **Date:** 2026-12-16

In the context of agent sessions that share a clone and can each move a working tree's
`HEAD`, facing a commit that lands on a branch a peer switched to and an edit made on
`main`, we decided for a commit guard that remembers each session's last branch switch and
refuses a commit anywhere else, and an edit guard that refuses an edit on a branch no
commit may be made on, and against a prose rule alone and a check in CI, to achieve a
wrong-branch change refused before it is made, accepting a record file per session in the
git directory and a stale record a session clears by hand.

## Context

- **A working tree has one `HEAD`**, and every session working in it reads and writes
  through that one (git).
- **A session in the base committed on a branch a peer had switched their shared checkout
  to**, though it had cut its own; the base decided this guard after it, in its ADR 0006,
  D2.
- **A `PreToolUse` hook receives the session's id and `cwd` with each tool call**, and its
  exit `2` refuses the call (Claude Code, hooks reference).
- **`git rev-parse --git-common-dir` names one directory every worktree of a clone
  shares**, outside any work tree, so nothing in it is committed (git).
- **A check in CI runs after the push**, when the commit is already on the wrong branch
  (`.github/workflows/checks.yml`).

## Decision

### D1 — The commit guard records each session's branch switch and refuses a commit on any other branch

When a `Bash` call runs `git checkout` or `git switch` to a branch,
`git_commit_guard.py` records that branch against the session. A `git commit` on another
branch is refused, with both names printed. A session that never switched has no record,
and the guard has no opinion. The check catches a peer that moved the tree, which no rule
the session reads can see.

### D2 — The record is a file in the clone's common git directory, and deleting it is the override

It is `branch-intent/<session>.txt` there, shared by every worktree of the clone, gone
with the clone, and pruned after 14 days. A legitimate override deletes one file, so
nobody edits the hook to get past it.

### D3 — The edit guard refuses an edit on `main` or on a branch not named `<type>/<shortname>`

`edit_guard.py` runs before every `Edit`, `Write` and `NotebookEdit` call on a file in a
checkout of the repository. Refusing a commit cannot move the work already made on the
wrong branch; refusing the edit keeps it from being made.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A prose rule to check the branch before each commit | it is skipped exactly when a session forgets, and it cannot see a peer moving the tree | never |
| A check in CI | it runs after the push, when the commit is already on the wrong branch | never |
| Refusing a commit by a session that never switched | the ordinary session, working on the branch it was handed, would be refused every time | a client tells a hook which branch a session started on |
| The record in the work tree | it can be committed, and each worktree would hold its own | never |

## Consequences

- **Good:** a commit on a branch a peer moved to is refused, with both names printed.
- **Good:** an edit on `main` is refused before it is made.
- **Bad:** a switch the guard does not parse, by a script or an alias, leaves a stale
  record the session deletes by hand.
- **Bad:** only a client that runs these hooks is held; another agent has the rule in
  `AGENTS.md` and nothing more.
- **Bad:** a record of an ended session stays in the git directory for up to 14 days.

## Confirmation

- D1, D2: `.claude/hooks/git_commit_guard.py`, and `tests/test_git_commit_guard.py`.
- D3: `.claude/hooks/edit_guard.py`, and `tests/test_edit_guard.py`.
- D1–D3: `AGENTS.md`, *How work happens here*.
