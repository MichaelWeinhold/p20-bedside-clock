# GitHub — the record

## 2026-11-11 — repository created

Created with `gh repo create MichaelWeinhold/p20-alarm-os --public --license mit
--add-readme`, so that the first commit on `main` was made on the server, not by a local
commit the commit guard would refuse.

The security read-back after enabling:

```
{"dependabot_security_updates":{"status":"disabled"},"secret_scanning":{"status":"enabled"},
 "secret_scanning_non_provider_patterns":{"status":"disabled"},
 "secret_scanning_push_protection":{"status":"enabled"},
 "secret_scanning_validity_checks":{"status":"disabled"}}
```

`dependabot_security_updates` read `disabled` in that response because it was switched on by
the `automated-security-fixes` call that followed, which returned success; a read-back
afterwards printed `{"status":"enabled"}`.

## 2026-11-11 — `production` and the rulesets

After PR 2 merged with all five checks green, `production` was created from `main` at
`323e42f`, and both rulesets were created with a POST each. They returned ids `27054316`
(`main`) and `27054317` (`production`). The read-back:

```
main: enforcement=active bypass=0 rules=deletion,non_fast_forward,pull_request,required_status_checks,required_linear_history merge=squash/rebase checks=checks / check, checks / secrets, checks / image, closing-references, dependencies
production: enforcement=active bypass=0 rules=deletion,non_fast_forward,pull_request,required_status_checks merge=merge checks=checks / check, checks / secrets, checks / image, closing-references, dependencies
```

A probe commit pushed straight to `main` was refused:

```
remote: error: GH013: Repository rule violations found for refs/heads/main.
 ! [remote rejected] main -> main (push declined due to repository rule violations)
```

## 2026-11-27 — the social preview, for issue 162

The operator uploaded `docs/images/social-preview.png` at `82f5454`, 1280×640, sha256
`b3eba37c26a1264aea58bb05b7ab6616cb7d2169a5c192a9e1def272f271fdfc`, on the settings page.
Before it, `usesCustomOpenGraphImage` read `false`. The read-back at 16:26:50 UTC:

```
{"usesCustomOpenGraphImage":true,"openGraphImageUrl":"https://repository-images.githubusercontent.com/1454308208/b5e7962f-314b-4752-be1e-32650e987dd1"}
```

## 2026-12-14 — the kit's gate names, for issue 189

PR 190 takes agent-kit v0.2.0, which replaces `pr-closes.yml` and `pr-dependencies.yml` with
the kit's callers. Both rulesets were PUT by the kit's `docs/manual-steps/ruleset.md`, from
`required-checks` in `[tool.agent-kit]`. The read-back, the same on `27054316` and
`27054317`:

```
checks / check
checks / secrets
checks / image
kit / closing-references
kit / dependencies
kit / bug-test
```

`gh pr checks 190` then listed all six as `pass`, none `expected`, and the PR read
`mergeStateStatus: CLEAN`.
