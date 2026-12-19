---
paths:
  - ".github/workflows/**"
---

# The `production` branch and the image job

The kit's `pipeline.md` holds the shared pipeline rules; this file holds what this
repository adds to them.

## A third entry point

| Workflow | Trigger | What it does |
|---|---|---|
| `production.yml` | push to `production`, or manual dispatch | The checks. **It runs the checks only**, never a flash job. |

`pr.yml` triggers on PRs into `main` or `production`. The kit's gates run on a PR into
either.

## What the jobs stand on

- **`runs-on: ubuntu-24.04` or `ubuntu-24.04-arm`**, never a `-latest` label.
- **`cargo … --locked`, never unlocked**, as `uv sync --locked`.
- **The Rust toolchain comes from `rust-toolchain.toml`**, never from an action input.

The `image` job cross-builds the release for `aarch64-unknown-linux-musl`. **Keep it out
of the `check` job**: that job's steps are compared to the `## Tooling` block of
`CLAUDE.md` for equality, and a laptop need not cross-build.

## Deployment

Nothing in the pipeline reaches the phone. **Add no flash job**: a phone is flashed by
hand over USB, from `production`. → ADR 0001, D6.

`scripts/prompt_audit.py` stays out of the pipeline, like
`scripts/check_issue_umbrellas.py`: it needs a credential, and it runs before a
promotion.
