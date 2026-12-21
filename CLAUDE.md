@AGENTS.md
@docs/agent-kit/CLAUDE.md

# p20-bedside-clock

What is true of this repository alone. The two files above are agent-kit's.

## What this is

A single-purpose alarm-clock image for the Huawei P20 Lite (`anne`, Kirin 659): the
vendor Linux kernel the phone already boots, running one program of ours as `/init` on
`system`. → README, the opening section; ADR 0002 and 0006.

- **Write on-device code in Rust**, under `crates/`, built as one static
  `aarch64-unknown-linux-musl` binary.
- **Write host tooling in Python 3.12 with `uv`**, under `scripts/`. → ADR 0003.
- **Reuse the vendor kernel; never write a driver from scratch** while the kernel has one.
  → ADR 0002.

**Read `docs/ARCHITECTURE.md`, `docs/SECURITY.md` and `docs/MANUAL_STEPS.md` with the
files it indexes before changing what they describe.**

## Architecture rules

The numbers are stable: cite them, and keep them consecutive when one is added.

1. **Keep the logic in `alarm-core` free of hardware.** It takes the clock, the RTC and
   every other device as a trait from `alarm_core::hardware`, and its tests drive fakes.
2. **Put every device behind one trait and one adapter.** An adapter is the only code
   that opens a `/dev`, `/sys` or `/proc` path, and the only place `unsafe` may appear.
3. **Return `HardwareError` when a device is absent or fails**, never a plausible
   default. A clock that cannot be read arms no alarm.
4. **Handle every error on the device**, never by panicking. No `unwrap`, `expect` or
   `panic!` outside tests; clippy warns on each, and CI denies warnings.
5. **Compute time in UTC seconds and convert to local time once**, through `UtcOffset`.
   The RTC holds UTC.
6. **Make a new device additive.** Adding the vibrator must not change the display's
   adapter; anything two adapters share moves into a common module.

## Device safety

**Run any command on the phone without asking** — `adb`, `fastboot flash`, `erase` and
`format`, `dd` from the ROM or TWRP. A soft brick is acceptable; a hard brick never is.
→ ADR 0005, D4.

**Leave every partition that can hard-brick the phone untouched**, never written, erased
or formatted by `fastboot` or by `dd`: the eMMC boot areas (`mmcblk0boot0`,
`mmcblk0boot1`), `xloader`, the partition table (`ptable`), `vrl`, `vrl_backup`,
`fastboot`, `nvme` or `oeminfo`.

**Keep the bootloader unlocked** — no `flashing lock`, `oem lock` or anything that
relocks.

**Read a partition whose role is not in `docs/manual-steps/partitions.md` before writing
it**, and add the role there.

**Back up a partition off the repository before its first write**, under
`~/Local/p20-backups/`, and never delete a backup there. → `docs/SECURITY.md`, *Bricking*.

**Leave `kernel` stock and put the image's `/init` on `system`**; the bootloader loads no
ramdisk from `kernel`, and there is no `boot`. → ADR 0006.

**Write an image only after its sha256 and size are checked.** → ADR 0005, D1.

**Keep every image, kernel, firmware, device tree and anything read off the phone out of
git.** `.gitignore` lists them, and `checks / secrets` fails the build if one is tracked.

## Tooling

Python 3.12 and `uv` — never pip or poetry. `ruff` for lint and format, `mypy` strict,
`pytest`. Rust stable pinned in `rust-toolchain.toml`, `rustfmt`, `clippy` pedantic.

```bash
uv sync
uv run ruff check .
uv run ruff format --check .
uv run mypy
uv run pytest
uv run python scripts/check_instructions.py
uv run python scripts/agent_kit.py check
uv run cargo fmt --check
uv run cargo clippy --all-targets --locked -- -D warnings
uv run cargo test --locked
```

## How work happens here

| Procedure | Read it |
|---|---|
| `.claude/skills/flashing-the-phone/SKILL.md` | before every write to `kernel`, a rollback included |
| `.claude/skills/writing-system/SKILL.md` | before every write to `system`, a rollback included |

- `production` is the image that is on the phone. Its ruleset requires the same checks as
  `main`, and it takes a **merge commit** only. → `.claude/rules/production.md`.
- **Merge a PR on green by itself**: there is no human review gate here. A PR that takes
  a kit tag is the exception and waits for the operator. → kit ADR 0015, D3.
- **`uv run python scripts/prompt_audit.py`** runs before promoting to `production`. It
  needs no session to type a command into, so never ask for one.
- **`Cargo.toml` is a manifest too**: a new crate dependency needs its
  `## Dependency: <name>` section, as a new Python package does.

### Issues that need the phone

- **Label** `hardware` on anything that needs the phone to do or verify, and `device` on
  anything that changes code under `crates/`.
- **When only the phone can check a Done when**, say what is read off the phone and where
  the reading is recorded.
- **A `bug` reproduces on the host first**: `cargo test -p <crate> <name>` against a fake
  or a recorded fixture. Only when nothing is left to test there does the check go in
  `docs/manual-steps/`, with the reading in the issue.

## Code style

- **Write raw Rust too**: no `///`. Clippy runs `pedantic` with warnings denied.
- **Parse device bytes into a typed value at the adapter** and return `HardwareError` on
  anything unexpected.

## Testing

**Test every rule in `alarm-core` on the host**, with fakes for the hardware traits.
**Keep every test off the phone.** A test that needs device output uses a recorded
fixture under `tests/fixtures/` or the crate's own `testdata/`. →
`.claude/rules/testing-the-device.md`.
