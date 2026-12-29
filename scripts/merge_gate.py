from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Final

from check_issue_umbrellas import AuditError, mapping, text, whole

GIT: Final = "git"
GH: Final = "gh"
UV: Final = "uv"
REMOTE: Final = "origin"
STATUS: Final = "local / merge-gate"
FIELDS: Final = "number,state,headRefOid,baseRefName,author,statusCheckRollup"
OPEN: Final = "OPEN"
DEPENDABOT: Final = "app/dependabot"
GREEN: Final = frozenset({"SUCCESS", "SKIPPED", "NEUTRAL"})
COMPLETED: Final = "COMPLETED"
TIMEOUT: Final = 1800
TAIL: Final = 40
GATES: Final = (
    ("scripts/check_pr_closes.py", True),
    ("scripts/check_dependencies.py", True),
    ("scripts/check_pr_bug_test.py", False),
)


class GateError(RuntimeError):
    pass


@dataclass(frozen=True, slots=True)
class Ran:
    code: int
    out: str
    err: str


Running = Callable[[Sequence[str], Path, str | None], Ran]


def run(arguments: Sequence[str], cwd: Path, stdin: str | None) -> Ran:
    try:
        result = subprocess.run(
            list(arguments),
            cwd=cwd,
            input=stdin,
            capture_output=True,
            text=True,
            timeout=TIMEOUT,
            check=False,
        )
    except (OSError, subprocess.SubprocessError) as error:
        return Ran(127, "", f"{arguments[0]} could not run: {error}")
    return Ran(result.returncode, result.stdout, result.stderr)


@dataclass(frozen=True, slots=True)
class Check:
    name: str
    green: bool


@dataclass(frozen=True, slots=True)
class PullRequest:
    number: int
    state: str
    head: str
    base: str
    dependabot: bool
    checks: tuple[Check, ...]


def check_from(payload: object, where: str) -> Check | None:
    fields = mapping(payload, where)
    kind = text(fields.get("__typename"), f"{where}.__typename")
    if kind == "CheckRun":
        name = text(fields.get("name"), f"{where}.name")
        status = text(fields.get("status"), f"{where}.status")
        conclusion = fields.get("conclusion")
        if conclusion is not None and not isinstance(conclusion, str):
            raise AuditError(
                f"{where}.conclusion is {type(conclusion).__name__}, expected a string or null"
            )
        return Check(name, status == COMPLETED and conclusion in GREEN)
    if kind == "StatusContext":
        name = text(fields.get("context"), f"{where}.context")
        if name == STATUS:
            return None
        return Check(name, text(fields.get("state"), f"{where}.state") in GREEN)
    raise AuditError(f"{where}.__typename is {kind!r}, expected CheckRun or StatusContext")


def pull_request_from(payload: object) -> PullRequest:
    fields = mapping(payload, f"{GH} pr view")
    author = mapping(fields.get("author"), "author")
    rollup = fields.get("statusCheckRollup")
    if not isinstance(rollup, list):
        raise AuditError(f"statusCheckRollup is {type(rollup).__name__}, expected a list")
    checks = tuple(
        found
        for position, item in enumerate(rollup)
        if (found := check_from(item, f"statusCheckRollup[{position}]")) is not None
    )
    return PullRequest(
        number=whole(fields.get("number"), "number"),
        state=text(fields.get("state"), "state"),
        head=text(fields.get("headRefOid"), "headRefOid"),
        base=text(fields.get("baseRefName"), "baseRefName"),
        dependabot=text(author.get("login"), "author.login") == DEPENDABOT,
        checks=checks,
    )


def ci_problems(pull: PullRequest) -> list[str]:
    if not pull.dependabot:
        return []
    if not pull.checks:
        return [f"PR #{pull.number} is Dependabot's, and no CI check has reported on its head"]
    waiting = sorted(check.name for check in pull.checks if not check.green)
    if waiting:
        return [
            f"PR #{pull.number} is Dependabot's, and its CI is not green at the head: "
            f"{', '.join(waiting)}. → kit ADR 0021, D4."
        ]
    return []


def tail(output: str) -> str:
    return "\n".join(output.rstrip().splitlines()[-TAIL:])


def must(running: Running, arguments: Sequence[str], cwd: Path, stdin: str | None = None) -> str:
    ran = running(arguments, cwd, stdin)
    if ran.code != 0:
        raise GateError(f"{' '.join(arguments)} exited {ran.code}: {tail(ran.err or ran.out)}")
    return ran.out


def read_pull(running: Running, root: Path, number: int) -> PullRequest:
    out = must(running, [GH, "pr", "view", str(number), "--json", FIELDS], root)
    try:
        parsed: object = json.loads(out)
    except json.JSONDecodeError as error:
        raise GateError(f"{GH} returned output that is not JSON: {error}") from error
    try:
        return pull_request_from(parsed)
    except AuditError as error:
        raise GateError(str(error)) from error


def fetch(running: Running, root: Path, pull: PullRequest) -> None:
    must(
        running,
        [
            GIT,
            "fetch",
            "--quiet",
            REMOTE,
            f"+refs/heads/{pull.base}:refs/remotes/{REMOTE}/{pull.base}",
            f"refs/pull/{pull.number}/head",
        ],
        root,
    )
    if running([GIT, "cat-file", "-e", f"{pull.head}^{{commit}}"], root, None).code != 0:
        raise GateError(
            f"PR #{pull.number}'s head {pull.head} was not fetched; it moved while the gate "
            "read it, so run the gate again"
        )


def up_to_date(running: Running, root: Path, pull: PullRequest) -> list[str]:
    base = f"{REMOTE}/{pull.base}"
    ran = running([GIT, "merge-base", "--is-ancestor", base, pull.head], root, None)
    if ran.code == 0:
        return []
    if ran.code == 1:
        return [
            f"PR #{pull.number}'s head {pull.head} does not contain {base}; rebase it onto "
            f"{base} and push"
        ]
    raise GateError(f"{GIT} merge-base exited {ran.code}: {tail(ran.err)}")


def secrets(running: Running, tree: Path) -> list[str]:
    tracked = must(running, [GIT, "ls-files", "-z"], tree)
    ran = running([GIT, "check-ignore", "--no-index", "-z", "--stdin"], tree, tracked)
    if ran.code == 1:
        return []
    if ran.code == 0:
        named = ", ".join(sorted(name for name in ran.out.split("\0") if name))
        return [f"{named} tracked in git, and .gitignore says they must not be"]
    raise GateError(f"{GIT} check-ignore exited {ran.code}: {tail(ran.err)}")


def step(running: Running, tree: Path, arguments: Sequence[str]) -> list[str]:
    command = " ".join(arguments)
    ran = running(arguments, tree, None)
    if ran.code == 0:
        print(f"passed: {command}")
        return []
    if ran.code == 1:
        return [f"failed: {command}\n{tail(ran.err + ran.out)}"]
    raise GateError(f"{command} could not run (exit {ran.code})\n{tail(ran.err + ran.out)}")


def checks(running: Running, tree: Path, number: int) -> list[str]:
    found = step(running, tree, [UV, "run", "python", "scripts/run_checks.py", "."])
    found += secrets(running, tree)
    for script, takes_root in GATES:
        arguments = [UV, "run", "python", script, str(number)]
        found += step(running, tree, [*arguments, "."] if takes_root else arguments)
    return found


def gate(running: Running, root: Path, number: int) -> list[str]:
    pull = read_pull(running, root, number)
    if pull.state != OPEN:
        return [f"PR #{number} is {pull.state.lower()}, and the gate runs only on an open one"]
    found = ci_problems(pull)
    fetch(running, root, pull)
    found += up_to_date(running, root, pull)
    if found:
        return found
    parent = Path(tempfile.mkdtemp(prefix="merge-gate-"))
    tree = parent / "tree"
    try:
        must(running, [GIT, "worktree", "add", "--quiet", "--detach", str(tree), pull.head], root)
        found = checks(running, tree, number)
    finally:
        running([GIT, "worktree", "remove", "--force", str(tree)], root, None)
        shutil.rmtree(parent, ignore_errors=True)
        running([GIT, "worktree", "prune"], root, None)
    if found:
        return found
    must(
        running,
        [
            GH,
            "api",
            "--silent",
            f"repos/{{owner}}/{{repo}}/statuses/{pull.head}",
            "-f",
            "state=success",
            "-f",
            f"context={STATUS}",
            "-f",
            "description=the local merge gate passed on a clean worktree of this commit",
        ],
        root,
    )
    print(f"posted {STATUS} on {pull.head}")
    return []


def main(argv: list[str], running: Running = run) -> int:
    if len(argv) < 2 or not argv[1].isdigit():
        print(f"usage: {Path(argv[0]).name} <pr-number> [repository-root]", file=sys.stderr)
        return 2
    root = Path(argv[2]).resolve() if len(argv) > 2 else Path.cwd()
    try:
        found = gate(running, root, int(argv[1]))
    except GateError as error:
        print(error, file=sys.stderr)
        return 2
    for problem in found:
        print(problem, file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
