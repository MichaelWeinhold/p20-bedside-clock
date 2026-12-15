from __future__ import annotations

import argparse
import struct
import sys
import zlib
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path
from typing import Final

BLOCK: Final = 4096
MAGIC: Final = b"P20CLOG\0"
VERSION: Final = 1
HEADER: Final = struct.Struct("<8sIIQQI")
CRC: Final = struct.Struct("<I")
KINDS: Final = {1: "boot", 2: "pstore", 3: "kernel", 4: "panic"}
PREFIX: Final = "p20-bedside-clock: "
OURS: Final = ">> "
THEIRS: Final = "   "
FAILED: Final = 1


class LogError(RuntimeError):
    pass


@dataclass(frozen=True, slots=True)
class Record:
    block: int
    kind: str
    sequence: int
    written: int | None
    text: str


@dataclass(frozen=True, slots=True)
class Torn:
    block: int
    reason: str


@dataclass(frozen=True, slots=True)
class Boot:
    record: Record | None
    records: tuple[Record, ...]


def blocks_for(length: int) -> int:
    return -(-(HEADER.size + length + CRC.size) // BLOCK)


def decoded(ring: bytes, block: int) -> Record | Torn:
    start = block * BLOCK
    if len(ring) - start < HEADER.size:
        return Torn(block, "its header runs past the end")
    _, version, kind, sequence, written, length = HEADER.unpack_from(ring, start)
    if version != VERSION:
        return Torn(block, f"its version reads {version}")
    if kind not in KINDS:
        return Torn(block, f"its kind reads {kind}")
    end = start + HEADER.size + length
    if end + CRC.size > len(ring):
        return Torn(block, f"its {length} bytes run past the end")
    (crc,) = CRC.unpack_from(ring, end)
    if zlib.crc32(ring[start:end]) != crc:
        return Torn(block, f"its CRC fails, sequence {sequence} by its header")
    try:
        text = ring[start + HEADER.size : end].decode()
    except UnicodeDecodeError:
        return Torn(block, "its text is not UTF-8")
    return Record(block, KINDS[kind], sequence, written or None, text)


def walked(ring: bytes) -> tuple[list[Record], list[Torn]]:
    if not ring or len(ring) % BLOCK:
        raise LogError(f"{len(ring)} bytes is not a whole number of {BLOCK}-byte blocks")
    records: list[Record] = []
    torn: list[Torn] = []
    block = 0
    while block * BLOCK < len(ring):
        if ring[block * BLOCK : block * BLOCK + len(MAGIC)] != MAGIC:
            block += 1
            continue
        found = decoded(ring, block)
        if isinstance(found, Torn):
            torn.append(found)
            block += 1
        else:
            records.append(found)
            block += blocks_for(len(found.text.encode()))
    records.sort(key=lambda record: record.sequence)
    return records, torn


def boots(records: list[Record]) -> list[Boot]:
    found: list[Boot] = []
    current: Record | None = None
    under: list[Record] = []
    for record in records:
        if record.kind == "boot":
            if current is not None or under:
                found.append(Boot(current, tuple(under)))
            current, under = record, []
        else:
            under.append(record)
    if current is not None or under:
        found.append(Boot(current, tuple(under)))
    return found


def when(written: int | None) -> str:
    if written is None:
        return "clock unread"
    return datetime.fromtimestamp(written, UTC).strftime("%Y-%m-%d %H:%M:%S UTC")


def heading(boot: Boot) -> str:
    if boot.record is None:
        return "== before the oldest boot the ring still holds =="
    reasons = ", ".join(boot.record.text.split()) or "no reason read"
    return f"== boot, record {boot.record.sequence}, {when(boot.record.written)}: {reasons} =="


def record_heading(record: Record) -> str:
    what = {
        "kernel": "kernel log",
        "pstore": "pstore, the run before this boot",
        "panic": "panic in alarmd",
    }.get(record.kind, record.kind)
    return f"-- {what}, record {record.sequence}, {when(record.written)} --"


def kernel_line(line: str) -> tuple[bool, str]:
    meta, separator, text = line.partition(";")
    fields = meta.split(",")
    if not separator or len(fields) < 3 or not fields[2].isdigit():
        return PREFIX in line, line
    seconds = int(fields[2]) / 1_000_000
    return text.startswith(PREFIX), f"[{seconds:12.6f}] {text}"


def lines_of(record: Record) -> list[tuple[bool, str]]:
    if record.kind == "panic":
        return [(True, line) for line in record.text.splitlines()]
    if record.kind == "pstore":
        return [(PREFIX in line, line) for line in record.text.splitlines()]
    shown: list[tuple[bool, str]] = []
    for line in record.text.splitlines():
        if line.startswith(" ") and shown:
            shown.append((shown[-1][0], " " * 15 + line.lstrip()))
        else:
            shown.append(kernel_line(line))
    return shown


def rendered(ring: bytes, *, ours: bool = False, last: int | None = None) -> str:
    records, torn = walked(ring)
    out = [f"!! block {tear.block}: a torn record, {tear.reason}" for tear in torn]
    if not records:
        out.append("The ring holds no record.")
    kept = boots(records)
    for boot in kept[-last:] if last else kept:
        out.append(heading(boot))
        for record in boot.records:
            if not ours or record.kind != "kernel":
                out.append(record_heading(record))
            for is_ours, line in lines_of(record):
                if is_ours:
                    out.append(OURS + line)
                elif not ours:
                    out.append(THEIRS + line)
    return "\n".join(out) + "\n"


def count(text: str) -> int:
    value = int(text)
    if value < 1:
        raise argparse.ArgumentTypeError(f"{value} is not a number of boots")
    return value


def parser() -> argparse.ArgumentParser:
    arguments = argparse.ArgumentParser(
        prog="phone_log.py",
        description="Decode the log ring read off reserved9, oldest first (ADR 0019, D5).",
    )
    arguments.add_argument("file", type=Path, help="the ring, as read from TWRP")
    arguments.add_argument("--ours", action="store_true", help="only the project's own lines")
    arguments.add_argument("--boots", type=count, metavar="N", help="only the last N boots")
    return arguments


def main(argv: list[str]) -> int:
    options = parser().parse_args(argv[1:])
    path: Path = options.file
    try:
        ring = path.read_bytes()
        text = rendered(ring, ours=options.ours, last=options.boots)
    except (OSError, LogError) as error:
        print(f"{path}: {error}", file=sys.stderr)
        return FAILED
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
