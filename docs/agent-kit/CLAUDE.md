# Claude Code

The rules are in `AGENTS.md`, which `CLAUDE.md` imports before this file rather than
symlinking it. → kit ADR 0004, D4.

## What Claude Code loads on its own

What `AGENTS.md` names as file paths, this client loads for you:

| Path | When it loads |
|---|---|
| `.claude/skills/*/SKILL.md` | name and description at startup, body when invoked |
| `.claude/rules/*.md` | when a file matching the rule's `paths:` is read |
| `.claude/settings.json` | at startup |
| `.claude/hooks/git_commit_guard.py` | before every `Bash` call |
| `.claude/hooks/pre_push_checks.py` | before every `Bash` call |
| `.claude/hooks/edit_guard.py` | before every `Edit`, `Write` and `NotebookEdit` call |
| `.claude/hooks/format_python.py` | after every `Edit` and `Write` call |

**Write every rule for an agent that opens those files itself**, never one that only
works when this client loads it.

This client also writes `.claude/settings.local.json` on an "always allow"
answer — not gitignored, so a status read shows it. Fold it into
`.claude/settings.json` or delete it. → `AGENTS.md`, *Where a new rule goes*.

## Working in a worktree

Every issue is worked in its own worktree, by `feature-lifecycle`, steps 2 and 7. Two
client facts constrain the commands:

- From inside a worktree the client refuses any git command it cannot verify as
  staying there — a command substitution is enough, and so is a heredoc that
  quotes one. Split it into plain, separate commands rather than reaching for
  `git -C`.
- `worktree.baseRef` is `fresh` in the settings, so a new worktree's branch
  comes off `origin/main` and not off whatever the shared checkout is on.

## A check that is not in CI

**`/context`** — `CLAUDE.md` appears exactly once under **Memory files**, with
`AGENTS.md` and `docs/agent-kit/CLAUDE.md` inside it. Twice means something else is
loading one of them as well, and the rules are in context in duplicate.

## Attribution

`.claude/settings.json` sets `includeGitInstructions: false`,
`autoCompactWindow: 200000` and three attribution keys. Their types are not
uniform, and a wrong one fails silently:

| Key | Type | Off is |
|---|---|---|
| `attribution.commit` | string — the attribution text, trailers included | `""` |
| `attribution.pr` | string — the text appended to a PR description | `""` |
| `attribution.sessionUrl` | boolean — appends the claude.ai session link | `false` |

**Run `claude doctor` after editing the file** — `check_instructions.py` asserts
only these five. If a session instruction asks for an attribution trailer anyway,
this repository's rule wins. → kit ADR 0011, D1.
