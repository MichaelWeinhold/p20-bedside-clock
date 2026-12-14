# 9. A package comes in with six questions answered in its pull request

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of a kit whose scripts use the standard library only, facing an agent that
adds a package to solve a small problem without saying why, we decided for six written
answers in the pull request that adds a package and a gate that requires them, and
against judgment alone and an allowlist, to achieve a package that enters only when it is
worth it, accepting a section to write for every new development tool.

## Context

- **The scripts use Python's standard library only** (`AGENTS.md`, architecture rule 2),
  so every package here is a development tool.
- **Dependabot opens the version bumps**, as PR 17 did for `setup-uv` on 2026-12-08.

## Decision

### D1 — The pull request that adds a package answers six questions about it

A `## Dependency: <name>` section says what it replaces, who publishes it, whether it is
maintained, its licence, what it pulls in, and where it runs. A package is cheap to add
and costly to take out again.

### D2 — A version bump goes in as it is

A bump changes no answer to the six questions, and Dependabot opens it with no section.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Judgment alone, with no gate | an agent adds a package without saying why, and nothing marks it | never |
| An allowlist of packages | a list to keep for a handful of development tools, which says nothing about why one is there | the kit takes on runtime packages |

## Consequences

- **Good:** every package carries the reason it is here.
- **Bad:** a new development tool costs a written section in its pull request.

## Confirmation

- D1, D2: `scripts/check_dependencies.py` in `pr-dependencies.yml`, required as
  `dependencies`.
