# 14. The kit's ADRs travel with the copy, and are cited as kit ADRs

- **Status:** Accepted
- **Date:** 2026-12-16
- **Issue:** #1

In the context of shared files that cite the reason for each rule as `→ ADR n, Dm`,
facing one rule that cites a different ADR in each repository and numbers that collide
with a repository's own, we decided for the kit's ADRs shipped whole with the copy, cited
under a prefix of their own, and the kit's ADR as the one record of a shared decision, and
against citing them by URL, by bare number or renumbered into each repository, to achieve
a reason that sits in the clone at the version the lock names, accepting a log each
taking repository carries but did not write.

## Context

- **The same rule cites ADR 0023, D1 in the base and ADR 0001, D5 in a copy** (issue 1,
  *Scope*).
- **Every rule points at its reason, and the reason lives in `docs/adr/`** (ADR 0004,
  D2).
- **The kit's ADRs 0001 and 0004 to 0011 restate process decisions taken over from the
  base** (issue 2; PR 18).
- **A shipped file must stay byte for byte as locked**, or `check` fails (ADR 0002, D3).

## Decision

### D1 — The kit's `docs/adr/` travels whole, and lands as `docs/agent-kit/adr/`

`agent-kit.toml` lists the directory, so every ADR at the tag ships, not only the ones a
shared file cites. A reason then sits in the clone at the version the lock names, and an
ADR that cites another finds it there too.

### D2 — A shared file cites a kit ADR as `kit ADR <n>, D<m>`

A repository's own ADRs keep the bare `ADR <n>`. The same shipped bytes then read
correctly in this repository and in every taking one, and no number is borrowed.

### D4 — A taking repository deletes the part of its own ADR that a kit ADR decides

It deletes the `### Dm` section and everything only that part held, and a whole ADR once
nothing of it is left, then points each citation at the kit ADR. A part kept with a
`Superseded` mark is a second record that drifts, and an agent can read and follow it.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Citations by URL to this repository | a reason then needs the network, and points at `main` rather than the pinned version | a client follows a URL as readily as a path |
| Only the ADRs a shared file cites | the manifest tracks citations by hand, and an ADR's own citations break | the kit's log grows large enough to burden a taking repository |
| Bare `ADR <n>` in shared files | it collides with each repository's own numbering, as issue 1 found | never |
| Kit ADRs renumbered into each repository's sequence | `sync` rewrites every citation, and a shipped file no longer matches its hash | never |
| The taking repository's part kept, marked `Superseded by kit ADR <n>` | an outdated record stays in the repository, where an agent reads it as a decision | a taking repository must keep its own record of a decision, for an audit |

## Consequences

- **Good:** every rule's reason is one pointer away, in the clone, at the locked version.
- **Good:** a citation means the same in every repository that carries it.
- **Bad:** each taking repository carries the kit's whole log, decisions it never revisits
  included.
- **Bad:** this repository cites its own ADRs as `kit ADR` in shipped files, and as bare
  `ADR` elsewhere.

## Confirmation

- D1: `agent-kit.toml`, and `scripts/agent_kit.py check`.
- D2: `scripts/check_instructions.py`, which fails on a bare `ADR <n>` in a shipped file.
- D4: no ADR in a taking repository's `docs/adr/` holds a part a kit ADR decides.

## Follow-ups

Filed as sub-issues of issue 1 once this ADR is accepted:

1. Shipped files cite `kit ADR <n>, D<m>`, and `check_instructions.py` holds it (D2).
2. `agent-kit.toml` lists `docs/adr/`, landing as `docs/agent-kit/adr/` (D1).
3. The base's process ADRs still missing here are ported, product-free, and the base
   deletes the parts they decide (D4).

## Sources

Read on 2026-12-14.

- Issue 1, *Scope, as found* (2026-11-27), and PR 18, which re-created ADR 0001 as ADRs
  0001 and 0004 to 0011.
