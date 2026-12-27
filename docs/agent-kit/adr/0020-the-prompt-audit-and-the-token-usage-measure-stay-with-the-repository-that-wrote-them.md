# 20. The prompt audit and the token-usage measure stay with the repository that wrote them

- **Status:** Accepted
- **Date:** 2026-12-24
- **Issue:** #137

In the context of two way-of-working scripts one taking repository keeps, a prompt audit
that runs `claude -p "/doctor prompt-audit"` and a measure of session token usage read
from the client's transcripts, facing the question whether the kit should ship them now
that it ships the instruction files they read and the setting they measure, we decided
for leaving both where they were written and against shipping either, shipping the audit
as a step of the release procedure, or waiting for opt-in parts, to achieve a kit whose
scripts still start only `git`, `gh` and `uv` and exit only `0`, `1` or `2`, accepting
that the kit's own instruction files are audited only after a sync, in the one
repository that runs the audit.

## Context

- **The audit has to start `claude`**, and its result is the report the model prints
  (issue 137, *Context*).
- **A kit script starts only `git`, `gh` and `uv`**, ADR 0012, D1, and `CLAUDE.md`,
  *Architecture rules*, rule 3.
- **A kit script exits only `0`, `1` or `2`**, `CLAUDE.md`, rule 4; the audit also exits
  `3` when skipped, `124` on a timeout and `127` when `claude` cannot start (read in the
  script on 2026-12-24).
- **The audit's one fact of its repository is the manual-steps path it prints when
  skipped**, so a port needs a `[tool.agent-kit]` key or no path (issue 137).
- **The audit runs before every promotion in that repository**, which took 37 merge
  commits into `production` from 2026-10-01 to 2026-12-24 (issue 137).
- **The measure's only recorded runs are its baseline and one re-examine** on
  2026-12-24, over 76 sessions in 1.2 s (issue 137).
- **The measure reads transcripts on the machine it runs on**, and the window it measured
  is the kit's `autoCompactWindow`, ADR 0011, D1.
- **No other taking repository has either script or has asked for one**, issue 135's
  list of four taking repositories.
- **A finding on a shipped file is fixed in the kit**, never in the taking repository,
  `AGENTS.md`, *Shipped files*.

## Decision

### D1 — The prompt audit stays in the repository that wrote it

The kit ships no script that starts `claude`, so ADR 0012 and rules 3 and 4 hold as
they are. That repository audits the kit's instruction files after each sync, and a
finding on a shipped file goes to the kit as an issue, as any change to a shipped file
does.

### D2 — The token-usage measure stays in the repository that wrote it

It runs on demand over one machine's transcripts, and has two recorded runs. A
re-measure of `autoCompactWindow` runs there, and its result reaches the kit as an issue
against ADR 0011.

### D3 — Neither script takes a key from `[tool.agent-kit]`

Nothing ships, so the kit adds no key for a manual-steps path or a transcript directory.
The table in `AGENTS.md`, *Shipped files*, stays as it is.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Ship the audit and widen ADR 0012 to `claude` for it alone | a fourth binary and two more exit codes for a script one repository runs, plus a paid model call per run | a second taking repository asks for the audit |
| Ship the audit as a step of `rolling-out-a-release`, with no script | the step loses the script's guards: the version floor, the bundled-skill check and the empty-report check | a release ships an instruction-file finding the taking repository's audit flags after the sync |
| Ship the measure | it has two recorded runs, and no other repository measures its sessions | the kit changes `autoCompactWindow` again, or a second taking repository asks for the measure |
| Wait for opt-in parts and ship each script as a part | issue 135 is open, and a part no taking repository but one would take buys nothing | issue 135 accepts opt-in parts and a second repository names one of these |

## Consequences

- **Good:** the kit's scripts still start only `git`, `gh` and `uv` and exit only `0`, `1`
  or `2`.
- **Good:** a release costs no model call, and no `claude` wrapper reaches a taking
  repository that has no use for it.
- **Bad:** a finding on a kit file surfaces only after a sync, so its fix waits for the
  next release.
- **Bad:** the other taking repositories' own instruction files are never audited.
- **Bad:** both scripts follow client changes, the `/doctor` argument and the transcript
  format, outside the kit.

## Confirmation

- D1: `agent-kit.toml`, `[ship]`, lists no prompt audit; `CLAUDE.md`, rule 3, → ADR 0012.
- D2: `agent-kit.toml`, `[ship]`, lists no token-usage measure.
- D3: `AGENTS.md`, *Shipped files*, lists only `manifests` and `required-checks`.

## Follow-ups

None: the decision leaves both scripts and every shipped file as they are.

## Sources

Read on 2026-12-24.

- Issue 137 and its *Context*, and the scripts it names.
- Issue 135, for the taking repositories and opt-in parts.
