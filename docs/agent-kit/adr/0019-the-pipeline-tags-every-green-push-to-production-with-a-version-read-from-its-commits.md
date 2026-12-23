# 19. The pipeline tags every green push to `production` with a version read from its commits

- **Status:** Accepted
- **Date:** 2026-12-19
- **Issue:** #66

In the context of a kit whose taking repositories pin a tag, facing 19 commits that
reached `main` in four days after the last hand-cut tag, one of them breaking, we decided
for a job in `production.yml` that tags each green push to `production` with the next
version, read from the Conventional Commits prefixes since the last tag by a
standard-library script, and against tagging every push to `main`, a release pull
request, a label, a schedule and a maintained release action, to achieve a release the
operator makes by one promotion and nobody has to tag or publish, accepting a token that
may write tags and Releases and a version number that climbs with every promotion.

## Context

- **The hand cut is skipped**: `v0.1.0` and `v0.2.0` were cut on 2026-12-14, and 19
  commits reached `main` untagged by 2026-12-18, one marked breaking, `chore(#77)!`
  (`git log v0.2.0..origin/main`).
- **Every commit on `main` is one squash merge whose subject carries a Conventional
  Commits prefix**; the commit guard allows no body (`AGENTS.md`, *How work happens
  here*).
- **`production` takes `main` only by a merge-commit pull request** (ADR 0008, D2).
- **`scripts/agent_kit.py sync` refuses a kit checkout that is not at a tag**, unless
  `--untagged`, and writes the tag and its commit into the lock.
- **A tag or pull request made with `GITHUB_TOKEN` starts no other workflow**, except
  `workflow_dispatch` and `repository_dispatch` (GitHub Docs, *Triggering a workflow*).
- **The release-please action needs a personal access token for checks to run on its
  release pull request** (release-please-action README).
- **The one ruleset targets `refs/heads/main`**; nothing protects a tag
  (`gh api repos/<repo>/rulesets`, 2026-12-19).
- **The repository page shows a Releases box since issue 113**, and `v0.1.0`, `v0.2.0`
  and `v0.3.0` have Releases with generated notes, made by hand (`gh release list`,
  2026-12-19).
- **GitHub CLI 2.106.0 is on the `ubuntu-24.04` runner image** (runner-images readme).
- **`GITHUB_TOKEN` cannot create a Release whose new tag points at a commit that changes
  `.github/workflows/`**; a Release for a tag already pushed needs only push access
  (GitHub REST API, *Create a release*).
- **GitHub's REST reference names no default start for generated notes**; the hand-made
  Releases passed `--notes-start-tag`.

## Decision

### D1 — Every push to `production` whose checks pass is tagged by the pipeline

A `tag` job in `production.yml` runs after its `checks` job and tags the commit they
checked. A release is then the operator's one promotion, and its tag and version follow
by themselves.

### D2 — The script counts the commits since the newest `v*` tag on `production`

It reads them with `git log --no-merges`, so a promotion's merge commit counts for
nothing, and it tags nothing when that tag is already on the commit. A red run or a tag
cut by hand then loses no commit and doubles no tag.

### D3 — The version is read from the subjects of those commits

Before `1.0.0`, a `!` before the colon raises the minor version and anything else the
patch. From `1.0.0`, `!` raises the major, `feat` the minor, and anything else the patch.
`1.0.0` itself is cut by hand, on the operator's word. Every type raises at least the
patch, unlike Conventional Commits, because the kit's prose ships as much as its code;
before `1.0.0` the minor digit then says exactly that a taking repository must look.

### D4 — A standard-library script here does the work, shelling out to `git` alone

The script stays in this repository and is not shipped; the `tag` job gets
`contents: write` from `GITHUB_TOKEN` and the `checks` job keeps `contents: read`. No
package or action comes in, so kit ADR 0009, D1 asks nothing, and no branch ruleset
changes for it, since a tag push updates no branch.

### D5 — The tag is annotated with the subjects of the commits it adds

The rollout issue in a taking repository lists `git log <lock tag>..<tag>`, and the
annotation holds the same list for anyone who reads the tag alone.

### D6 — A tag ruleset keeps every `v*` tag where it was cut

It restricts updates and deletions of `refs/tags/v*`, with no bypass, and leaves creation
open to the job and the operator. A lock names a tag and its commit, so a moved tag would
make the two disagree. The ruleset is written down in `docs/manual-steps/`, in this
repository alone.

### D7 — The operator starts a release, and the rollout follows its tag

On the operator's word, `rolling-out-a-release` promotes `main` to `production`, waits
for the tag the pipeline cuts, and offers that tag, or the one the operator names.
ADR 0015's reasons for a rollout the operator starts are unchanged, and the promotion is
the one step left to start.

### D8 — The `tag` job publishes a GitHub Release for the `v*` tag on the commit it checked

It runs `gh release create --verify-tag` for the tag the job pushed, with GitHub's
generated notes from the `v*` tag before it, and leaves a tag that already has a Release
alone. The repository page shows the Releases box, so a Release made by hand falls
behind the tags the way the hand cut did. A re-run on a tagged commit with no Release
makes the missing one.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Keep the hand cut | it is already skipped: 19 commits in four days went untagged | merges here drop to a few a month |
| Tag every green push to `main` | about five tags a day, and releases the operator never chose (ADR 0008, D2) | promotions are skipped the way hand cuts were |
| A release pull request, by release-please or by a script here | a pull request made with `GITHUB_TOKEN` runs no check, so the required checks never report without a personal access token | a GitHub App with a token for this repository is installed anyway |
| A tag only when a pull request carries a `release` label | someone still has to remember, which is what failed | never |
| A tag on a schedule, weekly or daily | a fix waits for the schedule, and the operator chooses no release | promotions are skipped the way hand cuts were |
| A tag only for a promotion that changed a shipped file | what ships also covers the reusable workflows the callers pin, which `agent-kit.toml` does not list, so the script would guess | the rollout opens many pull requests that change nothing but the lock |
| Conventional Commits' bump as written: no tag for `docs`, `chore` and the rest | a `docs` change to `AGENTS.md` or a skill ships to every taking repository | never |
| `feat` raises the minor before `1.0.0` as well | the minor digit would no longer tell a breaking change from a new feature | the kit reaches `1.0.0` |
| semantic-release, python-semantic-release or a small tag action | a package or a third party's code with `contents: write` on a repository others pin, for what a short script does; the first is also Node | the version logic grows past what a short script holds |
| A Release made by hand for each new tag | it is skipped the way the hand cut was, and the page then shows an old version as the latest | never |
| No Release, the tags alone | the repository page shows the Releases box, which then stops at the last Release made | GitHub stops showing Releases on the repository page |
| Release notes from the tag's annotation, `--notes-from-tag` | the annotation lists commit subjects, which the tag already shows; generated notes link each merged pull request | the generated notes stop listing the pull requests |
| A release action from the Marketplace | a third party's code with `contents: write` on a repository others pin, for one `gh` command the runner already has | `gh` leaves the runner image |
| A tag ruleset restricting creation as well | only the operator and the pipeline can write here, and a bypass for Actions adds a setting to keep | another person gets write access |
| A rollout started by each tag | as ADR 0015 found, a token to every taking repository and a list of them | as ADR 0015's rows |

## Consequences

- **Good:** every promotion is a tag a taking repository can pin, with no hand cut.
- **Good:** a breaking change shows in the version, before `1.0.0` too.
- **Good:** the Releases page lists every tag with its pull requests, with no hand step.
- **Good:** no package, action or personal access token comes in.
- **Bad:** a release still waits for the operator to promote.
- **Bad:** a promotion that changes no shipped file still makes a release, whose rollout
  changes only the lock.
- **Bad:** the pipeline holds a token that writes tags and Releases, and a manual step
  sets up the tag ruleset.

## Confirmation

- D1, D2, D3, D4, D5: the `tag` job in `production.yml` and its script's tests; and
  `.claude/rules/pipeline.md`, *Releases*.
- D6: the manual-steps file for the rulesets.
- D7: `rolling-out-a-release`, step 1.
- D8: the `tag` job in `production.yml`; and `.claude/rules/pipeline.md`, *Releases*.

## Follow-ups

Filed as sub-issues of issue 66:

1. `chore`: `production` starts at `v0.2.0`, with its branch ruleset and the tag ruleset,
   written down in `docs/manual-steps/` (ADR 0008, D2; D6).
2. `feat`: `production.yml` runs the checks and a `tag` job by a standard-library script,
   `pr.yml` gates pull requests into `production`, and `.claude/rules/pipeline.md` says
   so (D1–D5).
3. `feat`: `rolling-out-a-release` promotes `main` on the operator's word and offers the
   tag the pipeline cuts, with its evals run (D7).

## Sources

Read on 2026-12-19.

- GitHub Docs, [Triggering a workflow](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow),
  *Triggering a workflow from a workflow*.
- GitHub Docs, [About rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets).
- Google, [release-please-action](https://github.com/googleapis/release-please-action),
  README, v5.0.4 of 2026-12-18.
- [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/),
  *Summary*.
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html), item 4.
- GitHub CLI manual, [gh release create](https://cli.github.com/manual/gh_release_create).
- GitHub Docs, [REST API endpoints for releases](https://docs.github.com/en/rest/releases/releases),
  *Create a release* and *Generate release notes content for a release*.
- actions/runner-images, [Ubuntu 24.04](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md),
  *CLI Tools*.
- The base repository's `promoting-to-production` skill and `production.yml`, read on
  2026-12-19.
