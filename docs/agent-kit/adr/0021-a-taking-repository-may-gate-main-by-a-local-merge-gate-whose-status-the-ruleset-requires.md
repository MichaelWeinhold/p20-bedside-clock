# 21. A taking repository may gate `main` by a local merge gate whose status the ruleset requires

- **Status:** Accepted
- **Date:** 2026-12-25
- **Issue:** #139

In the context of private repositories that take the kit and share $18 of compute a
month, facing three kit gates that bill a minute each for ten seconds of work on every
push and every edit of a pull request while CI found nothing a session's local checks had
missed, we decided for a choice per repository between CI and a kit-shipped merge gate
run on a clean checkout of the head commit, which posts a commit status that `main`'s
ruleset requires, with the gate callers then running only into another branch and on
Dependabot's pull requests, and against a merge hook with nothing on GitHub behind it,
hand-edited callers and fewer CI jobs on every pull request, to achieve a `main` that
GitHub still guards at no minutes for a session's pull request, accepting a status any
writer could post by hand and a second case in the kit's rules.

## Context

- **GitHub Pro includes $18 of compute a month, shared by every private repository of
  the account**; a Linux x64 minute costs $0.006, and each job rounds up to a whole
  minute (the base repository's ADR 0044, *Context*, read on 2026-12-24).
- **The allowance ran out on 2026-12-24**: the base repository billed 2,607 minutes in
  December 1–24 for 624 minutes of work, 965 of them for the three kit gates at about 10
  seconds a run; two other taking repositories billed $2.71 of the same allowance
  (issue 139, *Context*).
- **No check job failed on a pull request a session wrote there**, and the four real gate
  failures, all `kit / dependencies`, are found the same by running the gate script by
  hand with the pull request number (issue 139, *Context*).
- **The base repository's ADR 0044 is Proposed and waits on this one**: it gates `main` by
  a hook on `gh pr merge` and keeps CI into its release branch and on Dependabot's pull
  requests, about 400 minutes a month, and lists "nothing on GitHub holds `main` any
  more" among its costs.
- **A ruleset's required check can be a commit status, from any source or from one
  app**: "Required status checks can be checks or statuses" (GitHub, *Available rules
  for rulesets*), and "Checks from earlier commits don't satisfy the requirement"
  (GitHub, *Troubleshooting required status checks*).
- **A workflow skipped by a branch or path filter leaves its required checks "Pending",
  and a job skipped by an `if:` reports "Success"** (GitHub, *Troubleshooting required
  status checks*).
- **`agent_kit.py check` asserts only that a caller exists and calls the kit at the locked
  commit**, and `sync` rewrites the whole caller, so a trigger edited by hand passes the
  check and is lost on the next sync (`scripts/agent_kit.py`, `caller_problems`, `sync`).
- **`kit_settings.py` refuses a `required-checks` that leaves out any of the kit's five**,
  and `docs/manual-steps/ruleset.md` writes that list into `main`'s ruleset.
- **The three gate scripts take a pull request number and need only a signed-in `gh`**,
  and `pre_push_checks.py` runs the `## Tooling` block on the working tree.

## Decision

### D1 — A taking repository chooses CI or the local merge gate for `main` in `[tool.agent-kit]`

`main-gate = "local"` takes the gate below; the default, `"ci"`, keeps every rule as it
stands, and the kit itself stays on CI. A public repository bills nothing for its runs,
while a private one pays a minute for every job of every push.

### D2 — The kit ships the merge gate as `scripts/merge_gate.py`, run on a clean worktree of the head commit

Given a pull request number, it checks the head commit out into a fresh worktree, requires
it to contain `origin/<base>`, and runs there `scripts/run_checks.py`, the secrets check
and the three gate scripts. A repository gates any other check by putting it in its
`## Tooling` block. These are the commands CI runs, and a clean checkout closes the gap
the working tree leaves.

### D3 — The gate posts the status `local / merge-gate` on the head commit, and `main`'s ruleset requires it

The ruleset on `main` then requires that status from any source in place of the five
checks, keeps "up to date before merging", and still refuses a direct push, a force push
and a deletion. GitHub then refuses every merge that skipped the gate, from a session, a
terminal or the web page, and a later push leaves the new head without the status.
`required-checks` keeps naming the checks CI runs, which a release branch's ruleset
requires.

### D4 — On a pull request Dependabot opened, the gate also requires CI green at the head

The gate reads the pull request's checks and fails on any that is not green. No session
wrote that change, and Dependabot's pull requests are where CI caught the base
repository's only real faults.

### D5 — Under the local gate, `sync` writes each pull-request gate caller with an `if:` on its job

The job runs only on a pull request into a branch other than `main`, or one whose author
is `dependabot[bot]`, read from `github.event.pull_request.user.login`. A job skipped by
`if:` bills nothing and reports success, where a branch filter cannot express the author
and leaves a required check pending. `pr.yml` and `main.yml` stay the repository's own
(ADR 0013, D4): it filters `pr.yml` the same way and may drop `main.yml`.

### D6 — A repository on the local gate reaches `main` by the same path, with the gate's status in place of green CI

Its changes still come through a groomed issue, its own branch, a pull request that
closes only its issue, the operator's word and a squash or rebase merge at the gated
commit. Only what turns the pull request green changes, so ADR 0001's other parts hold
as they are.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A hook that runs the gate on `gh pr merge`, with no required status (ADR 0044, D1) | it holds only inside a Claude Code session, and a merge from the web page or a terminal skips it | a ruleset can no longer require a commit status |
| The required status restricted to an app | a status a user's token posts comes from no app, and the restriction needs one that recently submitted a check run | the gate runs as a GitHub App |
| The gate on the working tree, as `pre_push_checks.py` runs | an untracked file or a stale environment passes what the commit fails | never |
| The callers' triggers filtered by `branches:` | it cannot add Dependabot's pull requests, and a filtered workflow leaves a required check pending | GitHub filters a trigger by the pull request's author |
| The repository edits its callers' triggers by hand | `check` passes it, and the next `sync` writes the caller over it | never |
| CI on every pull request, the three gates in one caller and one job | a session's pull request still bills a minute or more on every push and every edit, for checks the gate already runs | a repository on CI runs out of minutes |
| The gate left to each repository to write | each one would write its own gate, and run the three gate scripts and the secrets check in its own way | only one repository ever takes the local gate |
| The gate as an opt-in part, issue 135 | the gate is one script and one key, and inert where `main-gate` is `"ci"` | issue 135 opens parts and the gate grows past one script |
| The kit itself on the local gate | a public repository bills no minutes | the kit becomes private |
| Self-hosted runners, or paying for minutes | the base repository's ADR 0044 rejected both | that ADR's conditions reopen them |

## Consequences

- **Good:** a session's pull request into `main` bills no minutes; the base repository's
  December comes to about 400 instead of 2,607.
- **Good:** GitHub still refuses a merge into `main` that skipped the gate, whoever
  merges.
- **Good:** with "up to date before merging", the gated tree is the tree that lands, so
  two pull requests cannot pass apart and fail together on `main`.
- **Good:** the gate checks the commit, where the pre-push hook checks the working tree.
- **Bad:** the ruleset trusts whoever posts the status; a writer can post it by hand.
- **Bad:** a check that runs only on Linux, or only in CI, reaches `main` unchecked; the
  next pull request into the release branch finds it.
- **Bad:** a pull request's body edited after the gate is not read again, so the gate runs
  last, just before the merge.
- **Bad:** each merge waits a minute or two for the gate, on the operator's machine.
- **Bad:** a repository with no `pyproject.toml` has nowhere to set `main-gate` yet.
- **Bad:** the pipeline rule, `AGENTS.md`, `feature-lifecycle` and ADR 0001, D6 each gain
  a second case.

## Confirmation

- D1: `scripts/kit_settings.py`, which reads `main-gate`; `AGENTS.md`, *Shipped files*.
- D2: `scripts/merge_gate.py`; `feature-lifecycle`, step 6.
- D3: `docs/manual-steps/ruleset.md`; `AGENTS.md`, *How work happens here*.
- D4: `scripts/merge_gate.py`.
- D5: `scripts/agent_kit.py`, whose `sync` writes the `if:` and whose `check` asserts it;
  `.claude/rules/pipeline.md`.
- D6: ADR 0001, D6, changed on the operator's word to name the gate's status.

## Follow-ups

Filed as sub-issues of issue 139.

1. `main-gate` in `[tool.agent-kit]`, read by `kit_settings.py` and listed in
   `AGENTS.md` (D1).
2. `scripts/merge_gate.py`: the clean worktree, the up-to-date head, the checks, the gate
   scripts, Dependabot's CI and the status it posts (D2, D3, D4).
3. `sync` writes and `check` asserts the callers' `if:` under the local gate (D5).
4. `ruleset.md`, `AGENTS.md`, `pipeline.md` and `feature-lifecycle` name the local gate
   as the second case, and ADR 0001, D6 is changed to match (D3, D6).

## Sources

Read on 2026-12-24.

- GitHub, [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets),
  undated.
- GitHub, [Troubleshooting required status checks](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/collaborating-on-repositories-with-code-quality-features/troubleshooting-required-status-checks),
  undated.
- GitHub, [REST API endpoints for commit statuses](https://docs.github.com/en/rest/commits/statuses),
  undated.
- The base repository's ADR 0044, Proposed, on its pull request, read on 2026-12-24.
