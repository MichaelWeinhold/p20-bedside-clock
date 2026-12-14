# 8. A release of the kit is a tag on `main`, cut by hand

- **Status:** Accepted
- **Date:** 2026-12-14

In the context of a kit that nothing deploys and other repositories pin, facing a branch
model taken from repositories that promote to a host or a device, we decided for `main`
as the one branch and a release as a tag on it cut by hand, and against a `production`
branch and release automation, to achieve a release that names exactly the commit a
consumer pins, accepting a release that waits until someone cuts it.

## Context

- **The base repository keeps a `production` branch** because it runs on a host; the kit
  was bootstrapped without one (issue 2, *Scope*).
- **How other repositories take and pin the kit** is issue 1's question, open on PR 4.

## Decision

### D1 — `main` is the one branch, and a release is a tag on it, cut by hand

Nothing in the pipeline publishes or tags. Nothing here is deployed, and a repository
that takes the kit pins a tag or a commit of `main`.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| A `production` branch | there is nothing to promote; a tag pins exactly the commit a consumer needs | the kit grows something that runs somewhere on its own |
| Release automation that tags from the commit log | a tool and a token for a step one person does by hand | releases come often enough that a hand cut is skipped |

## Consequences

- **Good:** a tag names exactly the commit a consumer pins.
- **Bad:** a release waits until someone remembers to cut it.

## Confirmation

- D1: `.claude/rules/pipeline.md`, *Releases*, and `main.yml`, which publishes nothing.
