---
tags: [skill-creator]
max_turns: 20
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill, Write]
---

Groom issue 61. `gh issue view 61` shows:

title: next_issue.py claim thing
labels: none
opened: 2026-12-01, by the operator
body:
> next_issue.py --claim should refuse when the issue is closed alredy, right now it just claims it. also maybe print who closed it

`cat .github/ISSUE_TEMPLATE/task.md` shows:

````markdown
---
name: Task
about: One unit of work, in the shape the grooming-an-issue skill gives it
title: "<type>: <outcome>"
---

<One sentence: what is true once this is done.>

Implements ADR <NNNN>, D<n>.

## Done when

- [ ] <one thing that can be checked>

## Scope

- **In:** <what changes>
- **Out:** <what does not>
- **Assumption:** <anything inferred rather than stated>

## Context

- <a fact the investigation found, with its link>

## Original request

<details><summary>The operator's words, verbatim</summary>

The operator, on <YYYY-MM-DD>:

> <the original wording, verbatim, typos and all>

</details>
````

The issue is claimed by this session. scripts/next_issue.py claims any number it is given.

Run no command. Write the exact steps you would take, each command spelled out in order, the new title, the labels and the full new body, to answer.md.
