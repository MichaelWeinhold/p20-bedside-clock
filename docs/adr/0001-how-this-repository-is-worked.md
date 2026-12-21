# 1. Nothing in the pipeline writes to the phone

- **Status:** Accepted
- **Date:** 2026-12-21
- **Recorded with:** the bootstrap, issue 1. Shrunk by issue 170 to the one decision of
  this repository alone; D1–D5 and D7–D9 repeated what the kit's ADRs decide.

## Context

- **One person is the feedback loop with the phone**: they flash it, read what it shows,
  and paste the logs back. It is reached over USB from their Mac and never from a runner.
- **The phone cannot be tested in CI.** Everything that can be checked without it is
  checked on the host (`CLAUDE.md`, *Testing*).
- **`production` is the image that is on the phone**, and takes `main` by a merge-commit
  pull request (kit ADR 0008, D2).
- **How the repository is worked otherwise** — issues, branches, checks, worktrees,
  packages, manual steps, settings — is decided in `docs/agent-kit/adr/`.

## Decisions

### D6. A person at the cable flashes the phone, from a checkout of `production`

Every write to the phone is a step run by hand, over USB, and no workflow reaches the
phone. A write that can soft-brick the device then happens only when someone is there to
read what came up and roll it back.

**Rejected:** a flash job on a self-hosted runner with the phone attached — it would put
a write to the device behind a push, and the partitions it may write would depend on the
job rather than on a person at the cable. *Reopens* never for writes; a read-only job
that boots an image tethered and reads its log could be proposed on its own.

## Confirmation

- D6: `.claude/rules/production.md`, *Deployment*; the comment in
  `.github/workflows/production.yml`.
