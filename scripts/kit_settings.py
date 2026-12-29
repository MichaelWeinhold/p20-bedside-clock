from __future__ import annotations

import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import Final, Literal

PROJECT: Final = "pyproject.toml"
TABLE: Final = "[tool.agent-kit]"
PYTHON: Final = "pyproject.toml"
NPM: Final = "package.json"
CARGO: Final = "Cargo.toml"
MANIFEST_KINDS: Final = (PYTHON, NPM, CARGO)
KIT_CHECKS: Final = (
    "checks / check",
    "checks / secrets",
    "kit / closing-references",
    "kit / dependencies",
    "kit / bug-test",
)
KEYS: Final = ("manifests", "required-checks", "modules", "main-gate")
CI: Final = "ci"
LOCAL: Final = "local"

type MainGate = Literal["ci", "local"]


class SettingsError(Exception):
    pass


@dataclass(frozen=True, slots=True)
class Settings:
    manifests: tuple[str, ...] = (PYTHON,)
    required_checks: tuple[str, ...] = KIT_CHECKS
    modules: tuple[str, ...] = ()
    main_gate: MainGate = CI


def strings(value: object, key: str) -> tuple[str, ...]:
    problem = SettingsError(f"{TABLE} {key} in {PROJECT} must be a list of non-empty strings")
    if not isinstance(value, list):
        raise problem
    found: list[str] = []
    for item in value:
        if not isinstance(item, str) or not item:
            raise problem
        found.append(item)
    return tuple(found)


def table(root: Path) -> dict[str, object]:
    path = root / PROJECT
    if not path.is_file():
        return {}
    try:
        parsed = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as error:
        raise SettingsError(f"{PROJECT} is not TOML: {error}") from error
    tool = parsed.get("tool", {})
    if not isinstance(tool, dict):
        raise SettingsError(f"[tool] in {PROJECT} must be a table")
    found = tool.get("agent-kit", {})
    if not isinstance(found, dict):
        raise SettingsError(f"{TABLE} in {PROJECT} must be a table")
    return {str(key): value for key, value in found.items()}


def manifests_from(found: dict[str, object]) -> tuple[str, ...]:
    if "manifests" not in found:
        return (PYTHON,)
    manifests = strings(found["manifests"], "manifests")
    unread = [name for name in manifests if name not in MANIFEST_KINDS]
    if unread:
        raise SettingsError(
            f"{TABLE} manifests in {PROJECT} names {', '.join(unread)}, and the dependency "
            f"gate reads only {', '.join(MANIFEST_KINDS)}"
        )
    return manifests


def required_checks_from(found: dict[str, object]) -> tuple[str, ...]:
    if "required-checks" not in found:
        return KIT_CHECKS
    required = strings(found["required-checks"], "required-checks")
    left_out = [name for name in KIT_CHECKS if name not in required]
    if left_out:
        raise SettingsError(
            f"{TABLE} required-checks in {PROJECT} leaves out {', '.join(left_out)}. Every "
            "repository that takes the kit requires its gates. → kit ADR 0013, D1."
        )
    return required


def modules_from(found: dict[str, object]) -> tuple[str, ...]:
    if "modules" not in found:
        return ()
    modules = strings(found["modules"], "modules")
    twice = sorted({name for name in modules if modules.count(name) > 1})
    if twice:
        raise SettingsError(f"{TABLE} modules in {PROJECT} names {', '.join(twice)} twice")
    return modules


def main_gate_from(found: dict[str, object]) -> MainGate:
    value = found.get("main-gate", CI)
    if value == CI:
        return CI
    if value == LOCAL:
        return LOCAL
    raise SettingsError(
        f"{TABLE} main-gate in {PROJECT} is {value!r}, and takes only {CI!r} or {LOCAL!r}. "
        "→ kit ADR 0021, D1."
    )


def settings(root: Path) -> Settings:
    found = table(root)
    unknown = sorted(set(found) - set(KEYS))
    if unknown:
        raise SettingsError(
            f"{TABLE} in {PROJECT} has {', '.join(unknown)}, and takes only {', '.join(KEYS)}"
        )
    return Settings(
        manifests=manifests_from(found),
        required_checks=required_checks_from(found),
        modules=modules_from(found),
        main_gate=main_gate_from(found),
    )
