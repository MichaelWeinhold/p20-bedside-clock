# 27. The kit ships UI design as its own module of pinned copies and a skill that keeps a DESIGN.md

- **Status:** Accepted
- **Date:** 2026-12-28
- **Issue:** #211

In the context of `web-ui`, which teaches an agent to build a correct page but not a
distinct one, and three repositories that render HTML with no design guidance at all,
facing pages that come out in the defaults every model reaches for, we decided for a
`ui-design` module of its own holding pinned copies of Anthropic's `frontend-design`,
seventeen of Impeccable's playbooks and Google's `DESIGN.md` format, a `designing-a-ui`
skill the kit writes over them that runs Impeccable's detector as advice, and one
`DESIGN.md` per repository, and against design guidance inside `web-ui`, Impeccable, Taste
Skill or UI/UX Pro Max as they install, and the detector as a gate, to achieve a plan
checked against the known tells before code and a direction that survives between
sessions, accepting about 184 kB of outside Markdown, Node where the module is enabled, a
fast-moving pin, an alpha format, and a judgement no check can fully make.

## Context

- **Kit ADR 0022 lists front-end design as a module of its own**, beside UI and Firebase.
- **`web-ui` holds correctness, not direction**, by kit ADR 0024, D1.
- **Three taking repositories render HTML**: a Svelte and a React frontend on Tailwind 4
  with shadcn, and four pages a Rust server renders. None holds a design rule or file.
- **Anthropic's `frontend-design` is one 9,390-byte `SKILL.md` that runs nothing**, last
  changed 2026-09-03. It names the current tells by value, such as a page near `#F4F1EA`.
- **Impeccable holds 44 playbooks at version 4.13.21**; its entry `SKILL.md` first runs a
  launcher that downloads its engine binary and calls `node`, `npx` and `curl`.
- **Impeccable took 2,193 commits in the 30 days to 2026-12-28**; `modern-web-guidance`
  changed on 3 of those days, and Vercel's guidelines on 1 day in the last 90.
- **23 of Impeccable's playbooks name no launcher command**; the seventeen taken name
  eleven: screenshots, a font fetch, its detector, a motion capture and state files.
- **Impeccable's detector is a Rust binary its npm package pins at 0.1.56 by checksum**,
  and a scan of local paths makes no network call; read in `cli/bin/cli.js` and `crates/`.
- **The operator accepts Node in a repository that enables `ui-design`**, on 2026-12-28.
- **Impeccable's `document` playbook writes `DESIGN.md` in Google's format**, and Google's
  Stitch reads the same file; the format's own `spec.md` marks itself `version: alpha`.
- **Taste Skill installs a `Stop` hook running `node`**, 117 MB; **UI/UX Pro Max is a
  search over CSV tables** whose top priorities `web-ui` already holds.

## Decision

### D1 — Design ships as the `ui-design` module, beside `web-ui`

A repository enables each on its own, by kit ADR 0022, D3. Taste ages with every model
generation and its sources change daily, where correctness changes a few times a month;
apart, each pin moves at its own pace and a repository bound to an outside brand takes
`web-ui` alone.

### D2 — The module pins three sources as copies in `docs/agent-kit/ui-design/`

| Source | Files | Commit |
|---|---|---|
| `anthropics/skills` | `skills/frontend-design/SKILL.md` and its `LICENSE.txt` | `719bc4d` |
| `pbakaus/impeccable` | `.claude/skills/impeccable/reference/` `craft-floor`, `critique-rubric`, `typeset`, `layout`, `colorize`, `animate`, `bolder`, `quieter`, `distill`, `clarify`, `polish`, `onboard`, `operate`, `mode-operate`, `mode-persuade`, `mode-read` and `document`, with `LICENSE` and `NOTICE.md` | `4216d6b` |
| `google-labs-code/design.md` | `docs/spec.md` and `LICENSE` | `326ec86` |

They are 23 files and 184,332 bytes, landing byte-identical by kit ADR 0024, D3 and D6.
Anthropic sets the direction for new work, Impeccable refines what exists, and the spec
gives the direction file one shape.

### D3 — The kit writes one skill, `designing-a-ui`, over the copies

Its description loads it before a page or component is designed, restyled or critiqued.
It names the copy to read per task, and runs none of a copy's launcher commands, hooks,
live mode or `/impeccable` hand-offs. A copy read as reference passes no wording check
and loads as nobody's instructions, where a copied skill would do both.

### D4 — Each repository keeps its design direction in one `DESIGN.md` at its root

It follows the pinned spec: tokens in YAML, then its sections in the spec's order, with
the audience and the surface's job under `## Overview`. The skill drafts it from the
repository's existing tokens by `document`, and the operator confirms it before it
merges. A direction written once holds across sessions, where a session alone forgets it.

### D5 — The skill plans before code, checks the plan against the tells, and looks at the result

It writes a token plan of palette, type, layout and one memorable element, revises any
part that matches a tell in `frontend-design` or `craft-floor`, builds, then looks at the
rendered page by whatever browser the session holds and critiques it by
`critique-rubric`. Without a browser it says the page was not seen. A tell is easier to
remove from a plan than from a page.

### D6 — The brief and the repository win, then correctness, then Anthropic, then Impeccable

The operator's brief and the repository's rules, ADRs and `DESIGN.md` come first, then
`building-a-web-page` where `web-ui` is enabled, then `frontend-design`, then Impeccable.
A tell the brief asks for stays, and accessibility is a floor no direction lowers.

### D7 — The skill is tested by evals against no skill, and by one brief judged by eye

At least three cases in `modules/ui-design/` run by `skill-creator` against the same
prompts without the skill, both pass rates in the pull request. The same pull request
shows one brief rendered with and without the skill, for the operator to judge. Graders
read a plan; whether a page looks generic is a judgement only a person makes.

### D8 — Each frontend repository enables `ui-design` and writes its `DESIGN.md` on the operator's word

The base repository first, then the React repository, each in its own issue there.

### D9 — The skill runs Impeccable's detector on the files it changed, and blocks nothing

Before the pull request it runs `npx --yes impeccable@<version> detect` on the changed UI
files, local paths only, with the version written in the skill and moved with D2's
Impeccable pin. It fixes each finding or names it as the brief's choice. A rule catches a
tell without the operator's eye, and a false positive stops no push.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Design guidance inside `web-ui` | one pin would carry a daily-moving source and a monthly one, and a repository bound to an outside brand could not take correctness alone | no repository enables one module without the other, and neither design source has moved in a year |
| Impeccable as it installs, by `npx impeccable install` | it downloads an engine binary and an npm installer the kit never reads, and writes into every harness's folder | it ships an offline install pinned by version that a lock can hold |
| Impeccable's 63-rule detector as a gate | a rule's verdict on taste is advice, and a false positive would block a push | the operator wants a mechanical gate on the tells, then as a `uv run npx` Tooling line by kit ADR 0026 |
| Taste Skill | its pages come from Node scripts and a `Stop` hook, 117 MB with its assets, built for marketing sites neither frontend is | a repository builds a marketing site |
| UI/UX Pro Max | a search over tables picks a style by product type, and its rules repeat `web-ui` | a repository needs a design system chosen with no direction at all |
| Anthropic's `frontend-design` alone | it guides new work and says little about refining an existing page, which both frontends are | Impeccable's playbooks go stale or come to need its launcher |
| Impeccable alone | its entry point needs the launcher, and Anthropic's list of tells tracks its own models | Anthropic withdraws or stops updating the skill |
| A copied skill loaded as a skill | it fails the wording check, and outside text reads as the kit's own (kit ADR 0024) | a client loads a skill's reference only from inside its folder |
| `PRODUCT.md` beside `DESIGN.md`, as Impeccable splits them | two files for one direction, where the spec's `## Overview` holds the audience | a tool the repositories use reads `PRODUCT.md` |
| Each repository writes its own design guidance | none has any, and each would pin the same sources | only one repository renders a UI |

## Consequences

- **Good:** a page starts from a plan checked against the tells, and a direction kept in a
  file both Impeccable and Stitch read outlives the session.
- **Good:** every copy is read and pinned, and the one program run is pinned by version.
- **Bad:** about 184 kB of outside Markdown, from a source that changes daily and drifts
  until a kit pull request moves its pin.
- **Bad:** the detector needs Node 18.19 or later, and runs a prebuilt binary the kit
  checks by checksum and reads only as source.
- **Bad:** the `DESIGN.md` format is alpha, and the skill skips ten launcher commands.
- **Bad:** the evals grade a plan, and a page's look still needs the operator's eye.

## Confirmation

- D1, D2: `[modules.ui-design]` in `agent-kit.toml`, and `agent_kit.py check` on its pins.
- D3, D5, D6, D9: `modules/ui-design/`'s `designing-a-ui` skill and its evals.
- D4, D8: each repository's `agent-kit.lock` and `DESIGN.md`.
- D7: the module's pull request, with both pass rates and the rendered pair.

## Follow-ups

Filed as sub-issues of issue 211:

1. The `ui-design` module ships the 23 copies at their pins, with the `designing-a-ui`
   skill, its evals and one rendered pair (D1–D3, D5–D7, D9).
2. The base repository enables `ui-design` and writes its `DESIGN.md` (D4, D8).
3. The React repository is offered `ui-design`, and writes its `DESIGN.md` (D4, D8).

## Sources

Read on 2026-12-28.

- Anthropic, [skills: `frontend-design`](https://github.com/anthropics/skills/tree/main/skills/frontend-design),
  `719bc4d`, last changed 2026-09-03, Apache-2.0.
- Paul Bakaus, [Impeccable](https://github.com/pbakaus/impeccable), `4216d6b`, version
  4.13.21, 2026-12-28, Apache-2.0.
- Google Labs, [DESIGN.md format](https://github.com/google-labs-code/design.md),
  `326ec86`, 2026-12-09, Apache-2.0.
- Leonxlnx, [Taste Skill](https://github.com/Leonxlnx/taste-skill), `033b4aa`,
  2026-12-25, MIT.
- Next Level Builder,
  [UI/UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill), `336a501`,
  2026-12-27, MIT.
- Comparisons: [Rams](https://www.rams.ai/guides/claude-design-skills),
  [Velox](https://veloxthemes.com/blog/impeccable-vs-taste-skill),
  [Paralect](https://www.paralect.com/skills/top-design-skills),
  [codexdesign](https://codexdesign.io/guides/anti-ai-slop-design-skills).
- The three taking repositories' `package.json`, `.claude/` and `docs/adr/`.
