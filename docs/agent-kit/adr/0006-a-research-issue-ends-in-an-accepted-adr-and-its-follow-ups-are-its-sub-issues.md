# 6. A research issue ends in an accepted ADR, and its follow-ups are its sub-issues

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of open questions that agents research and the operator decides, facing
code written before its decision exists and follow-ups that lose the decision they came
from, we decided for an ADR as a research issue's answer, implementation after its
acceptance, each follow-up as a sub-issue of the research issue, and a script that audits
the tree, and against implementation in the ADR's pull request and follow-ups as a
checklist or a label, to achieve a decision that comes before its code and work that
traces back to it, accepting a research issue that stays open until its last child closes.

## Context

- **GitHub gives an issue at most one parent**, with a count of its sub-issues, and
  closes no parent when its last sub-issue closes (`feature-lifecycle`, step 7).
- **A pull request that closes its research issue would close it before any follow-up
  is done**, since GitHub acts on the closing keyword (ADR 0001, *Context*).

## Decision

### D1 — A research issue's answer is an ADR, and its implementation follows acceptance

The `writing-an-adr` skill writes it, and its pull request answers the research issue
without closing it. The operator decides before code exists that argues for one answer.

### D2 — Each change the ADR recommends is a sub-issue of the research issue

The research issue carries ☂️ from its first child, and closes with its last. A sub-issue
names, by its parent, the decision it implements.

### D3 — `scripts/check_issue_umbrellas.py` audits the tree

It reports an orphaned follow-up, a parent closed with children open, a parent owed a
close, and a missing or stray ☂️. GitHub keeps none of these in order on its own.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Implementation in the ADR's pull request | code written before the decision argues for one answer | a research question is small enough that the code is the answer |
| Follow-ups as a checklist in the research issue | a checklist line has no state, branch or claim of its own | GitHub drops sub-issues |
| A label or milestone to group follow-ups | many-to-many, so nothing says which decision an issue implements | a follow-up implements two research issues at once |

## Consequences

- **Good:** a decision comes before its code, and every follow-up traces back to it.
- **Bad:** a research issue stays open until its last follow-up closes.
- **Bad:** the audit needs the network, so it runs only when someone runs it.

## Confirmation

- D1: `writing-an-adr`, `feature-lifecycle`'s `references/research-issue.md`, and
  `scripts/check_pr_closes.py`, which refuses a closing reference to a research issue.
- D2: `grooming-an-issue`, *Parent*, and `close-finished-parent.yml`, which closes a
  parent once its last sub-issue closes.
- D3: `scripts/check_issue_umbrellas.py`.
