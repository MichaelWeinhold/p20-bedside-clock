# 7. Every issue is worked in its own worktree and held by one session

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of several agent sessions running against one clone at once, facing a
session that switches the branch under another and two sessions that take the same issue,
we decided for a worktree and a branch of its own for every issue, whoever else is there,
an issue claimed as a ref only one session can create, and a session cleared by the
operator after each merge, and against looking for another session first, sessions taking
turns in one checkout and a claim by label or assignee, to achieve sessions that never
overwrite each other, accepting a worktree to set up per issue, claims of absent sessions
to release by hand, and a `/clear` to type after each merge.

## Context

- **The operator runs several sessions at once**: `ListAgents` listed a peer session on
  2026-12-08.
- **A checkout has one `HEAD`**, so a `git checkout` in it moves the working tree of every
  session there (git).
- **Git refuses to check out a branch that another worktree holds** (git).
- **`git update-ref <ref> <new> ""` creates the ref only if it does not exist**, in the
  clone's common git directory that every worktree of it shares (`scripts/next_issue.py`).
- **Only the operator can run `/clear`**: it is a command typed into the client, and an
  agent has no tool that runs it (Claude Code).

## Decision

### D1 — Every issue is worked in a worktree and a branch of its own, cut from `origin/main`

The shared checkout stays on `main`, and no session works in it. No session can then
switch the branch under another or commit to it.

### D2 — A session claims its issue with `scripts/next_issue.py` before grooming it

The claim is a ref under `refs/claims/`, which only one session can create, so an issue
has one holder. A claim is released on stopping without a merge.

### D3 — The agent asks the operator for `/clear` once a merge is reported

The next issue then starts with an empty context, inside the compaction window.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Look for another session, and share the checkout while none is there | the look is a moment: a session arriving after it switches the branch under the first, and a commit lands on the wrong branch | the client isolates each session's working tree by itself |
| One checkout, sessions taking turns | a session cannot see whether another is mid-edit | never |
| A claim by label or assignee on the issue | two sessions can set it in the same moment and both see success | GitHub offers a conditional issue update |

## Consequences

- **Good:** parallel sessions never overwrite each other's work or take the same issue.
- **Bad:** every issue pays for a worktree: its own `uv sync`, and a directory under
  `.claude/worktrees/` until the merge removes it.
- **Bad:** a session on another machine or in the cloud sees no claim; D2 holds for
  sessions on one machine.
- **Bad:** a session that ends without releasing leaves a claim that the next one releases
  by hand.
- **Bad:** the operator types `/clear` after every merge before the next issue starts.

## Confirmation

- D1: `feature-lifecycle`, step 2; `AGENTS.md`, *How work happens here*.
- D2: `scripts/next_issue.py`, and `picking-the-next-issue`.
- D3: `feature-lifecycle`, step 7.
