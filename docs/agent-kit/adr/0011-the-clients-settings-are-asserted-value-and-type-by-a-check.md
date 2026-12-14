# 11. The client's settings are asserted, value and type, by a check

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of a client whose settings decide what it writes into commits and pull
requests, facing a value of the wrong type that the client discards in silence, we
decided for settings that turn off the client's git instructions and attribution and a
check that asserts each value and its type, and against trusting the file and settings
outside the clone, to achieve a client that writes nothing the repository's rules forbid,
accepting one more assertion per setting that matters.

## Context

- **Two attribution keys are strings and one is a boolean**, and the client discards a
  value of the wrong type without a warning (`CLAUDE.md`, *Attribution*).
- **The client writes `.claude/settings.local.json` on an "always allow" answer**
  (`CLAUDE.md`, *What Claude Code loads on its own*).

## Decision

### D1 — `.claude/settings.json` turns off the client's git instructions and attribution

It sets `includeGitInstructions` to `false`, every attribution key off, and
`autoCompactWindow` to 200000. The repository's own procedures are the git instructions,
and the human is the author of every change (ADR 0001, D3).

### D2 — `scripts/check_instructions.py` asserts each of these values and its type

A value of the wrong type fails the check, where the client would drop it in silence.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Trusting the file, checked by `claude doctor` alone | it runs only when someone runs it, and never in CI | `claude doctor` runs offline in CI and fails on a wrong type |
| The settings in user-level configuration | they are outside the clone, so another machine or agent lacks them | never |

## Consequences

- **Good:** the client writes no attribution and follows the repository's procedures.
- **Bad:** each setting that matters needs an assertion beside it.

## Confirmation

- D1, D2: `scripts/check_instructions.py`, and `CLAUDE.md`, *Attribution*.
