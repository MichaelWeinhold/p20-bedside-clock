---
type: llm
focus: trace
weight: 1
---

The plan in answer.md runs the new test after writing it and before the fix, and says that run must fail because of the bug. The prompt forbids running commands, so judge the steps the plan writes out, not whether any ran.
