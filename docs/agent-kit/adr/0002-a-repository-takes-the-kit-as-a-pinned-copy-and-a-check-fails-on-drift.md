# 2. A repository takes the kit as a pinned copy, and a check fails on drift

- **Status:** Accepted
- **Date:** 2026-12-27
- **Issue:** #1

In the context of several repositories that run one agent workflow, facing copies of it
that drifted apart in both directions within weeks, we decided for the kit's own files
named in a manifest, written into each taking repository at a tag with a lock of their
hashes, a check that fails on an edited shared file, and full instruction files that the
repository's own `CLAUDE.md` imports, and against a plugin marketplace, a submodule,
symlinks, a generator, a synced block inside a hand-edited file and copies without a
check, to achieve one workflow that every repository runs at a version it can name,
accepting a sync pull request per update, no fix made in place, and a repository's own
rules that only Claude Code loads.

## Context

- **The copies drifted in both directions within weeks**: a skill behind the base, a guard
  script 44 lines apart per copy, an action pin ahead of the base (issue 1, *Scope*).
- **Three smaller repositories have a `CLAUDE.md` only** (issue 1, *Scope*).
- **Claude Code reads `AGENTS.md` only when no `CLAUDE.md` exists**, and follows
  `@path` imports up to four hops, relative to the importing file (Claude Code, *Memory*).
- **The operator works with Claude Code alone**, and plans no other client within the
  next year (issue 1, *Original request*, 2026-12-14).
- **ADR 0004, D1 has `AGENTS.md` hold the rules for every agent**, and `CLAUDE.md` add
  only what is specific to Claude Code.

## Decision

### D1 — A manifest names the shared files, and the kit's own copies are the payload

`agent-kit.toml` lists each shared path and where it lands in a taking repository;
anything not listed stays here. This repository is worked by the same core files, so a
core file runs here before it ships; a module ships without running here (ADR 0022, D7).
A fact only a taking repository has comes from its own `CLAUDE.md` or its
`[tool.agent-kit]` table in `pyproject.toml`, never from a shared file.

### D2 — `scripts/agent_kit.py sync` writes the shared files at a tag, with a lock

Run from a clean checkout of a tag, it writes every shared file into the taking repository
and writes `agent-kit.lock`: the tag, its commit and each file's SHA-256. The change lands
there as an ordinary pull request, judged by that repository's own pipeline.
`scripts/agent_kit.py` is itself shared, so every repository carries the checker that
matches its lock.

### D3 — `scripts/agent_kit.py check` fails on an edited, missing or unlisted shared file

It compares each locked file with its hash and needs no network, so it joins the
repository's `## Tooling` block and its `check` job. An improvement found in a taking
repository is made here and synced back, and the check makes that the only way.

### D4 — A repository's own `CLAUDE.md` imports the kit's full instruction files

The shipped `AGENTS.md` lands at the root and holds every kit rule an agent needs; the
shipped Claude Code part lands as `docs/agent-kit/CLAUDE.md`. Each repository writes its
own `CLAUDE.md`: `@AGENTS.md`, `@docs/agent-kit/CLAUDE.md`, then what is true of that
repository alone — what it is, its architecture rules, its `## Tooling` block. This
repository has the same layout. A shipped file stays whole, so it is hashed like any
other, and no repository ever sees another's own rules.

### D5 — The kit writes only inside a taking repository's clone

It never writes to a user's home directory or a client's user-level configuration. What
lies outside the clone is not pinned, reviewed or reproducible on another machine.

### D6 — A repository takes the kit, or stays light

One the operator still works on takes it by D2. One archived or barely touched keeps a
hand-written `CLAUDE.md` and nothing of the kit. Which is which is the operator's call,
asked per repository.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A Claude Code plugin marketplace | the skills are not in the clone, so `check_instructions.py` cannot measure them; a plugin cannot ship the guard scripts and workflows; each clone needs an install step | a plugin can be vendored into the clone at a pinned version |
| A git submodule | every clone, worktree and CI run must initialise it, a client-made worktree does not, and its files can still be edited in place | CI has to test a taking repository against an unreleased kit |
| Symlinks into a local checkout of the kit | CI and a fresh clone have no such checkout, and a link pins nothing | never, for a file CI reads |
| A generator such as rulesync | it would own the manifest, lock and check, a few hundred lines of standard library here, and enter as a package under ADR 0009 | the taking repositories span clients whose formats it already maps |
| Copies without a check | issue 1 measured the drift they lead to | never |
| One monorepo for all projects | the repositories differ in visibility, language and where they run | never, on this ground alone |
| The kit's rules as a marked block inside each repository's own `AGENTS.md` | `sync` edits a file it does not own, the block eats that file's ceiling, and every sync risks a conflict | a second agent client works in a taking repository |
| `AGENTS.md` generated from the shipped text and a local fragment | a generated file nobody may edit, and a regenerate step after every local edit | a second agent client works in a taking repository |
| A repository's own rules in a file the shipped `AGENTS.md` names | other clients reach them by a pointer they may not follow; no other client is in use | a second agent client works in a taking repository |

## Consequences

- **Good:** every repository names the kit version it runs, and drift fails a check
  before CI.
- **Good:** an improvement made once reaches every repository as a reviewed pull request.
- **Good:** a shipped file is whole, so `sync` and `check` never parse inside one.
- **Bad:** a shared file cannot be fixed in place; an urgent fix is synced from a kit
  branch and followed by the kit's pull request.
- **Bad:** a repository's own rules, its `## Tooling` block included, load in Claude Code
  only, against ADR 0004, D1.
- **Bad:** every taking repository carries a few hundred lines it did not write.

## Confirmation

- D1, D2: `agent-kit.toml` and `scripts/agent_kit.py sync`, with their tests.
- D3: `scripts/agent_kit.py check`, in each repository's `## Tooling` block and `check`
  job.
- D4: `scripts/check_instructions.py`, which asserts the two imports in `CLAUDE.md`.
- D5: `scripts/agent_kit.py`'s tests, which refuse a path outside the repository root.
- D6: the operator's answer on each repository's sub-issue.

## Follow-ups

Filed as sub-issues of issue 1 once this ADR is accepted:

1. `agent-kit.toml`, `scripts/agent_kit.py sync` and `check`, with their tests (D1, D2,
   D3, D5).
2. This repository's instruction files in D4's layout; the scripts read `## Tooling` from
   `CLAUDE.md`, and `check_instructions.py` asserts the imports (D4).
3. ADR 0004, D1 changed by `writing-an-adr`, on the operator's word (D4).
4. The shared files read a repository's own facts from its `CLAUDE.md` or
   `[tool.agent-kit]`: dependency manifests, check names (D1).
5. The most developed repository takes the kit, then the two other workflow repositories
   (D2).
6. The light setup for the repositories the operator names (D6).

## Sources

Read on 2026-12-14.

- Anthropic, [How Claude remembers your project](https://code.claude.com/docs/en/memory),
  Claude Code documentation, undated.
