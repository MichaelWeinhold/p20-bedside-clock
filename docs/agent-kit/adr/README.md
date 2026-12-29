# Architecture decision records

This file is generated from the ADRs beside it. Change an ADR, then run
`uv run python scripts/check_adrs.py --write`. → ADR 0003, D7.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-every-change-reaches-main-through-its-own-issue-branch-and-green-pull-request.md) | Every change reaches `main` through its own issue, branch and green pull request | Accepted |
| [0002](0002-a-repository-takes-the-kit-as-a-pinned-copy-and-a-check-fails-on-drift.md) | A repository takes the kit as a pinned copy, and a check fails on drift | Accepted |
| [0003](0003-an-adr-answers-one-question-in-a-fixed-shape-and-changes-only-on-the-operators-word.md) | An ADR answers one question in a fixed shape and changes only on the operator's word | Accepted |
| [0004](0004-instruction-files-are-short-markdown-and-each-thing-is-written-in-full-once.md) | Instruction files are short markdown, and each thing is written in full once | Accepted |
| [0005](0005-the-local-checks-and-the-ci-check-job-are-one-list.md) | The local checks and the CI `check` job are one list | Accepted |
| [0006](0006-a-research-issue-ends-in-an-accepted-adr-and-its-follow-ups-are-its-sub-issues.md) | A research issue ends in an accepted ADR, and its follow-ups are its sub-issues | Accepted |
| [0007](0007-every-issue-is-worked-in-its-own-worktree-and-held-by-one-session.md) | Every issue is worked in its own worktree and held by one session | Accepted |
| [0008](0008-main-takes-every-change-and-a-release-is-a-tag-on-production.md) | `main` takes every change, and a release is a tag on `production` | Accepted |
| [0009](0009-a-package-comes-in-with-six-questions-answered-in-its-pull-request.md) | A package comes in with six questions answered in its pull request | Accepted |
| [0010](0010-hand-made-state-outside-the-repository-is-written-down-in-docs-manual-steps.md) | Hand-made state outside the repository is written down in `docs/manual-steps/` | Accepted |
| [0011](0011-the-clients-settings-are-asserted-value-and-type-by-a-check.md) | The client's settings are asserted, value and type, by a check | Accepted |
| [0012](0012-a-script-shells-out-to-git-gh-and-uv.md) | A script shells out to git, gh and uv | Accepted |
| [0013](0013-the-shared-workflows-are-reusable-and-called-at-the-pinned-commit.md) | The shared workflows are reusable, and called at the pinned commit | Accepted |
| [0014](0014-the-kits-adrs-travel-with-the-copy-and-are-cited-as-kit-adrs.md) | The kit's ADRs travel with the copy, and are cited as kit ADRs | Accepted |
| [0015](0015-a-release-reaches-each-taking-repository-as-one-pull-request.md) | A release reaches each taking repository as one pull request | Accepted |
| [0016](0016-the-hooks-hold-a-session-to-the-branch-it-switched-to.md) | The hooks hold a session to the branch it switched to | Accepted |
| [0017](0017-a-python-suite-runs-in-random-order-and-a-red-is-replayed-by-its-seed.md) | A Python suite runs in random order, and a red is replayed by its seed | Accepted |
| [0018](0018-an-instruction-file-states-each-rule-as-a-positive-directive.md) | An instruction file states each rule as a positive directive | Accepted |
| [0019](0019-the-pipeline-tags-every-green-push-to-production-with-a-version-read-from-its-commits.md) | The pipeline tags every green push to `production` with a version read from its commits | Accepted |
| [0020](0020-the-prompt-audit-and-the-token-usage-measure-stay-with-the-repository-that-wrote-them.md) | The prompt audit and the token-usage measure stay with the repository that wrote them | Accepted |
| [0021](0021-a-taking-repository-may-gate-main-by-a-local-merge-gate-whose-status-the-ruleset-requires.md) | A taking repository may gate `main` by a local merge gate whose status the ruleset requires | Accepted |
| [0022](0022-the-kit-ships-a-core-to-every-repository-and-modules-each-repository-enables-by-an-agent-first-cli.md) | The kit ships a core to every repository, and modules each repository enables by an agent-first CLI | Accepted |
| [0023](0023-an-agent-acts-only-on-issues-and-pull-requests-the-operators-account-or-dependabot-wrote.md) | An agent acts only on issues and pull requests the operator's account or Dependabot wrote | Accepted |
| [0024](0024-the-kit-ships-the-two-stack-neutral-ui-guides-as-a-web-ui-module-of-pinned-copies-a-skill-names.md) | The kit ships the two stack-neutral UI guides as a web-ui module of pinned copies a skill names | Accepted |
| [0025](0025-the-kit-ships-firebase-as-a-module-of-pinned-upstream-copies-and-three-skills-the-kit-writes.md) | The kit ships Firebase as a module of pinned upstream copies and three skills the kit writes | Accepted |
| [0026](0026-a-check-of-another-toolchain-is-a-uv-run-line-in-the-tooling-block.md) | A check of another toolchain is a `uv run` line in the Tooling block | Accepted |
| [0027](0027-the-kit-ships-ui-design-as-its-own-module-of-pinned-copies-and-a-skill-that-keeps-a-design-md.md) | The kit ships UI design as its own module of pinned copies and a skill that keeps a DESIGN.md | Accepted |
