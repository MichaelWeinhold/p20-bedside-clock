#!/usr/bin/env python3
from __future__ import annotations

import json
import sys
from pathlib import Path

from git_commit_guard import CONFORMING, PROTECTED, RENAME, git_output

TOOLS = frozenset({"Edit", "Write", "NotebookEdit"})
PATH_KEYS = ("file_path", "notebook_path")


def target_of(tool_input: object, cwd: str) -> Path | None:
    if not isinstance(tool_input, dict):
        return None
    for key in PATH_KEYS:
        value = tool_input.get(key)
        if isinstance(value, str) and value:
            return Path(cwd, value)
    return None


def nearest_directory(path: Path) -> Path | None:
    for candidate in path.parents:
        if candidate.is_dir():
            return candidate
    return None


def common_dir(directory: str) -> str | None:
    return git_output(["rev-parse", "--path-format=absolute", "--git-common-dir"], directory)


def problem(target: Path, cwd: str) -> str | None:
    directory = nearest_directory(target)
    if directory is None:
        return None
    own = common_dir(str(directory))
    if own is None or own != common_dir(cwd):
        return None
    branch = git_output(["branch", "--show-current"], str(directory))
    if not branch:
        return None
    if branch in PROTECTED:
        return (
            f"Refusing to edit {target}: its checkout is on {branch}. Every change goes on a "
            "feature branch in a worktree — EnterWorktree, then git branch -m <type>/<shortname>."
        )
    if CONFORMING.fullmatch(branch) is None:
        return (
            f"Refusing to edit {target}: {branch} is not a feature branch. Rename it with "
            f"{RENAME} — before the first edit."
        )
    return None


def main() -> int:
    try:
        payload = json.load(sys.stdin)
    except ValueError:
        return 0
    if not isinstance(payload, dict) or payload.get("tool_name") not in TOOLS:
        return 0
    cwd = payload.get("cwd")
    directory = cwd if isinstance(cwd, str) else "."
    target = target_of(payload.get("tool_input"), directory)
    if target is None:
        return 0
    found = problem(target, directory)
    if found is not None:
        print(found, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
