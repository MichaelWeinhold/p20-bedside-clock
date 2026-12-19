from __future__ import annotations

import json
import re
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Final

GH: Final = "gh"
PR_FIELDS: Final = "number,body,files,closingIssuesReferences"
ISSUE_FIELDS: Final = "number,labels"
BUG: Final = "bug"
TEST_DIRECTORIES: Final = ("tests", "test", "__tests__")
TEST_NAMES: Final = ("test_*.py", "*_test.*", "*.test.*", "*.spec.*")
TEST_NAME: Final = re.compile(r"^(?:test_.+\.py|.+_test\.[^./]+|.+\.(?:test|spec)\.[^./]+)$")
ESCAPE: Final = re.compile(r"^No reproduction:[ \t]*\S", re.MULTILINE)


class GateError(RuntimeError):
    pass


def mapping(value: object, where: str) -> dict[str, object]:
    if not isinstance(value, dict):
        raise GateError(f"{where} is {type(value).__name__}, expected an object")
    return {str(key): item for key, item in value.items()}


def sequence(value: object, where: str) -> list[object]:
    if not isinstance(value, list):
        raise GateError(f"{where} is {type(value).__name__}, expected a list")
    return list(value)


def whole(value: object, where: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise GateError(f"{where} is {type(value).__name__}, expected an integer")
    return value


def text(value: object, where: str) -> str:
    if not isinstance(value, str):
        raise GateError(f"{where} is {type(value).__name__}, expected a string")
    return value


def is_a_test(path: str) -> bool:
    *directories, name = path.split("/")
    return any(part in TEST_DIRECTORIES for part in directories) or (
        TEST_NAME.match(name) is not None
    )


@dataclass(frozen=True, slots=True)
class PullRequest:
    number: int
    body: str
    paths: tuple[str, ...]
    closes: tuple[str, ...]

    @property
    def changes_a_test(self) -> bool:
        return any(is_a_test(path) for path in self.paths)

    @property
    def waives_reproduction(self) -> bool:
        return ESCAPE.search(self.body) is not None


def pull_request_from(payload: object) -> PullRequest:
    fields = mapping(payload, f"{GH} pr view")
    number = whole(fields.get("number"), "number")
    body = fields.get("body")
    files = sequence(fields.get("files"), f"PR #{number}.files")
    closes = sequence(fields.get("closingIssuesReferences"), f"PR #{number}.closing")
    return PullRequest(
        number=number,
        body="" if body is None else text(body, f"PR #{number}.body"),
        paths=tuple(
            text(mapping(item, "file").get("path"), f"PR #{number}.files.path") for item in files
        ),
        closes=tuple(
            text(mapping(item, "closing issue").get("url"), f"PR #{number}.closing.url")
            for item in closes
        ),
    )


def labels_from(payload: object, where: str) -> tuple[int, frozenset[str]]:
    fields = mapping(payload, where)
    number = whole(fields.get("number"), f"{where}.number")
    labels = sequence(fields.get("labels"), f"#{number}.labels")
    return number, frozenset(
        text(mapping(label, "label").get("name"), f"#{number}.labels.name") for label in labels
    )


Reading = Callable[[list[str]], object]


def verdict(pull: PullRequest, bugs: list[int]) -> str | None:
    if not bugs or pull.changes_a_test or pull.waives_reproduction:
        return None
    listed = ", ".join(f"#{number}" for number in bugs)
    return (
        f"PR #{pull.number} fixes {BUG} {listed} and changes no test file: none is under "
        f"{', '.join(f'{name}/' for name in TEST_DIRECTORIES)} or named "
        f"{', '.join(TEST_NAMES)}. Add the test that reproduced the bug, or, when no test "
        "can, a line in the PR body reading 'No reproduction: <why>'."
    )


def check(number: int, reading: Reading) -> tuple[str, str | None]:
    pull = pull_request_from(reading(["pr", "view", str(number), "--json", PR_FIELDS]))
    bugs: list[int] = []
    for url in pull.closes:
        issue, labels = labels_from(reading(["issue", "view", url, "--json", ISSUE_FIELDS]), url)
        if BUG in labels:
            bugs.append(issue)
    summary = (
        f"PR #{pull.number} closes {len(pull.closes)} issue(s), {len(bugs)} labelled {BUG}; "
        f"changes a test: {'yes' if pull.changes_a_test else 'no'}; "
        f"waives reproduction: {'yes' if pull.waives_reproduction else 'no'}"
    )
    return summary, verdict(pull, bugs)


def from_gh(arguments: list[str]) -> object:
    try:
        result = subprocess.run(
            [GH, *arguments], capture_output=True, text=True, timeout=60, check=False
        )
    except (OSError, subprocess.SubprocessError) as error:
        raise GateError(f"{GH} could not run: {error}") from error
    if result.returncode != 0:
        raise GateError(result.stderr.strip() or f"{GH} exited {result.returncode}")
    try:
        payload: object = json.loads(result.stdout)
    except ValueError as error:
        raise GateError(f"{GH} returned output that is not JSON: {error}") from error
    return payload


def main(argv: list[str], reading: Reading = from_gh) -> int:
    if len(argv) != 2 or not argv[1].isdigit():
        print(f"usage: {Path(argv[0]).name} <pr-number>", file=sys.stderr)
        return 2
    try:
        summary, problem = check(int(argv[1]), reading)
    except GateError as error:
        print(error, file=sys.stderr)
        return 2
    print(summary)
    if problem is not None:
        print(problem, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
