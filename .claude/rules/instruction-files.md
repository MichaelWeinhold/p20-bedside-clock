---
paths:
  - "AGENTS.md"
  - "CLAUDE.md"
  - "docs/agent-kit/CLAUDE.md"
  - ".claude/rules/**"
  - ".claude/skills/**"
---

# Writing instruction text

Where a rule goes is `AGENTS.md`, *Where a new rule goes*. This file is how it is written.
→ kit ADR 0004, D2, D4 and D5; kit ADR 0018.

- **One directive per sentence**: what to do, not why.
- **Open a rule with the act an agent performs**: "Keep every test off GitHub", never
  "Never let a test reach GitHub". → kit ADR 0018, D1.
- **Name what a rule forbids after its directive, as a contrast**, and only for a near
  miss the directive leaves open: "`ubuntu-24.04`, never a `-latest` label".
  → kit ADR 0018, D2.
- **Give a reason in one clause at most, and only where it decides a case the directive
  does not name.** A longer argument goes to `README.md` or an ADR, behind a `→`
  pointer. → kit ADR 0018, D3.
- **Keep one sentence for a rule a mechanism holds, and name the mechanism in it**: "Keep
  `.env` untracked; `checks / secrets` fails the build on one." → kit ADR 0018, D4.
- **State a rule as it stands, and cite the issue or ADR behind it by number**, rather
  than tell an incident, a dated reading or what was "originally".
- **Give a skill a `## Gotchas` section, its last, only for a mistake an agent made with
  it that no step of the skill answers.** Word each gotcha as a rule, and cite the issue,
  pull request or eval case that found it.
- **Say only what nothing already loaded says**: leave out what the code, a sibling file,
  the skill's own `description` or the client already says.
- **Write plain imperatives**, bold where a rule must not be missed, and never "CRITICAL"
  or "MUST" in capitals.
- **Wrap prose at 90 characters**, outside fenced code and tables, so a line count
  measures what it claims to.
- **Write Markdown only.** YAML frontmatter holds only a field a client reads — `paths:`
  on a rule, `name:` and `description:` on a skill; rules stay out of XML sections, JSON,
  YAML and TOML.
