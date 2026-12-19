#!/usr/bin/env python3
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path
from typing import Final

from git_commit_guard import VALUED_GLOBALS, git_output, segments, subcommand

UV: Final = "uv"
RUNNER: Final = Path("scripts") / "run_checks.py"
DELETING: Final = frozenset({"--delete", "-d"})
TIMEOUT: Final = 280


def push_directory(segment: list[str], cwd: str) -> str | None:
    found = subcommand(segment, Path(cwd))
    if found is None:
        return None
    name, arguments, _ = found
    if name != "push" or DELETING.intersection(arguments):
        return None
    directory = Path(cwd)
    index = 1
    while index < len(segment) - len(arguments) - 1:
        word = segment[index]
        if word == "-C" and index + 1 < len(segment):
            directory = directory / segment[index + 1]
        index += 2 if word in VALUED_GLOBALS else 1
    return str(directory)


def run_checks(root: Path) -> tuple[int, str]:
    try:
        result = subprocess.run(
            [UV, "run", "python", str(RUNNER), str(root)],
            cwd=root,
            capture_output=True,
            text=True,
            timeout=TIMEOUT,
            check=False,
        )
    except (OSError, subprocess.SubprocessError) as error:
        return 2, f"the checks could not run: {error}"
    return result.returncode, result.stderr.strip() or result.stdout.strip()


def problem(command: str, cwd: str) -> str | None:
    for segment in segments(command):
        directory = push_directory(segment, cwd)
        if directory is None:
            continue
        top = git_output(["rev-parse", "--show-toplevel"], directory)
        if not top or not (Path(top) / RUNNER).is_file():
            continue
        code, output = run_checks(Path(top))
        if code != 0:
            return (
                f"Refusing this push: the local checks in {top} did not pass. "
                f"Fix them and push again.\n{output}"
            )
    return None


def main() -> int:
    try:
        payload = json.load(sys.stdin)
    except ValueError:
        return 0
    if not isinstance(payload, dict) or payload.get("tool_name") != "Bash":
        return 0
    tool_input = payload.get("tool_input")
    command = tool_input.get("command") if isinstance(tool_input, dict) else None
    if not isinstance(command, str) or "push" not in command:
        return 0
    cwd = payload.get("cwd")
    found = problem(command, cwd if isinstance(cwd, str) else ".")
    if found is not None:
        print(found, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
