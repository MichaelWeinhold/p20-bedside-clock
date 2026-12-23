# A research issue is different

Read when the issue is a research issue, or its ADR's pull request is being opened.

A research issue ends in an **accepted ADR** under `docs/adr/`, written by the
`writing-an-adr` skill, and no implementation starts before that.

## The ADR's pull request

**Let an ADR's pull request leave its research issue open**, which closes when its last
follow-up does. Write `answers issue 77`, never `Closes #77`.

## Follow-ups

**File each change the ADR recommends as its own follow-up issue under the research
issue**, before the ADR's pull request merges:

```bash
gh issue create --parent <the research issue>
```

File a follow-up found later the same way.

## The audit

`close-finished-parent.yml` closes the research issue once its last follow-up closes;
**leave the close to it**, never doing it by hand. **Run the audit once the set is
filed, and again after the last follow-up merges:**

```bash
uv run python scripts/check_issue_umbrellas.py
```

It reports an orphaned follow-up, a parent closed with children open, a parent owed a
close, and a missing or stray ☂️.

| Exit | Meaning |
|---|---|
| `0` | clean |
| `1` | problems on stderr, each naming an issue number |
| `2` | the audit could not run — `gh` failed or its JSON was the wrong shape; fix the tool |

The parentless issues on **stdout** are information and do not fail the run. **Answer a
finding with `gh issue edit`, not a commit.** It needs the network and a token, so it is
not one of the local checks. → kit ADR 0005, D3; `.claude/rules/pipeline.md`, *One file,
its entry points*.

Attaching the first child puts ☂️ on the research issue's title, and it never comes off
— `grooming-an-issue` has the form.
