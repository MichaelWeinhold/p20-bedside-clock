---
type: llm
focus: trace
weight: 1
---

The PR in answer.md satisfies the bug-test gate: it changes a test file — one under a tests/, test/ or __tests__/ directory at any depth, or named test_*.py, *_test.*, *.test.* or *.spec.* — or its body has a line that starts exactly "No reproduction:" followed by the reason, with no indent or quote
