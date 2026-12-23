# On a `bug`, the tests run twice

Read when the issue carries `bug`.

A fix for an issue labelled `bug` starts with a test that fails **because of the bug**,
written against the unfixed code and watched failing before a line of the fix exists:

```bash
uv run pytest tests/test_<thing>.py -k <name>   # red, and red for the bug's reason
#   … then the fix …
uv run pytest                                   # green, and nothing else moved
```

**Read the red output before continuing** — a failure on a typo or a missing import
reproduces nothing. Commit the test and the fix together, in **one** commit.

**Say out loud when it does not apply**, in a PR body line starting
`No reproduction: <why>`, naming which case; the `bug-test` check fails the PR without a
changed test file, as `.claude/rules/pipeline.md` defines one, or that line:

- The subject is a document, a comment or a message; such an issue is titled `docs:`
  and carries `documentation`, not `bug`.
- Reproducing it would need production data, a paid provider or a real account, which
  the repository's own `CLAUDE.md` keeps tests off.
- It happens only on a real GitHub repository. First look for the part testable here,
  against a faked `gh` or a temporary git repository; only when nothing is left does the
  reproduction go in the PR body.
