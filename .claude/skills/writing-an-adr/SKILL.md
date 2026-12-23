---
name: writing-an-adr
description: How to write an ADR in docs/adr/ from the template and open it Proposed for the operator to decide, and how to change one only when the operator calls part of it outdated. Use before creating or editing any file in docs/adr/.
---

# Writing and changing an ADR

**The operator decides every ADR, in words.** An agent writes one `Proposed`, changes one
only on the operator's word, and sets the status that word names, and no other.
→ kit ADR 0003, D10.

## Writing a new ADR

1. **Take the next free number**: the highest `NNNN` in `docs/adr/`, plus one.
2. **Copy the template from `docs/agent-kit/adr/`**, or from `docs/adr/` in the kit
   itself, then fill it in place:

   ```bash
   cp docs/agent-kit/adr/template.md docs/adr/<NNNN>-<the-title-in-kebab-case>.md
   ```

3. **Title**: `# <N>. <the decision, as a statement>`, with `N` unpadded.
4. **Header**: `Status: Proposed`, `Date:` today. Keep `Issue: #<n>` on a research ADR,
   naming the research issue it answers; delete the line on any other.
5. **Y-statement**: one paragraph, every clause filled. When it will not come out, the
   decision is unclear: settle it with the operator before writing on.
6. **Context**: bullets of facts the code cannot show, each saying where it was read.
7. **Decision**: one question per ADR, and `### D1 — …` onward are the parts of its
   answer. A question that could be decided or replaced alone gets its own ADR.
8. **Each `### Dn` and the title state what holds, in one direct, positive sentence** —
   "A changed decision is a new ADR", never "an ADR is never edited" nor "if a decision
   changes, …". The reason follows in a sentence of its own.
9. **Rejected alternatives**: one row per option weighed, with why not and the condition
   that would reopen it, or `never`.
10. **Consequences**: `Good:` and `Bad:` bullets; name a cost even when it is small.
11. **Confirmation**: per decision, the check that holds it or the instruction file that
    states it.
12. **Follow-ups and Sources**: on a research ADR only, sources linked and dated; delete
    both sections on any other.

**Wrap prose at 90 characters**; tables are exempt.

**Put the rule an agent must follow in an instruction file**, citing `→ ADR <n>, D<m>`,
and name that file in `## Confirmation`. The ADR holds why. → `AGENTS.md`, *Where a new
rule goes*.

## Proposing it

Commit and open the pull request by `feature-lifecycle`, with the ADR at
`Status: Proposed`. A research ADR's pull request answers its issue and never closes it.

**The operator decides on the pull request or in the session, in words**: `Accepted`,
`Rejected` or `Parked`. On that word, and only then:

1. Set `Status` to the word's status and `Date` to that day, in one commit by
   `feature-lifecycle`.
2. Quote the operator's word, verbatim and dated, in the pull request's description.

**Merge an ADR's pull request only after that commit.** Merge a rejected or parked ADR's
pull request too, so its reasoning reaches `main`.

## Changing an ADR

**Change an ADR on `main` only when the operator calls a part of it outdated**, or asks
for the change in words. Report anything else found wrong in one — a stale fact, a rule
the code contradicts — to the operator, and leave the file as it is.

1. **Open an issue** for the change, by `feature-lifecycle`, quoting the operator.
2. **Set `Status: Proposed` and `Date:` today** in the header.
3. **Delete the outdated part**: its `### Dm` section, its `## Confirmation` line, and
   every Context bullet, alternatives row and consequence that only it held. Rewrite the
   Y-statement when it named the part.
4. **Leave its number unused.** Never renumber the others, so their citations stay valid.
5. **Add a replacement only when the operator names something new** to take the part's
   place; it takes the next free `D` number. Often nothing replaces it.
6. **Find every citation of the ADR**, and read each hit, ranges such as `D1–D3`
   included:

   ```bash
   git grep -nE "ADR 0*<n>([^0-9]|$)"
   ```

7. **Update each citation of a deleted part in the same pull request**: point it at the
   replacement, or delete the rule it backs once nothing decides it any more.
8. **Propose it** as above; the operator accepts it again in words.
