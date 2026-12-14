from __future__ import annotations

import json
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Final

GH: Final = "gh"
FIELDS: Final = "number,state,parent,subIssuesSummary"
OPEN: Final = "OPEN"
MAX_DEPTH: Final = 10


class CloseError(RuntimeError):
    pass


def mapping(value: object, where: str) -> dict[str, object]:
    if not isinstance(value, dict):
        raise CloseError(f"{where} is {type(value).__name__}, expected an object")
    return {str(key): item for key, item in value.items()}


def whole(value: object, where: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise CloseError(f"{where} is {type(value).__name__}, expected an integer")
    return value


def text(value: object, where: str) -> str:
    if not isinstance(value, str):
        raise CloseError(f"{where} is {type(value).__name__}, expected a string")
    return value


@dataclass(frozen=True, slots=True)
class Issue:
    number: int
    open: bool
    parent: int | None
    children: int
    closed_children: int

    @property
    def finished(self) -> bool:
        return self.children > 0 and self.closed_children == self.children


def issue_from(payload: object) -> Issue:
    fields = mapping(payload, f"{GH} issue view")
    number = whole(fields.get("number"), "number")
    parent = fields.get("parent")
    summary = mapping(fields.get("subIssuesSummary"), f"#{number}.subIssuesSummary")
    return Issue(
        number=number,
        open=text(fields.get("state"), f"#{number}.state") == OPEN,
        parent=(
            None
            if parent is None
            else whole(mapping(parent, f"#{number}.parent").get("number"), f"#{number}.parent")
        ),
        children=whole(summary.get("total"), f"#{number}.subIssuesSummary.total"),
        closed_children=whole(summary.get("completed"), f"#{number}.subIssuesSummary.completed"),
    )


Reading = Callable[[int], object]
Closing = Callable[[int, str], None]


def close_upward(number: int, reading: Reading, closing: Closing) -> list[str]:
    child = issue_from(reading(number))
    report: list[str] = []
    for _ in range(MAX_DEPTH):
        if child.parent is None:
            report.append(f"#{child.number} has no parent")
            return report
        parent = issue_from(reading(child.parent))
        if not parent.open:
            report.append(f"#{parent.number} is already closed")
            return report
        if not parent.finished:
            report.append(
                f"#{parent.number} stays open: {parent.closed_children} of "
                f"{parent.children} sub-issues closed"
            )
            return report
        closing(
            parent.number,
            f"Closed: all {parent.children} of its sub-issues are closed, "
            f"the last being #{child.number}.",
        )
        report.append(f"closed #{parent.number}: all {parent.children} sub-issues closed")
        child = parent
    report.append(f"stopped after {MAX_DEPTH} levels")
    return report


def run_gh(arguments: list[str]) -> str:
    try:
        result = subprocess.run(
            [GH, *arguments], capture_output=True, text=True, timeout=60, check=False
        )
    except (OSError, subprocess.SubprocessError) as error:
        raise CloseError(f"{GH} could not run: {error}") from error
    if result.returncode != 0:
        raise CloseError(result.stderr.strip() or f"{GH} exited {result.returncode}")
    return result.stdout


def from_gh(number: int) -> object:
    output = run_gh(["issue", "view", str(number), "--json", FIELDS])
    try:
        payload: object = json.loads(output)
    except ValueError as error:
        raise CloseError(f"{GH} returned output that is not JSON: {error}") from error
    return payload


def close_with_gh(number: int, comment: str) -> None:
    run_gh(["issue", "close", str(number), "--comment", comment])


def main(argv: list[str], reading: Reading = from_gh, closing: Closing = close_with_gh) -> int:
    if len(argv) != 2 or not argv[1].isdigit():
        print(f"usage: {Path(argv[0]).name} <closed-issue-number>", file=sys.stderr)
        return 2
    try:
        report = close_upward(int(argv[1]), reading, closing)
    except CloseError as error:
        print(error, file=sys.stderr)
        return 2
    for line in report:
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
