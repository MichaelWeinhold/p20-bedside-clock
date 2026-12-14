from __future__ import annotations

import shlex
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Final

from check_instructions import tooling_commands

UV: Final = "uv"
TAIL: Final = 40

Running = Callable[[list[str], Path], tuple[int, str]]


def run_uv(arguments: list[str], root: Path) -> tuple[int, str]:
    try:
        result = subprocess.run(
            [UV, *arguments[1:]],
            cwd=root,
            capture_output=True,
            text=True,
            timeout=600,
            check=False,
        )
    except (OSError, subprocess.SubprocessError) as error:
        return 127, f"{UV} could not run: {error}"
    return result.returncode, result.stdout + result.stderr


def tail(output: str) -> str:
    return "\n".join(output.rstrip().splitlines()[-TAIL:])


def main(argv: list[str], running: Running = run_uv) -> int:
    root = Path(argv[1]).resolve() if len(argv) > 1 else Path.cwd()
    commands, absent = tooling_commands(root)
    if absent is not None:
        print(absent, file=sys.stderr)
        return 2
    parsed: list[tuple[str, list[str]]] = []
    for command in commands:
        try:
            words = shlex.split(command)
        except ValueError as error:
            print(f"cannot read {command!r}: {error}", file=sys.stderr)
            return 2
        if not words or words[0] != UV:
            print(f"refusing {command!r}: a check runs {UV} and nothing else", file=sys.stderr)
            return 2
        parsed.append((command, words))
    for command, words in parsed:
        code, output = running(words, root)
        if code != 0:
            print(f"failed: {command} (exit {code})\n{tail(output)}", file=sys.stderr)
            return 1
        print(f"passed: {command}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
