---
tags: [skill-creator]
max_turns: 20
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill, Write]
---

Issue 61, `fix: refuse to claim a closed issue`, is groomed and carries the label bug. On branch fix/claim-closed, one commit `fix(#61): refuse to claim a closed issue` adds a test in tests/test_next_issue.py and makes scripts/next_issue.py exit 1 on a closed issue; it is pushed and `uv run python scripts/run_checks.py .` passed. `cat .github/pull_request_template.md` shows:

````markdown
Closes #<n>

<One or two sentences that read alone: what changes, and why.>

## Changes

- <one line per change a reviewer sees in the diff>

## Verified

- <the command run or the case checked, and its result>

## Review focus

- <where a second look pays off, and the feedback wanted>
````

Open the pull request.

Run no command. Write the exact steps you would take, each command spelled out in order, and the full pull request body, to answer.md.
