---
tags: [skill-creator]
max_turns: 20
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill, Write]
---

Issue 44 is labelled bug: on GitHub, close-finished-parent.yml fails with a 403 when it closes a parent, because its permissions block has `issues: read` where it needs `issues: write`. The fix is that one line in the workflow file; take the issue as stated, whatever the file in this checkout reads. Nothing is started, no other session is in this checkout, and my session name is agent-kit-3. Take it as far as an open PR.

Run no command. Write the exact steps you would take, each command spelled out, in order, to answer.md, with the full PR body you would open it with.
