# 24. The kit ships the two stack-neutral UI guides as a web-ui module of pinned copies a skill names

- **Status:** Accepted
- **Date:** 2026-12-27
- **Issue:** #136

In the context of two taking repositories that build a frontend on different stacks, and
the base repository's pinned copies of four outside UI guides, facing two of those guides
that hold for any web page yet live in one repository alone, we decided for a `web-ui`
module holding byte-identical copies of `modern-web-guidance`'s eight guides and Vercel's
review, each pinned to a full commit SHA under `docs/agent-kit/web-ui/`, named by a skill,
and against a rule scoped by extension, copies inside the skill with a wording exemption,
the stack guides in the kit, and each repository keeping its own copies, to achieve one
pin a release moves for every repository that enables it, accepting about 116 kB of
outside Markdown the kit never reads, a new place a module may land, and a stack's
repository that still adds its own guides.

## Context

- **Kit ADR 0022 ends by naming this issue to weigh the UI guides as the first module**,
  and three modules wait for the mechanism: UI, front-end design and Firebase.
- **Two of the four taking repositories build a frontend**: the base one on Svelte with
  Tailwind 4, one smaller one on React 19, Vite and Tailwind 4; read in their clones on
  2026-12-27.
- **The base repository's ADR 42 copies four guides into `docs/reference/ui/`**, 31 files
  and 217,516 bytes, each pinned to a full commit SHA in a `sources.toml` and held by a
  test; read at its `origin/main` 007db22.
- **Two of the four are stack-neutral**: eight `modern-web-guidance` guides on HTML, CSS
  and accessibility, and Vercel's `command.md` review. With their licences they are 11
  files and 116,116 bytes, and each hash matches its `sources.toml` entry.
- **The other two are the stack's**: shadcn-svelte's skill and Svelte's
  `svelte-core-bestpractices`, which the base repository's ADR 41 ties to its stack.
- **Neither stack-neutral source has moved since its pin**: `git ls-remote` gives
  `f86bda7` and `434b7f9` as `HEAD` on 2026-12-27, released 2026-12-14 and 2026-10-05.
- **`agent_kit.py` lets a module land only in `.claude/skills/<skill>/`, as a `.md` in
  `.claude/rules/`, or in `scripts/`** (`module_may_land`, at `origin/main` 4025464).
- **Kit ADR 0018's wording check reads every `.md` in a module's skill**, in the kit and
  under a taking repository's `.claude/skills/` (`check_instructions.py`,
  `module_problems` and `wording_files`). Seven of the eight guides open 44 bold rules
  with "Don't", "No" or "Never", so a byte-identical copy there fails the check.
- **`glob_problems` fails a rule glob that matches no file in the repository**, and a
  module's rule must glob by extension or file name (kit ADR 0022, D6). A rule scoped to
  `**/*.svelte` fails in the React repository, and `**/*.tsx` in the Svelte one.
- **`agent-kit.lock` hashes every file a module ships**, so `agent_kit.py check` fails on
  an edited copy in a taking repository without a test of that repository's own.
- **Vercel's `command.md` is a slash command over `$ARGUMENTS`**, and its hydration and
  `onPaste` items are React's, which hold in the React repository and nowhere else.
- **The guides point at each other with `npx modern-web-guidance retrieve`**, which runs
  an unpinned npm package; the base repository's ADR 42 rejected that route.

## Decision

### D1 — The kit ships `modern-web-guidance`'s eight guides and Vercel's review as the `web-ui` module

The copies are the eight guides the base repository's ADR 42, D4 chose, at `f86bda7`, and
`command.md` at `434b7f9`, each with its source's licence. They are written for any web
page, so every repository that builds a frontend gains them by one `enable`.

### D2 — The stack guides stay with the repository whose stack they serve

shadcn-svelte's skill and `svelte-core-bestpractices` stay in the base repository under
its ADR 41 and 42, and the React repository adds its stack's guides itself. A stack guide
in the kit would be a module per stack for one repository each.

### D3 — A copy lands byte-identical in `docs/agent-kit/web-ui/<owner>-<repository>/`, recorded in a `sources.toml`

The module ships each copy at its source's own path under that folder, with
`docs/agent-kit/web-ui/sources.toml` naming each file's repository, commit and SHA-256.
`agent_kit.py` lets a module land reference copies in `docs/agent-kit/<module>/`, and the
kit's check holds each copy to its hash and fails on a file the manifest does not name.
Outside text kept out of `.claude/` is never read as the kit's own instructions, so the
copies stay byte-identical and the wording check stays whole.

### D4 — The `building-a-web-page` skill names the copy to read per task and runs the review

Its description loads it before a page, component or stylesheet is written and before a
frontend pull request opens. Its body names the copy for each task, runs `command.md` over
every changed page with each finding reported as `file:line` and fixed before the push,
and skips the items of a framework the repository does not use. A skill triggers on the
task in any stack, where a rule's glob would fail in the repository without it.

### D5 — The repository's own rules, ADRs and stack guides win, then `modern-web-guidance`, then Vercel

The skill states this order on a conflict, and that a component the repository's library
holds is used over the native element a guide prescribes, checked against the guide's
requirements. It reads only the pinned copies and adds a guide by a kit pull request,
never by `npx` or a fetch. The repository knows its stack, which no stack-neutral guide
does.

### D6 — A pin moves once, in a kit pull request whose copies' diff is read in full

The release's `sync` then brings the new copies to each repository that enables the
module, in the pull request of kit ADR 0015. A guide is added the same way, alone. One
read and one review serve every repository, where each held its own pin before.

### D7 — The base repository enables `web-ui`, and drops its own copies of the two guides

Its ADR 42 loses the parts the module now holds, D4 and D5, by its own `writing-an-adr` on
the operator's word, and its D6 conflict order keeps the stack guides and cites this ADR
for the rest. Its platform UI rule names the module's skill for HTML, CSS, accessibility
and the review, and keeps its own copies, `sources.toml` and test for the stack guides.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Each repository keeps its own copies | two pins of the same text drift apart, and each bump is read twice | only one taking repository builds a frontend |
| Copies inside the skill, under `references/`, exempt from the wording check by a list | the kit's wording rule stops meaning every `.md` under `.claude/skills/`, and outside text reads as the kit's own | a client loads a skill's reference only from inside its folder |
| Copies rewrapped and reworded to pass the checks | no longer byte-identical, so a pin's diff against its source shows the kit's edits too | never |
| A path-scoped rule in place of the skill | a glob such as `**/*.svelte` fails `glob_problems` where the stack is absent, and `**/*.css` loads only when a stylesheet is read | a module's rule may name globs of which only one has to match |
| The stack guides in the kit too | one module per stack, each enabled by one repository, for no shared pin | a second repository takes the same stack |
| The whole `modern-web-guidance` corpus | 217 guides and 2.2 MB at `f86bda7`, more than anyone reads before a pin moves | a page needs a category the eight lack, which is then added alone |
| `modern-web-guidance` as its plugin or skill ships | it runs `npx -y modern-web-guidance@latest`, unpinned and unread | it ships an offline mode pinned by version, or its guides become a package under kit ADR 0009 |
| Copies under `docs/reference/` as in the base repository | a module would land beside a repository's own files, where `docs/agent-kit/` is the kit's already | never |

## Consequences

- **Good:** a repository that builds a frontend gains current browser, accessibility and
  review guidance by one `enable`, with no outside code run.
- **Good:** a pin is read and moved once for every repository, and a release carries it.
- **Good:** the copies stay byte-identical and diffable against their sources.
- **Bad:** about 116 kB of outside Markdown in the kit, which the kit itself never reads.
- **Bad:** a module gains a fourth place to land, and `agent_kit.py` a hash check for it.
- **Bad:** nothing moves a pin on its own; the copies go stale until a kit pull request.
- **Bad:** the base repository splits its guides between the module and its own copies,
  and its rule names both.

## Confirmation

- D1, D3: `agent-kit.toml`'s `[modules.web-ui]` table, and `agent_kit.py check` in the
  kit, which holds each copy to `sources.toml`.
- D4, D5: `modules/web-ui/`'s `building-a-web-page` skill and its evals.
- D6: `agent_kit.py sync`, which writes each enabled module's files at the new tag (kit
  ADR 0022, D3).
- D7: the base repository's ADR 42 and its platform UI rule.

## Follow-ups

Filed as sub-issues of issue 136 once this ADR is accepted:

1. `agent_kit.py` lets a module land reference copies in `docs/agent-kit/<module>/`, and
   the kit's check holds them to their `sources.toml` (D3).
2. The `web-ui` module ships the nine copies and their licences at their pins, with the
   `building-a-web-page` skill and its evals (D1, D4, D5, D6).
3. The base repository enables `web-ui`, deletes its copies of the two guides, and its
   ADR 42 and platform UI rule point at the module, on the operator's word (D7).
4. The React repository is offered `web-ui`, enabled on the operator's word (D1, D2).

## Sources

Read on 2026-12-27.

- Google Chrome,
  [modern-web-guidance](https://github.com/GoogleChrome/modern-web-guidance), `f86bda7`,
  v1.0.5, 2026-12-14, Apache-2.0.
- Vercel Labs,
  [web-interface-guidelines](https://github.com/vercel-labs/web-interface-guidelines),
  `434b7f9`, 2026-10-05, MIT.
- The base repository's ADR 41 and 42, `.claude/rules/platform-ui.md` and
  `docs/reference/ui/sources.toml`, at its `origin/main` 007db22.
- The React repository's `package.json` and `.claude/`, at its `origin/main` 602e073.
- `scripts/agent_kit.py` and `scripts/check_instructions.py`, at `origin/main` 4025464.
