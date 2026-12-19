# 18. An instruction file states each rule as a positive directive

- **Status:** Accepted
- **Date:** 2026-12-17
- **Issue:** #7

In the context of instruction files whose rules agents follow by reading alone, facing
some 85 lines that say "never", "no …" or "do not", 16 of them bold rules opening with a
prohibition, and one study in which Sonnet 5 followed "Never …" a quarter as often as
"Add …", we decided for rules that open with what to do, keep what they forbid as a
contrast after it, and are held by a check on their bold opening, and against keeping
the prohibitions, running a trial of our own first, and dropping the sentence of a rule a
mechanism holds, to achieve rules worded in the form agents were measured to follow best,
accepting one rewrite of the shipped files on evidence that rests on a single preprint.

## Context

- **Prescriptive wording was followed at least as often as prohibitive on every agent
  tested**: 78.0% against 70.7% on Opus 5, 71.6% against 17.3% on Sonnet 5, 6.7% against
  0.4% on gpt-oss-120b (Tsuchida et al., Table 3).
- **That study tested one policy, one text per style and ten repositories**, and its
  four texts differ in length as well as in wording (Tsuchida et al., *Threats to
  validity*).
- **Its prohibitive text was "Never add or modify …" with the policy as an exception**,
  so it negated the act the policy asked for rather than naming a separate one (Tsuchida
  et al., *Design*).
- **A "because" clause cost compliance on Sonnet 5, 71.6% to 49.4%, and none on Opus 5**,
  while it raised gpt-oss-120b from 6.7% to 20.4% (Tsuchida et al., Table 3).
- **Anthropic's guide says to tell Claude what to do instead of what not to do**, and to
  give the motivation behind an instruction, since Claude generalises from it (Prompting
  best practices).
- **Larger GPT-3 and InstructGPT models followed negated prompts worse, not better**,
  in an earlier study of the same question (Jang et al.).
- **File size, position and layout made no detectable difference to adherence**, in a
  factorial study that did not vary wording (McMillan).
- **Claude Code treats `CLAUDE.md` as context, not enforced configuration**, and names a
  hook for a hard block (Claude Code memory page).
- **ADR 0003, D3 already requires one direct, positive sentence for each ADR decision**,
  on the same study; the instruction files have no such rule.
- **Every one of the 16 bold prohibitions has a positive twin that keeps what it
  forbids**, read on 2026-12-16:

<details><summary>The 16 bold prohibitions and a positive twin of each</summary>

| File | Now | A positive twin |
|---|---|---|
| `AGENTS.md` | Never edit a file `agent-kit.lock` lists. | Change a file `agent-kit.lock` lists in the kit, never here. |
| `AGENTS.md` | Never merge a PR whose pipeline has not finished, and never bypass the ruleset. | Merge a PR only once its pipeline has finished green, and only through the ruleset. |
| `AGENTS.md` | Never let a test reach GitHub. | Keep every test off GitHub. |
| `AGENTS.md` | Never commit `.env` or a credential file. | Keep `.env` and every credential file untracked. |
| `CLAUDE.md` | Never write `Any` in our own code | Type every value concretely, never as `Any` |
| `docs/agent-kit/CLAUDE.md` | Never write a rule that only works when this client loads it | Write every rule for an agent that opens the files itself |
| `instruction-files.md` | No history. | State the rule as it stands, and cite its history by number. |
| `instruction-files.md` | No overview or restatement | Say only what nothing already loaded says |
| `testing.md` | Never let a test reach GitHub. | Keep every test off GitHub. |
| `pipeline.md` | Never skip a check, mark it `continue-on-error`, or make it conditional on the changed paths | Run every check on every pull request, and let each one fail it |
| `pipeline.md` | Never give it a list of its own | Let `.gitignore` alone say what stays untracked |
| `pipeline.md` | Never publishes anything. | Runs the checks and publishes nothing. |
| `pipeline.md` | Never add a check that grades commits already on `main`. | Grade only what the pull request changes. |
| `grooming-an-issue` | Never leave out *Done when* or *Original request*. | Keep *Done when* and *Original request* in every issue. |
| `rolling-out-a-release` | Never merge it. | Leave the merge to the operator. |
| `feature-lifecycle` | Never let CI be the first place the checks run. | Run the checks locally before CI runs them. |

</details>

## Decision

### D1 — A rule in an instruction file opens with what to do

The rule's first words are the act an agent performs: "Keep every test off GitHub", not
"Never let a test reach GitHub". The prescriptive form was followed at least as often as
the prohibitive on every agent measured, and four times as often on Sonnet 5.

### D2 — What a rule forbids follows its directive, as a contrast

A near miss the directive leaves open is named after it: "`runs-on: ubuntu-24.04`, never
a `-latest` label". A rule with no near miss worth naming states the directive alone. The
directive gives the target first, and the named near miss marks the boundary an agent
would otherwise guess at.

### D3 — A reason is one clause, and only for a case the directive does not name

The reason follows the directive, after a semicolon or a dash, or as its own sentence.
A reason left Opus 5 unchanged and cost Sonnet 5 a third of its compliance, so it earns
its place only where the model has to generalise from it.

### D4 — A rule a mechanism holds keeps one sentence, which names the mechanism

"Keep `.env` and every credential file untracked; `checks / secrets` fails the build on
one." The mechanism stops the act, and the sentence lets an agent take the right path
before a refusal costs it a turn.

### D5 — `check_instructions.py` fails a bold rule that opens with a prohibition

The check flags a bold span in instruction prose that opens with "Never", "No", "Do not"
or "Don't". The bold rules are the ones that must not be missed, and a script keeps their
form after the rewrite as the line ceilings keep their length.

## Rejected alternatives

| Option | Why not | Reopens if |
|---|---|---|
| Keep the prohibitions as they are | the prohibitive form was never followed more often than its prescriptive twin, and the rewrite is one pull request | a study finds a prohibitive rule followed more often than its prescriptive twin on a model the kit is used with |
| Run a trial of our own before deciding | it costs many agent sessions to measure a form that lost nowhere it was measured | the kit is used mainly with an agent no study has measured |
| Rewrite the trailing contrasts as well | the contrast names a boundary the directive leaves open, and no study tested a prohibition that follows a positive directive | a study finds a trailing "never Y" lowers compliance with the "X" before it |
| Strip every reason clause | it cost Opus 5 nothing, raised gpt-oss-120b, and Anthropic's guide recommends it | a study separating a reason's content from its length finds it hurts on Claude models |
| Drop the sentence of a rule a mechanism holds | the agent then meets the rule only as a refusal, a wasted turn each time | a client shows an agent every mechanism's rule before it acts |
| Flag every sentence that opens with a prohibition, bold or not | "No" also opens statements and literals, such as a `No reproduction:` line, and the noise would bury the finding | prohibitive plain sentences return after the rewrite |

## Consequences

- **Good:** rules read in the form agents were measured to follow best.
- **Good:** instruction files and ADRs share one wording rule, ADR 0003, D3 and D1 here.
- **Good:** the check keeps the bold rules positive after the rewrite.
- **Bad:** one rewrite of shipped files, which every repository that takes the kit takes
  with its next sync.
- **Bad:** a positive twin can run longer than its prohibition, against the line ceilings.
- **Bad:** the evidence is one four-page preprint that tested one policy.
- **Bad:** the check is one more style rule an agent meets as a red.

## Confirmation

- D1: `.claude/rules/instruction-files.md`.
- D2: `.claude/rules/instruction-files.md`.
- D3: `.claude/rules/instruction-files.md`.
- D4: `.claude/rules/instruction-files.md`.
- D5: `scripts/check_instructions.py`.

## Follow-ups

1. `.claude/rules/instruction-files.md` states D1 to D4, and its own bullets follow them
   (D1–D4).
2. The 16 bold prohibitions are rewritten to open with what to do, the trailing contrasts
   left as they are (D1, D2).
3. `check_instructions.py` fails a bold span in instruction prose that opens with a
   prohibition (D5).

## Sources

Read on 2026-12-16.

- Tsuchida, Fan, Shimari, Kula, Matsumoto, [Do Coding Agents Follow AGENTS.md? The Effect
  of Policy Wording on Instruction Compliance](https://arxiv.org/abs/2611.04367),
  2026-11-03.
- McMillan, [Instruction Adherence in Coding Agent Configuration Files: A Factorial Study
  of Four File-Structure Variables](https://arxiv.org/abs/2605.10039), 2026-05-11;
  abstract only.
- Anthropic, [Prompting best
  practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices),
  undated.
- Anthropic, [How Claude remembers your project](https://code.claude.com/docs/en/memory),
  undated.
- Jang, Ye, Seo, [Can Large Language Models Truly Understand Prompts? A Case Study with
  Negated Prompts](https://arxiv.org/abs/2209.12711), 2022-09-26; abstract only.
