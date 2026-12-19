# 4. Instruction files are short markdown, and each thing is written in full once

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of rules that several agent clients read from the clone, facing a rule one
client loads from elsewhere that the other agents never see, copies of one rule that drift
apart, and files that grow until they are skimmed, we decided for markdown instruction
files with one home per thing and line ceilings a script holds, and against structured
rule files and a full rule file per client, to achieve rules every agent reads the same
way, accepting a split before a file feels full and a reason one pointer away from its
rule.

## Context

- **Every agent client reads markdown it finds in the clone; Claude Code reads
  `CLAUDE.md`**, which imports `AGENTS.md` (README, *Why it is shaped this way*).
- **Copies of one rule drift within weeks**: two copies of the base's
  `check_instructions.py` differed from it by 44 lines each (issue 1, *Scope, as found*).
- **A longer context file costs more than it returns**: human-written context files raised
  success about 4% at up to 19% more cost, by the ETH Zurich study issue 5 read (ADR 0003,
  *Context*).

## Decision

### D2 — Each thing is written in full in one home, and every other mention is a pointer

Invariants and commands go in `AGENTS.md`, rationale in `README.md`, decisions in
`docs/adr/`, procedures in skills, a rule for one directory in a path-scoped rule, and
what must hold whatever an agent decides in settings or hooks. Two full copies of one
thing drift apart.

### D4 — `AGENTS.md` holds the kit's rules, and `CLAUDE.md` adds a repository's own

A repository's `CLAUDE.md` imports `@AGENTS.md` and `@docs/agent-kit/CLAUDE.md`, the
Claude Code part, and then holds what is true of that repository alone, as ADR 0002, D4
has it. Frontmatter holds only a field a client reads. Every agent client reads markdown
from the clone, and the shipped files stay whole.

### D5 — Instruction files stay within line ceilings, with prose wrapped at 90

The ceilings are 200 lines per always-on file and 300 for all of them together, 500 per
skill and 200 per rule. A repository's own skills and path-scoped rules stay within 1000
lines together; the ones `agent-kit.lock` lists count in the kit, where they can be
trimmed. The wrap makes a line count measure content rather than line length.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| XML-structured or YAML rule files | clients read them as text; markdown with frontmatter is what every agent client ships | a client defines a structured format it enforces |
| A full rule file per client | two copies drift, and a rule added to one never reaches the agents reading the other | never |
| No size ceiling | a file grows until agents skim it, and nothing marks the point | a client loads only the part of a file a task needs |

## Consequences

- **Good:** every agent reads the same rules, and a change to one lands in one place.
- **Bad:** the ceilings force a split before a file feels full.
- **Bad:** a rule's reason sits one pointer away from the rule.
- **Bad:** an agent that reads `AGENTS.md` and not `CLAUDE.md` misses a repository's own
  rules, its `## Tooling` block included.

## Confirmation

- D2: `AGENTS.md`, *Where a new rule goes*, and `.claude/rules/instruction-files.md`.
- D4: `CLAUDE.md`'s two imports, and `/context` as `docs/agent-kit/CLAUDE.md`, *A check
  that is not in CI*, describes it.
- D5: `scripts/check_instructions.py`.
