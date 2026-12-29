# 1. Every change reaches `main` through its own issue, branch and green pull request

- **Status:** Accepted
- **Date:** 2026-12-29

In the context of a workflow kit, facing agents that rebuild a procedure from memory and
changes that land without a request behind them, we decided for one path per change — a
groomed issue, a dedicated branch for that issue, one-line commits by the human, a pull
request that closes only its own issue, a green pipeline or local merge gate, the
operator's word, kept through a rebase that leaves the pull request's own lines as they
were and waived only on the issue itself, and a squash merge, held by the commit guard and
the ruleset —
and against a required approval, merging on green alone, a standing waiver, a word asked
for again after every rebase and pushes to `main`, to achieve a history in which every
change traces to a request, passed the same checks and was seen by the operator, accepting
an issue, a branch, a pipeline or gate run and the operator's word or waiver for every
change, a typo included.

## Context

- **An agent rebuilds a procedure from memory unless it is sent to the file that holds
  it**, as the ADR 0001 taken over from the base stated (issue 2).
- **GitHub closes an issue on a keyword anywhere in a pull request's body**, whatever the
  sentence means, and its GraphQL API returns an empty list of closing references, with no
  error, to a token without `issues: read` (`pr-closes.yml`).
- **The ruleset `main` is active with no bypass actor**: it requires a pull request with
  no approval and five green checks on an up-to-date branch, and refuses deletion and
  force pushes (read with `gh api` on 2026-12-14).
- **A taking repository may set `main-gate = "local"`**, and its ruleset on `main` then
  requires the status `local / merge-gate` in place of the five checks (ADR 0021, D3).

## Decision

### D1 — Every change starts as a groomed issue

Its body holds the original request verbatim, the scope as investigation found it, and a
*Done when* that can be checked, and a branch is cut once it reads correctly. The request
stays traceable, and an agent starts from what was asked rather than what it remembers.

### D2 — Every issue is worked on a dedicated branch, cut from `origin/main`

The branch is `<type>/<shortname>`, for a Conventional Commits type such as `feat`, `fix`
or `chore`, holds the work of that one issue only, and reaches `main` only through its
pull request (D6). Nothing is pushed to `main`. One branch per issue keeps each change
reviewable, revertable and traceable on its own.

### D3 — A commit is one line, prefixed with its issue and authored by the human

A commit is `<type>(#n): …` in Conventional Commits form, `feat(#n): …` for one, with the
branch's type, no body and no AI author, co-author or session trailer. The history then
reads one line per step, each tied to its issue, under the name of the person accountable
for it.

### D4 — A bug fix starts with a test that fails for the bug's reason

The test is written against the unfixed code, watched failing, and committed with the fix
in one commit. A test that never failed proves nothing about the bug. A pull request that
closes a `bug` issue and changes no test states why in a `No reproduction:` line.

### D5 — A pull request closes only its own issue

Every other issue number in its body is written so GitHub cannot read it as a directive,
and a gate checks the closing references on every edit of the body. GitHub acts on the
keyword, not on what the sentence means.

### D6 — `main` takes a change only as the squash or rebase merge of a green pull request

A ruleset that binds everyone requires `checks / check`, `checks / secrets`,
`closing-references`, `dependencies` and `bug-test` green on an up-to-date branch, or the
status `local / merge-gate` there in a repository on the local merge gate (ADR 0021, D3).
It permits no direct push, force push or deletion, with no bypass for anyone. It requires
no approval: with one maintainer, the pipeline or the gate is the review that can be
required.

### D8 — The operator merges a green pull request, unless they waived the look on its own issue

A session hands a green pull request to the operator and merges it only on their word. A
session merges on green by itself only when the operator's waiver of the look stands in
that pull request's issue, in its *Original request*. The look is a step of the workflow,
not a ruleset approval, and a waiver read anywhere else — an instruction file, another
issue, a session's memory — would let every later change skip it unseen.

### D9 — The operator's word holds through a rebase that leaves the pull request's own lines as they were

A session that has the operator's word to merge a pull request and finds it behind `main`
rebases it onto `origin/main`, waits for the new head to go green and merges it without
asking again, as often as `main` moves. The word holds while the pull request's own
changed lines, compared with `git diff -U0 origin/main...HEAD | git patch-id --stable`
before and after the rebase, stay the same: a clean rebase, or a conflict resolved by
keeping both sides. A different id, or a new commit of the pull request's own, ends the
word, and the session hands the pull request back. The operator looked at those lines; a
rebase that leaves them as they were changes nothing they saw. The word holds only in the
session that heard it, since nothing records it.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A required approval in the ruleset | with one maintainer, a required approval is self-approval | a second person has push access |
| Merge on green by itself, always | a change reaches `main` that the operator never saw | never; the operator waives the look per change |
| A standing waiver, written once in an instruction file | it holds for every later change, ones the operator has not yet imagined included, and a later session cannot tell which changes it was meant for | never |
| A waiver said in the session alone | a later session, or one after `/clear`, cannot see it and either merges unseen or waits for nothing | never; the session writes it into *Original request* first |
| Ask for the word again after every rebase | a pull request behind a busy `main` waits on the operator for a change they already saw | never |
| Keep the word through any rebase that ends green | a conflict resolution rewrites lines the operator saw, and they reach `main` unseen | never |
| Record the word on the pull request, for a later session | a session after `/clear` would merge on a word it never heard, about a head it never watched | the operator wants a merge carried across sessions |
| Direct pushes to `main` for small changes | a small change skips the checks it can still break, and no guard tells small from large | never |
| One branch for several issues | a merge then carries changes that cannot be reviewed, reverted or traced apart | never |
| Merge commits on `main` | a branch's working commits bury the one line per change that the history is read by | a change needs its intermediate commits kept on `main` |

## Consequences

- **Good:** every change on `main` traces to a request and passed the same checks.
- **Good:** the rules that matter hold by a hook or a ruleset whether or not an agent has
  read them.
- **Good:** the operator sees every change before it reaches `main`, unless they waived
  the look on that change's own issue.
- **Bad:** every change, a typo included, costs an issue, a branch and a pipeline or gate
  run.
- **Good:** a pull request the operator said to merge reaches `main` however often `main`
  moves, with no second word.
- **Bad:** a green pull request waits for the operator; a session cannot finish alone.
- **Bad:** a rebase can still change how the pull request's lines behave beside `main`'s
  new ones, and only the pipeline sees that.
- **Bad:** a session after `/clear` asks for the word again.
- **Bad:** a repository with many routine changes needs the waiver said on each issue.
- **Bad:** no second person reads a change; a wrong change the operator misses merges.

## Confirmation

- D1: `grooming-an-issue`, and `feature-lifecycle`, step 1.
- D2: `.claude/hooks/git_commit_guard.py`, which refuses a commit on `main` or on a branch
  without a type prefix; the ruleset, which refuses a push to `main`; and
  `feature-lifecycle`, step 2.
- D3: `.claude/hooks/git_commit_guard.py`.
- D4: `scripts/check_pr_bug_test.py` in `pr-bug-test.yml`, required as `bug-test`; and
  `feature-lifecycle`, step 3.
- D5: `scripts/check_pr_closes.py` in `pr-closes.yml`, required as `closing-references`;
  `scripts/check_instructions.py` asserts the gate's permissions.
- D6: the ruleset `main`, as `AGENTS.md`, *How work happens here*, states it.
- D8: `feature-lifecycle`, steps 6 and 7; `AGENTS.md`, *How work happens here*.
- D9: `feature-lifecycle`, step 7; `AGENTS.md`, *How work happens here*.
