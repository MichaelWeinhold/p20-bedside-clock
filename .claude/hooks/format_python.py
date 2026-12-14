#!/usr/bin/env python3
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path
from typing import Final

UV: Final = "uv"
TOOLS: Final = frozenset({"Edit", "Write"})
PROJECT: Final = "pyproject.toml"
ENVIRONMENT: Final = ".venv"
TIMEOUT: Final = 30


def target_of(payload: dict[object, object]) -> Path | None:
    if payload.get("tool_name") not in TOOLS:
        return None
    tool_input = payload.get("tool_input")
    if not isinstance(tool_input, dict):
        return None
    value = tool_input.get("file_path")
    if not isinstance(value, str) or not value.endswith(".py"):
        return None
    cwd = payload.get("cwd")
    target = Path(cwd if isinstance(cwd, str) else ".", value)
    return target if target.is_file() else None


def project_of(target: Path) -> Path | None:
    for candidate in target.parents:
        if (candidate / PROJECT).is_file():
            return candidate if (candidate / ENVIRONMENT).is_dir() else None
    return None


def format_file(target: Path, root: Path) -> None:
    try:
        subprocess.run(
            [UV, "run", "--no-sync", "ruff", "format", "--quiet", str(target)],
            cwd=root,
            capture_output=True,
            timeout=TIMEOUT,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return


def main() -> int:
    try:
        payload = json.load(sys.stdin)
    except ValueError:
        return 0
    if not isinstance(payload, dict):
        return 0
    target = target_of(payload)
    if target is None:
        return 0
    root = project_of(target)
    if root is not None:
        format_file(target, root)
    return 0


if __name__ == "__main__":
    sys.exit(main())
