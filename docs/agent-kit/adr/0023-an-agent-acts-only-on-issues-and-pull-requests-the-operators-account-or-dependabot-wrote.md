# 23. An agent acts only on issues and pull requests the operator's account or Dependabot wrote

- **Status:** Accepted
- **Date:** 2026-12-27
- **Issue:** #154

In the context of agents with push rights that take their next task from open issues and
merge their own pull requests on green, facing public repositories where any account can
open an issue or a pull request from a fork, we decided for `next_issue.py` offering and
counting only what the account `gh` is signed in as or Dependabot wrote, an agent merging
by itself only those two authors' pull requests from a branch of the repository, and the
operator restating an outside issue in one of their own, and against a per-repository
operator key, the repository owner, a collaborator allowlist, every bot, GitHub's
interaction limits and a prose rule alone, to achieve that no outside account can hand an
agent a task, block one, or have its code merged unseen, accepting that every other
issue and pull request waits for the operator and that a Dependabot bump merges on the
checks alone.

## Context

- **`scripts/next_issue.py` reads no author.** It lists open issues and pull requests with
  `gh` and judges labels, blockers, sub-issues, open pull requests and claims
  (`ISSUE_FIELDS`, `PULL_FIELDS`, `reasons`).
- **Any open pull request whose title carries `(#n)` marks issue n not free**
  (`pulls_from`), whoever opened it.
- **`AGENTS.md` lets an agent merge on green by itself** when the operator waived the
  look, and does not say whose pull request; kit ADR 0001, D8.
- **This repository is public, and so is at least one repository that takes the kit**
  (`gh repo list`, 2026-12-27).
- **An agent signs in to `gh` as the operator**: every issue and pull request it opens
  carries the operator's login (`gh pr list --json author`, 2026-12-27).
- **`gh` gives each issue and pull request an `author.login`, and each pull request an
  `isCrossRepository`** (`gh issue list --help`, `gh pr list --json`, 2026-12-27).
- **Dependabot opens pull requests from a branch of the repository as `app/dependabot`**,
  with `is_bot` true and `isCrossRepository` false
  (`gh pr view --json author,isCrossRepository`, 2026-12-27).
- **Every repository that takes the kit enables Dependabot** in `.github/dependabot.yml`
  (2026-12-27).
- **GitHub's interaction limits last at most 6 months, then lapse**, and bind only public
  repositories (Sources).

## Decision

### D1 — The trusted authors are the account `gh` is signed in as and Dependabot

`next_issue.py` reads the operator's login once per run with `gh api user`, and knows
Dependabot by the login `app/dependabot` with `is_bot` true. Agents act through the
operator's token, so their own issues and pull requests carry that login, and no
repository has to state it.

### D2 — `next_issue.py` offers only an issue a trusted author opened

An issue by another account is listed as not free, with its author and the reason
`opened by <login>: the operator's to take`, and `--claim <n>` refuses it. An issue is
the one input that tells an agent with push rights what to do; the rule that issue text
is data does not stop an agent from choosing a stranger's issue as its task.

### D3 — `next_issue.py` counts only a trusted author's pull requests from this repository as open work

A pull request by another account, or from a fork, never marks an issue not free. Without
this, any account could hold an issue away from every agent by opening a pull request
whose title names it.

### D4 — An agent merges on green by itself only a pull request a trusted author opened from a branch of the repository

Any other pull request — a fork's, another bot's, a collaborator's — goes to the
operator, who merges it or not. A waived look is the operator trusting their own agents'
work and the version bumps they enabled, not anyone's.

### D5 — The operator takes on an outside issue by opening one of their own that cites it

An agent handed an issue by another account says its author and title and stops. The
operator, having read it, opens an issue in their own words that links it, and the agent
works that one. The author check then stays a fact a script reads, never a judgement an
agent makes.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| An `operator` key in `[tool.agent-kit]` | a second statement of what `gh` already knows, which drifts when the account changes | an agent signs in as an account that is not the operator's, a bot or an App |
| The repository owner as the operator | an organisation owns some repositories and opens no issues | never |
| Every account with write access | a collaborator is a person the operator has not vouched for task by task | the operator wants agents to take a named collaborator's issues |
| Dependabot as any other bot | every repository that takes the kit enables it, so each version bump would wait for a merge by hand | a Dependabot bump that passed the checks is found to have broken a repository |
| Every bot and GitHub App | an App installed on the repository is not one the operator vouched for | the operator names another bot to trust |
| GitHub's interaction limits, or issues turned off | the limits lapse after 6 months and bind only public repositories; no issues loses the record | GitHub offers a limit that does not lapse |
| A rule in the skills alone | an agent picks what the script offers, so the script is where the rule holds | never |
| The same filter on comments | comments are already data, and grooming takes instructions only from the operator | an agent is found acting on an outside comment |

## Consequences

- **Good:** no outside account can set an agent's next task, hold an issue away from the
  agents, or have a pull request merged without the operator's look.
- **Good:** Dependabot's version bumps keep merging on green with no hand work.
- **Good:** the rule holds in a private repository too, against a collaborator's issue.
- **Bad:** each outside issue costs the operator an issue of their own, and each outside
  pull request a merge by hand.
- **Bad:** a Dependabot bump merges unseen once green, so a harmful release the checks
  miss reaches `main`.
- **Bad:** `next_issue.py` makes one more `gh` call per run, and offers nothing when `gh`
  is signed in as anyone else.

## Confirmation

- D1–D3: tests of `next_issue.py` with another author's issue and pull request, a
  Dependabot pull request, and a fork's pull request.
- D2, D5: `.claude/skills/picking-the-next-issue/SKILL.md` and
  `.claude/skills/grooming-an-issue/SKILL.md`.
- D4: `AGENTS.md`, *How work happens here*.

## Follow-ups

1. `next_issue.py` offers and counts only the trusted authors' issues and pull requests
   (D1–D3).
2. `AGENTS.md` narrows the merge on green by itself, and the two skills send an outside
   issue to the operator (D4, D5).

## Sources

Read on 2026-12-27.

- GitHub Docs, [Limiting interactions in your
  repository](https://docs.github.com/en/communities/moderating-comments-and-conversations/limiting-interactions-in-your-repository),
  2026-12-27.
