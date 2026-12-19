#!/usr/bin/env python3
from __future__ import annotations

import json
import re
import shlex
import subprocess
import sys
import time
from pathlib import Path

SEPARATORS = frozenset({"&&", "||", ";", "|", "\n"})
VALUED_GLOBALS = frozenset(
    {"-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path", "--super-prefix"}
)
PROTECTED = frozenset({"main", "production"})
TYPES = (
    "build",
    "chore",
    "ci",
    "docs",
    "feat",
    "fix",
    "perf",
    "refactor",
    "revert",
    "style",
    "test",
)
CONFORMING = re.compile(rf"(?:{'|'.join(TYPES)})/[A-Za-z0-9][A-Za-z0-9._-]*")
GIT = frozenset({"git", "git.exe"})
SWITCHES = frozenset({"checkout", "switch"})
NEW_BRANCH = frozenset({"-b", "-B", "-c", "-C"})
CD = "cd"
CD_OPTIONS = frozenset({"-L", "-P", "-e", "-@", "--"})
EXPANDED = re.compile(r"[$`*?\[{]")

INTENT_DIRECTORY = "branch-intent"
INTENT_MAX_AGE = 14 * 24 * 60 * 60
SESSION = re.compile(r"[A-Za-z0-9._-]{1,128}")
RELEVANT = re.compile(r"commit|checkout|switch")

PREFIXED = re.compile(rf"^(?:{'|'.join(TYPES)})\(#\d+\)!?: \S")
CLAIMS_PREFIX = re.compile(r"^[A-Za-z]+\s*[(!:]")
MESSAGE_FLAG = re.compile(r"^-[A-Za-z]*m(.*)$")

FORBIDDEN = (
    ("co-authored-by", "a Co-Authored-By trailer"),
    ("generated with", 'a "generated with" footer'),
    ("claude-session", "a session trailer"),
    ("claude.ai/", "a session link"),
)

USAGE = (
    "<type>(#n): … on one line, the type lowercase and one of "
    f"{', '.join(TYPES)}, with ! before the colon for a breaking change, "
    "or a plain one-liner with no prefix for an incidental commit. "
    "See the Definition of Done."
)
RENAME = (
    "git branch -m <type>/<shortname>, the type the commit's — feat/ for a capability, "
    "fix/ for a bug, docs/ for prose, chore/ for the rest"
)


def segments(command: str) -> list[list[str]]:
    lexer = shlex.shlex(command, posix=True, punctuation_chars=True)
    lexer.whitespace_split = True
    lexer.commenters = ""
    try:
        words = list(lexer)
    except ValueError:
        return []
    found: list[list[str]] = []
    current: list[str] = []
    for word in words:
        if word in SEPARATORS:
            found.append(current)
            current = []
        else:
            current.append(word)
    found.append(current)
    return [segment for segment in found if segment]


def resolved(word: str, base: Path | None) -> Path | None:
    if word == "-" or EXPANDED.search(word) is not None:
        return None
    target = Path(word).expanduser()
    if not target.is_absolute():
        if base is None:
            return None
        target = base / target
    return target if target.is_dir() else None


def changed(arguments: list[str], base: Path | None) -> Path | None:
    index = 0
    while index < len(arguments) and arguments[index] in CD_OPTIONS:
        index += 1
    rest = arguments[index:]
    if not rest:
        return Path.home()
    if len(rest) > 1:
        return None
    return resolved(rest[0], base)


def located(command: str, cwd: str) -> list[tuple[list[str], Path | None]]:
    directory: Path | None = Path(cwd)
    found: list[tuple[list[str], Path | None]] = []
    for segment in segments(command):
        if segment[0] == CD:
            directory = changed(segment[1:], directory)
            continue
        found.append((segment, directory))
    return found


def subcommand(segment: list[str], base: Path | None) -> tuple[str, list[str], Path | None] | None:
    if not segment or Path(segment[0]).name not in GIT:
        return None
    directory = base
    index = 1
    while index < len(segment):
        word = segment[index]
        if word in VALUED_GLOBALS:
            if word == "-C" and index + 1 < len(segment):
                directory = resolved(segment[index + 1], directory)
            index += 2
            continue
        if word.startswith("-"):
            index += 1
            continue
        return word, segment[index + 1 :], directory
    return None


def switch_target(name: str, arguments: list[str], cwd: str) -> str | None:
    if name not in SWITCHES or "--" in arguments:
        return None
    index = 0
    while index < len(arguments):
        word = arguments[index]
        if word in NEW_BRANCH:
            return arguments[index + 1] if index + 1 < len(arguments) else None
        if word.startswith("-"):
            index += 1
            continue
        return word if branch_exists(word, cwd) else None
    return None


def messages(arguments: list[str]) -> list[str]:
    found: list[str] = []
    index = 0
    while index < len(arguments):
        word = arguments[index]
        if word in {"--message", "-m"}:
            if index + 1 < len(arguments):
                found.append(arguments[index + 1])
            index += 2
            continue
        if word.startswith("--message="):
            found.append(word.removeprefix("--message="))
            index += 1
            continue
        inline = MESSAGE_FLAG.match(word) if not word.startswith("--") else None
        if inline is not None:
            if inline.group(1):
                found.append(inline.group(1))
            elif index + 1 < len(arguments):
                found.append(arguments[index + 1])
                index += 1
        index += 1
    return found


def message_problem(message: str) -> str | None:
    if "\n" in message.strip():
        return (
            "the message has more than one line, and a commit message here is the subject line only"
        )
    lowered = message.lower()
    for needle, name in FORBIDDEN:
        if needle in lowered:
            return f"the message carries {name}, and no AI is an author or co-author here"
    if CLAIMS_PREFIX.match(message) and not PREFIXED.match(message):
        return f"the prefix is malformed: {USAGE}"
    return None


def git_output(arguments: list[str], cwd: str) -> str | None:
    try:
        result = subprocess.run(
            ["git", *arguments],
            cwd=cwd,
            capture_output=True,
            text=True,
            timeout=5,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if result.returncode != 0:
        return None
    return result.stdout.strip()


def current_branch(cwd: str) -> str | None:
    return git_output(["branch", "--show-current"], cwd) or None


def branch_exists(branch: str, cwd: str) -> bool:
    return git_output(["rev-parse", "--verify", "--quiet", f"refs/heads/{branch}"], cwd) is not None


def intent_file(cwd: str, session: str | None) -> Path | None:
    if session is None or SESSION.fullmatch(session) is None:
        return None
    common = git_output(["rev-parse", "--git-common-dir"], cwd)
    if not common:
        return None
    return Path(cwd) / common / INTENT_DIRECTORY / f"{session}.txt"


def prune(directory: Path) -> None:
    cutoff = time.time() - INTENT_MAX_AGE
    for record in directory.glob("*.txt"):
        try:
            if record.stat().st_mtime < cutoff:
                record.unlink(missing_ok=True)
        except OSError:
            continue


def write_intent(path: Path, branch: str) -> None:
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        prune(path.parent)
        path.write_text(f"{branch}\n", encoding="utf-8")
    except OSError:
        return


def read_intent(path: Path) -> str | None:
    try:
        return path.read_text(encoding="utf-8").strip() or None
    except OSError:
        return None


def record_intent(command: str, cwd: str, session: str | None) -> None:
    for segment, base in located(command, cwd):
        found = subcommand(segment, base)
        if found is None:
            continue
        name, arguments, directory = found
        here = str(directory) if directory is not None else cwd
        branch = switch_target(name, arguments, here)
        path = intent_file(here, session)
        if branch is not None and path is not None:
            write_intent(path, branch)


def naming_problem(branch: str | None) -> str | None:
    if branch is None:
        return None
    if CONFORMING.fullmatch(branch) is not None:
        return None
    return (
        f"Refusing this commit: {branch} is not a feature branch. Rename it with "
        f"{RENAME} — and commit again."
    )


def intent_problem(cwd: str, session: str | None, branch: str | None) -> str | None:
    path = intent_file(cwd, session)
    if path is None:
        return None
    intended = read_intent(path)
    if intended is None or intended == branch:
        return None
    return (
        f"Refusing this commit: this session switched to {intended}, but HEAD is on "
        f"{branch or 'a detached HEAD'} — another session has probably moved this working tree. "
        f"Check out {intended} again, or delete {path} to drop the record."
    )


def violation(command: str, cwd: str, session: str | None) -> str | None:
    for segment, base in located(command, cwd):
        found = subcommand(segment, base)
        if found is None or found[0] != "commit":
            continue
        _, arguments, directory = found
        here = str(directory) if directory is not None else cwd
        branch = current_branch(here)
        if branch in PROTECTED:
            return (
                f"Refusing to commit on {branch}. Every change goes on a feature branch "
                "cut from main — <type>/<shortname>, the type the commit's."
            )
        unnamed = naming_problem(branch)
        if unnamed is not None:
            return unnamed
        stray = intent_problem(here, session, branch)
        if stray is not None:
            return stray
        written = messages(arguments)
        if len(written) > 1:
            return f"Refusing this commit: several -m arguments make a message body. {USAGE}"
        for message in written:
            problem = message_problem(message)
            if problem is not None:
                return f"Refusing this commit: {problem}"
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
    if not isinstance(command, str) or RELEVANT.search(command) is None:
        return 0
    cwd = payload.get("cwd")
    directory = cwd if isinstance(cwd, str) else "."
    identifier = payload.get("session_id")
    session = identifier if isinstance(identifier, str) else None
    problem = violation(command, directory, session)
    if problem is not None:
        print(problem, file=sys.stderr)
        return 2
    record_intent(command, directory, session)
    return 0


if __name__ == "__main__":
    sys.exit(main())
