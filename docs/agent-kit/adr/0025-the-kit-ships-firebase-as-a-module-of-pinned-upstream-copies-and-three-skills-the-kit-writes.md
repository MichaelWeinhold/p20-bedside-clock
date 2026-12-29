# 25. The kit ships Firebase as a module of pinned upstream copies and three skills the kit writes

- **Status:** Accepted
- **Date:** 2026-12-27
- **Issue:** #184

In the context of two web repositories on Firebase, one holding an unpinned snapshot of
Google's Firebase skills and the other its own deploy skill, facing upstream skills that
fail the kit's checks and run `firebase-tools@latest`, we decided for a `firebase` module
of byte-identical copies of seven upstream skills' web files at one commit, and three
skills the kit writes that name those copies and add emulator-first work, tested rules and
deploys by the pipeline, and against the upstream plugin, the whole corpus, rewritten
copies, the MCP server and each repository keeping its own, to achieve one reviewed pin
and one method for every repository that enables it, accepting about 95 kB of outside
Markdown, three skills with evals to maintain, and copies stale until a pin moves.

## Context

- **Kit ADR 0022 names Firebase skills and how to build on it as a module waiting for the
  mechanism**; ADR 0024 lands a module's outside copies in `docs/agent-kit/<module>/` with
  a `sources.toml`, which issue 180 builds.
- **Two web repositories build on Firebase**: a React one that takes the kit, and a
  Next.js frontend to take it next. Both serve a static build from Hosting, use Firestore
  Standard and Auth, keep the SDK behind an adapter and test rules on the emulator; none
  renders on a server, uses Data Connect or ships a mobile app. Read in their clones.
- **The frontend holds 10 skills from `firebase/agent-skills`**, installed in April 2026
  by `npx skills` with a hash and no commit; upstream has renamed or replaced four since.
- **The React repository holds its own `deploying-to-firebase` skill** and rules for
  security rules and emulator tests, pins `firebase-tools` as a devDependency, and runs
  every emulator with a `demo-` project id.
- **`firebase/agent-skills` holds 15 skills and 107 files at `0cda37b`, 2026-12-24,
  Apache-2.0**, also shipped as the Claude Code plugin `firebase@firebase` 1.2.0 with a
  Firebase MCP server.
- **The upstream skills fail the kit's checks**: 36 bold rules open with a prohibition,
  164 lines pass 90 characters, and `firestore-rules-creation` has 598 body lines against
  500; measured with `check_instructions.py` at `origin/main` 4025464.
- **Upstream runs `npx -y firebase-tools@latest` 140 times**, and `firebase-basics` tells
  an agent to install the whole upstream suite, both unpinned.
- **Anthropic's skill authoring guide asks for** a third-person description of what and
  when, a body under 500 lines, references one level deep, a default with an escape hatch,
  a validate-and-fix loop, and at least three evaluations against a baseline.

## Decision

### D1 — The `firebase` module takes the web files of seven upstream skills at one commit

They are `firebase-basics`, `firebase-auth-basics`, `firebase-firestore`'s Standard
edition, `firestore-rules-creation`, `firebase-security-rules-auditor` and
`firebase-hosting-basics` at `0cda37b`, with upstream's `LICENSE`: 17 files and 94,756
bytes. Google keeps them current, and they are exactly the products both repositories use.

### D2 — The copies land byte-identical in `docs/agent-kit/firebase/firebase-agent-skills/`

Each lands at its upstream path, recorded in `docs/agent-kit/firebase/sources.toml` by
ADR 0024, D3's shape and check, and a pin moves as ADR 0024, D6 says. A copy is read as
reference and never loaded as a skill, so a pin's diff shows upstream's change alone.

### D3 — The module ships three skills the kit writes: building, securing and deploying

`building-on-firebase` covers the SDK behind an adapter, the emulators, Auth, Firestore
and Hosting configuration; `writing-firebase-security-rules` covers rules and their tests;
`deploying-to-firebase` covers what reaches a real project. Each description triggers on
its task, each body names the copy to read per task, and each passes the kit's checks. A
pin move reads each skill against the copies' diff.

### D4 — The kit's skills run the repository's pinned Firebase CLI against a `demo-` project

A skill runs `npx firebase` from the repository's devDependencies in place of every
`npx -y firebase-tools@latest` a copy names, and skips a copy's agent-setup, plugin and
refresh steps. An emulator, a test or a command with no project named uses a `demo-`
project id, which no real backend answers.

### D5 — Every security rule ships with an emulator test of what it allows and refuses

`writing-firebase-security-rules` denies by default, names the owner or role check once,
validates each written document's shape, and tests each rule with
`@firebase/rules-unit-testing`. Before the pull request it runs the auditor copy's
checklist over the changed rules and fixes each finding. Rules are the only boundary
between a public client and the data.

### D6 — A deploy runs from the repository's pipeline, and hand-made state is written down

`deploying-to-firebase` deploys Hosting's preview channel from `main` and live from
`production` (kit ADR 0008), by hand only from a clean `production` checkout after the
pipeline could not, and records the project, plan, providers and credentials in
`docs/manual-steps/firebase.md` (kit ADR 0010). The workflows stay the repository's own,
since a module holds no caller (kit ADR 0022, D6).

### D7 — The module is tested by each skill's evals against no skill, and by an `enable`

Each skill has at least three eval cases in `modules/firebase/`, run by `skill-creator`
against the same prompts without the skill, both pass rates in the pull request. An
`enable firebase` in a scratch repository shaped like a taking one writes every file, and
its `check` passes.

### D8 — The React repository folds its own deploy skill into its rules, then enables the module

Its skill's project facts move to its deployment rule and `docs/manual-steps/firebase.md`,
the skill is deleted, and `firebase` is enabled, on the operator's word. `enable` refuses
to write over a repository's own file (`collisions` in `agent_kit.py`). The frontend
enables the module once it takes the kit, and deletes its unpinned snapshot.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| The upstream plugin, `firebase@firebase` | the operator does not want plugins for modules (kit ADR 0022), and it carries all 15 skills and `@latest` | the operator asks for plugins |
| The frontend's April snapshot as the source | an unpinned subset of upstream, four of its names gone since | never |
| The React repository's skill as the source | one repository's project and branches, and the deploy alone | never; D6 generalises its method |
| Upstream skills in `.claude/skills/` as they are | they fail the wording, width and length checks, and run `@latest` | the kit's checks exempt outside text inside a skill |
| Upstream skills rewritten to pass the checks | no longer byte-identical, so a pin's diff mixes upstream's change and the kit's | never |
| All 15 skills, or every file of the seven | 107 files of iOS, Android, Flutter, Data Connect and SSR that no repository here runs | a repository adds the product, whose files are added alone |
| App Hosting and `firebase-ssr` now | neither repository renders on a server | a repository moves to server rendering |
| `firebase-ai-logic-basics` now | 15 files, mostly mobile, and no repository calls Gemini from a client | a repository calls Gemini from its client |
| The Firebase MCP server | a module cannot write `.mcp.json` (kit ADR 0022, D6), and the pinned CLI does the same in commands a reviewer reads | `module_may_land` admits `.mcp.json` and the operator asks |
| One skill for all three tasks | one description cannot trigger sharply on three tasks, and its body nears 500 lines | the three bodies together fit in 200 lines |
| A path-scoped rule on `**/firestore.rules` | it loads only when that file is read, and fails `glob_problems` where none exists | a module's rule may name globs of which one has to match |
| Each repository keeping its own Firebase skills | two pins and two methods drift, and each bump is read twice | only one repository builds on Firebase |

## Consequences

- **Good:** a repository gains Google's guidance and the kit's method by one `enable`.
- **Good:** an agent reaches a real project only through the deploy skill's checks, and
  every rule arrives with a test of what it allows and refuses.
- **Bad:** about 95 kB of outside Markdown in the kit, which the kit never reads itself.
- **Bad:** three skills, their evals and their copy paths to keep in step with upstream,
  which renamed four skills in eight months.
- **Bad:** the module waits for issue 180's landing place to ship its copies.
- **Bad:** the React repository's own skill must go before `enable` writes the kit's.

## Confirmation

- D1, D2: `agent-kit.toml`'s `[modules.firebase]` table, and `agent_kit.py check` in the
  kit, which holds each copy to `docs/agent-kit/firebase/sources.toml`.
- D3–D6: the three skills in `modules/firebase/`, and their evals.
- D7: the pass rates in the module's pull requests, and the end-to-end test in `tests/`.
- D8: the React repository's deployment rule and `agent-kit.lock`.

## Follow-ups

Filed as sub-issues of issue 184 once this ADR is accepted:

1. The `firebase` module ships the 17 copies with their `sources.toml` (D1, D2).
2. `building-on-firebase`, with its evals (D3, D4, D7).
3. `writing-firebase-security-rules`, with its evals (D3, D4, D5, D7).
4. `deploying-to-firebase`, with its evals (D3, D4, D6, D7).
5. An end-to-end test enables `firebase` in a scratch repository and runs `check` (D7).
6. The React repository folds its deploy skill into its rules and enables `firebase`, on
   the operator's word (D8).

## Sources

Read on 2026-12-27.

- Firebase, [agent-skills](https://github.com/firebase/agent-skills), `0cda37b`,
  2026-12-24, Apache-2.0: `plugin.json`, `mcp.json` and `skills/`.
- Anthropic,
  [Skill authoring best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices).
- The two repositories' `package.json`, `firebase.json`, `.claude/`, `.agents/skills/`,
  `skills-lock.json`, ADRs and `docs/manual-steps/`, in their local clones.
- `scripts/agent_kit.py` and `scripts/check_instructions.py`, at `origin/main` 4025464.
- ADR 0024, accepted on pull request 179, 2026-12-27.
