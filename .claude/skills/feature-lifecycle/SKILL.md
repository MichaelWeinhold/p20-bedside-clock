---
name: feature-lifecycle
description: The Definition of Done for this repository — issue, feature branch, the local checks, single-line prefixed commit, PR, green pipeline, squash merge. Use before starting any feature, fix or chore, before every commit, and before reporting any work finished.
---

# Working a change from issue to merge

A change is **done** only when every step below has happened, **in this order**. Until
then, never report it as finished.

Keep this checklist in the session and tick each line as it happens:

```text
- [ ] 1. Issue claimed, groomed, reported back
- [ ] 2. Own worktree and branch, cut from origin/main, verified before the first edit
- [ ] 3. Local checks green; on a bug, the red test came first
- [ ] 4. One-line prefixed commit, pushed
- [ ] 5. PR open, closing references read back
- [ ] 6. Pipeline or local merge gate finished green, handed to the operator
- [ ] 7. Merged at the green commit on the operator's word, umbrella audit run, /clear asked for
```

Read a reference file when its case applies, and only then:

| The case | Read |
|---|---|
| the issue carries `bug` | `references/bug-reproduction.md` |
| the issue is a research issue, or its ADR's pull request is being opened | `references/research-issue.md` |
## 1. There is an issue, and it has been groomed

- An issue number was handed over → groom it with the `grooming-an-issue` skill, report
  the grooming back, then follow it.
- A description was handed over → open the issue first with `gh issue create`, in the
  shape `grooming-an-issue` gives, with the description verbatim as the original
  request; report it back, then follow it. A description of something behaving wrongly
  opens as `gh issue create --label bug`, titled `fix:`, because step 3 reads that label.

**Claim the number before grooming it**, with the session name `ListAgents` prints:
`uv run python scripts/next_issue.py --claim <n> --by <name>`. Exit 1 names the holder:
stop and tell the operator. → kit ADR 0007, D2.

Cut no branch before the issue exists and reads correctly.

## 2. It is in its own worktree, on its own branch cut from `origin/main`

**Work every issue in a worktree of its own, whoever else is here**, and never in the
shared checkout, which stays on `main`. → kit ADR 0007, D1.

In Claude Code, `EnterWorktree`, or `claude --worktree <shortname>` at launch; its branch
comes off `origin/main`. **Rename that branch before the first commit**, since the client
names it `worktree-<shortname>`:

```bash
git branch -m <type>/<shortname>
```

Another agent:

```bash
git fetch origin
git worktree add .claude/worktrees/<shortname> -b <type>/<shortname> origin/main
cd .claude/worktrees/<shortname>
```

The branch's type is the issue title's type — `feat/<shortname>`, `fix/<shortname>`,
`docs/<shortname>` and so on — and a `research` issue's is `docs/`. Run `uv sync` in the
worktree before the checks.

**Verify the branch before the first edit** with `git branch --show-current`. The commit
guard refuses a wrong branch but cannot move work already made there.
`.claude/hooks/edit_guard.py` refuses an edit on such a branch; rename it and edit again.

## 3. All the checks pass locally, with no errors

Run the `## Tooling` block in `CLAUDE.md`, not a copy:

```bash
uv run python scripts/run_checks.py .
```

**Run the checks locally before CI runs them.** `.claude/hooks/pre_push_checks.py`
runs the same command before every `git push` and refuses the push when it fails: fix the
check, never the hook.

**On an issue labelled `bug`, a failing test comes before the fix**, by
`references/bug-reproduction.md`. The required `bug-test` check fails a PR that closes a
`bug` issue and changes no test file, unless its body has a line
`No reproduction: <why>`. What counts as a test file is the `pr-bug-test.yml` row in
`.claude/rules/pipeline.md`.

## 4. It is committed

Commit as soon as a **meaningful partial implementation** stands — not once at the end.

- **One line.** No description, no body, no second `-m`.
- **Conventional Commits, with the issue number as the scope**: `<type>(#<n>): …`, the
  branch's type, lowercase, and `!` before the colon on a breaking change. Example:
  `fix(#12): refuse a commit on a branch this session did not switch to`.
- Only an incidental one-off — a typo, a formatting fix — may be a plain one-liner with
  no prefix.
- **The author is the human.** No `Co-Authored-By: Claude`, no "generated with" footer, no
  `Claude-Session:` line, no session link.

A refusal from the commit hook prints its reason: **fix the message, never work around
the hook.**

Push after each commit:

```bash
git push -u origin <branch>
```

## 5. A PR is open

**Fill `.github/pull_request_template.md`; never write a body from scratch.** Copy it to
the scratchpad, fill the copy by `grooming-an-issue`'s rules for a body and these, then
pass it:

```bash
cp .github/pull_request_template.md <scratchpad>/pr-<n>.md
gh pr create --title "<the commit's subject>" --body-file <scratchpad>/pr-<n>.md
```

- **Link the issue; never restate it.** The summary carries only the why the diff needs.
- *Verified* names the command run and its result, never "tests pass" alone.
- *Review focus* says where a second look pays off and what feedback is wanted.
- Add a section only where a gate asks for one: `## Dependency: <name>`, or a
  `No reproduction: <why>` line.

**The only issue a pull request may close is its own** — the number in the branch's
commit prefix. Write `Part of #<n>` when the merge advances an issue without finishing
it. The PR description carries no attribution footer.

**Write every other number so GitHub cannot read it as a directive.** GitHub closes the
issue after `close`, `closes`, `closed`, `fix`, `fixes`, `fixed`, `resolve`, `resolves` or
`resolved`, with or without a colon, anywhere in the body and whatever the sentence
means. Write `issue 62`, or move the number away from the keyword.

Then read back what GitHub derived:

```bash
gh pr view <n> --json closingIssuesReferences
```

`pr-closes.yml` asserts this on every PR, and the ruleset requires its
`closing-references` check; still read the references back. → kit ADR 0001, D5.

## 6. The pipeline, or the local merge gate, has finished green

**Under `main-gate = "local"` in `[tool.agent-kit]`, run the merge gate in place of
watching the pipeline** on a pull request into `main`; Dependabot's included, whose
pipeline the gate reads. → kit ADR 0021, D2.

```bash
uv run python scripts/merge_gate.py <n>
```

Exit 0 means it posted `local / merge-gate` on the head it names. On exit 1, fix what it
printed, commit, push and run it again. **Run it again after any push or edit of the
body**, since it reads neither later.

Under `"ci"`, the default, note the commit the pipeline runs on, then wait for it:

```bash
gh pr view <n> --json headRefOid --jq .headRefOid
gh pr checks <n> --watch
```

A pipeline still running is not done. On failure:

```bash
gh run view <id> --log
```

Fix, commit, push, and wait again until green. If the branch is behind, rebase onto
`origin/main` — never a worktree's local `main`, which nothing here updates:

```bash
git fetch origin && git rebase origin/main && git push --force-with-lease
```

**Once green, hand the PR to the operator**: its number, the green commit, and what to
look at. Report it as ready for their look, never as finished. → kit ADR 0001, D8.

## 7. It is merged

**Merge only on the operator's word**, or on green by itself when this issue's *Original
request* records their waiver of the look. A waiver in an instruction file, on another
issue or in memory holds for nothing; a waiver said in the session goes into *Original
request*, dated, before it counts. A push after their word is a new head: back to step 6.

**Keep the operator's word through a rebase that leaves the PR's own lines as they
were**, in the session that heard it. → kit ADR 0001, D9. When the branch is behind,
note the id of its own lines, rebase and push as in step 6, and note the id again:

```bash
git diff -U0 origin/main...HEAD | git patch-id --stable
```

An equal id — a clean rebase, or a conflict resolved by keeping both sides — keeps the
word: wait for the new head to go green and merge it, rebasing again as often as `main`
moves. A different id, or a new commit of the PR's own, ends the word: hand the PR back
as in step 6, saying what changed.

**Leave the worktree, then merge from the main checkout** the commit step 6 watched go
green, and no other:

1. `ExitWorktree` with **`keep`**; another agent changes to the main checkout.
2. From the main checkout:

   ```bash
   gh pr merge <n> --squash --delete-branch --match-head-commit <sha>
   ```

   It merges, deletes both branches and removes the worktree.
3. `rmdir .claude/worktrees` when it is left empty.
4. `git pull --ff-only`.

Only once step 6 is green. A refusal means the branch moved after the pipeline ran: go
back to step 6. → `AGENTS.md`, *How work happens here*.

Merging from inside the worktree prints `skipping local delete`, and removing it then
needs `discard_changes: true` or `--force` — correct, since the content is in the squash
commit.

**If the issue has a parent, leave the parent to the pipeline.**
`close-finished-parent.yml` closes it once its last sub-issue closes; never close it by
hand. Run `uv run python scripts/check_issue_umbrellas.py` after the merge, and answer a
finding by `references/research-issue.md`, *The audit*.

Only now is the change done, and only now is it reported as finished.

**Once the merge is reported, ask the operator for `/clear` before starting another
issue.** → kit ADR 0007, D3.
