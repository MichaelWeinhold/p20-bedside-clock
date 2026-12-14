# 19. Keep the log on `reserved9`, flushed at each suspend and power-off

- **Status:** Accepted
- **Date:** 2026-12-13
- **Issue:** #171
- **Amends:** ADR 0009, D3

## Context

ADR 0009, D3 keeps the log in pstore: every `/init` writes its lines to `/dev/kmsg`, and
ramoops keeps the kernel's log in RAM across a warm reboot. That was built for the debug
`/init`. The phone now runs `alarmd` every day, and issue 171 asks for a log that is still
there when something goes wrong, read on the Mac, at a cost the battery does not notice.

pstore does not survive how the phone runs now. The readings are in
`docs/device-history/phone.md`:

- **A cold boot empties pstore**, and ADR 0010, D2 powers the phone off after every use
  and switches it on cold (*the power-on alarm*, `reboot_reason=AP_S_COLDBOOT`).
- **A forced restart with the keys, or reaching TWRP with them, empties it too.** Four
  runs were lost this way: issue 11's two rings, issue 58's saves, issue 52's power-off
  before its 22:39 alarm, and *one build powered off instead*, read only by inference.
- **A warm reset can still lose the end.** The `LPM3_S_EXCEPTION` reset of issue 71 left
  nothing in pstore past 75.8 s.
- **A panic in `/init` starts eRecovery**, and its log is only in Huawei's `dfx`
  (ADR 0009, D3). `alarmd` builds with `panic = "abort"`, so a panic in it is that case.
- **A reboot into TWRP from the settings row keeps pstore**, being warm; the `settings
  saved` lines of issues 118 onward were read that way.
- **The release image has no link** (ADR 0009, D6). The log is read from TWRP.

The stock kernel's configuration, read from `~/Local/p20-backups/kernel-mmcblk0p31-stock.img`'s
`IKCFG` on 2026-12-13:

| Option | Value |
|---|---|
| `PSTORE_RAM`, `PSTORE_CONSOLE`, `PSTORE_PMSG`, `PSTORE_ZLIB_COMPRESS` | `y`, as ADR 0009 read |
| pstore on a block device or MTD | absent; it came to Linux in 5.8, and the kernel is 4.9 |
| `LOG_BUF_SHIFT` | `20`: a 1 MiB kernel log |
| `HISI_SP805_WATCHDOG`, `WATCHDOG_CORE` | `y`, with `WATCHDOG_NOWAYOUT` off and a `nowayout` parameter |
| `DPM_WATCHDOG` | `y`, 12 s: a suspend or resume that hangs that long panics |
| `LOCKUP_DETECTOR`, `DETECT_HUNG_TASK`, `DETECT_HUAWEI_HUNG_TASK` | `y`, none set to panic |
| `PANIC_TIMEOUT` | `0`; Huawei's black box reboots after a panic (ADR 0009, *a panic after boot*) |

Unused partitions are known (ADR 0011, *Context*): `reserved2` (46 MiB), `reserved3`
(4 MiB), `reserved9` (14 MiB, `mmcblk0p51`), `hisitest1`, `hisitest2` and `persist`, all
zero under the ROM. `reserved4` holds the settings and `reserved5` is their fallback.

## Questions

| Question | Answer |
|---|---|
| 1. Which ends of a run must the log cover? | Every one but a hang while awake: D1's table |
| 2. Where does it persist? | A ring of records on `reserved9`, written by `alarmd` alone: D2, D3 |
| 3. What does it cost in energy? | Under 3 mAh a day at the worst, about 0.3 expected: D4 |
| 4. What does it cost in wear? | About 2 MiB a day; the ring lasts about a week: D4 |
| 5. How is it read on the Mac? | From TWRP, by a host script that decodes the ring: D5 |
| 6. What must it never hold, or go? | The kernel log carries the phone's serial: D6 |

## Decisions

### D1. The log covers every end of a run but a hang while the panel is lit

| What ended the run | What the ring holds |
|---|---|
| ADR 0010's power-off | the run, to the power-off: D3's flush before it |
| an empty battery | the run, to the last suspend before it |
| a forced restart, or the keys into TWRP | the run, to the last suspend before it |
| a kernel panic, or the SP805 watchdog on a kernel hang | the whole kernel log of the run, from pstore at the next boot |
| a panic in `alarmd` | its message, flushed by the panic hook before the abort |
| a reboot into TWRP from the settings row | the run, flushed before the reboot; pstore keeps it too |
| `alarmd` hanging while the panel is lit | the run, to the last suspend; the hang itself is not seen |

**That the SP805 watchdog resets the phone warm, so pstore survives it, is assumed.** A
watchdog reset has not been read on this phone. The first one the ring holds, or does not,
answers it.

### D2. The log is a ring of records on `reserved9`, raw, with no filesystem

`reserved9` is `mmcblk0p51`, 14680064 bytes. It is found by `PARTNAME=reserved9`, as
`reserved4` is, and a partition of any other size is `HardwareError`. It is backed up
under `~/Local/p20-backups/` and its role recorded in `docs/device-history/phone.md`
before its first write.

The partition is a ring of 4 KiB blocks. A record starts on a block, and runs on to as
many blocks as it needs; the next record starts on the block after it, and the ring wraps
at the end: a record that would run past the last block starts at block 0 instead, so no
record is split. A record is little-endian:

| Offset | Bytes | Field |
|---|---|---|
| 0 | 8 | magic, `P20CLOG\0` |
| 8 | 4 | format version, `1` |
| 12 | 4 | kind: `1` boot, `2` pstore, `3` the kernel's log, `4` a panic in `alarmd` |
| 16 | 8 | sequence number, one higher than the record before |
| 24 | 8 | the UTC seconds it was written, `0` when the clock could not be read |
| 32 | 4 | payload length |
| 36 | n | payload, UTF-8 text |
| 36 + n | 4 | CRC-32 (IEEE) of bytes 0 to 36 + n |

The rest of its last block is zero. A boot finds where to write by walking the records
from block 0 by their lengths and taking the valid one with the highest sequence; a
record that is not valid ends the walk, and the blocks after it are scanned for the next
magic. The first valid record older than the newest found so far ends the scan: past the
head lies only the lap before. An all-zero partition is empty, a known state. The encoding, the CRC and the walk
are in `alarm-core`, tested on the host with fakes (architecture rule 1); the adapter only
reads and writes blocks, and calls `fsync` after each record.

A record torn by a power cut fails its CRC and is skipped. The records before it are
whole, since nothing is rewritten in place.

### D3. `alarmd` writes the ring at boundaries the phone already crosses, never on a timer

1. **At boot**, after the clock is read: a boot record, holding `reboot_reason` and
   `normal_reset_type` from `/proc/cmdline` and nothing else from it. Then `alarmd` mounts
   `pstore` on `/sys/fs/pstore`; if it holds a file, a pstore record holds every file, each
   under its name and size, and each file is removed once the record reads back, so the
   next warm boot does not copy it again.
2. **Before every suspend and every power-off**, and before the reboot into TWRP: a record
   of the kernel's log since the last one. `alarmd` reads `/dev/kmsg` without blocking to
   its end and keeps the sequence number of the last line it wrote, in memory; at boot it
   starts from the first line. When the kernel's 1 MiB buffer wrapped in between, the
   record says how many lines were lost.
3. **In a panic of `alarmd`**: a panic hook writes the message and its location to
   `/dev/kmsg`, then writes D3.2's record and a panic record, before `panic = "abort"`
   ends the process. Architecture rule 4 stands; the hook is the last net, not a way out.

No write wakes the phone, and nothing is written while it is suspended or off. A record
that cannot be written logs `failure` to `/dev/kmsg` and changes nothing else:
`alarmd` suspends, powers off and rings as before. The ring is never read on the phone
after boot.

### D4. The cost is below what the battery or the eMMC can tell

**Energy.** A record is written while the phone is already awake, before a suspend or a
power-off it was going to do anyway. A run's kernel log between two suspends is a few
KiB; the first after a boot is the largest. The ROM's whole boot to a panic held
202750 bytes of `console-ramoops-0` (*a panic after boot*). **That a boot under `alarmd`
logs no more than that to its first suspend is assumed**; the first follow-up reads it.
It did not hold: issue 178 read 401898 bytes.
Even if every write took a full second at the lit panel's 336 mA, about 30 a day would
cost 2.8 mAh, 0.12 % of the 2283 mAh battery. **That a write of 200 KiB with its `fsync`
takes well under 100 ms is assumed**, and read with the first follow-up; at that it is
under 0.3 mAh a day. Issue 178 read about 35 ms for 392 KiB with its `sync`.

**Wear.** About ten boots a day under ADR 0010 at 400 KiB, as issue 178 read, and about
30 suspends at a few KiB, write about 4 MiB a day, so the ring wraps in about three days. A pstore record of a
panic is up to about 1.2 MiB, all its files together. The eMMC's own wear levelling
spreads the writes over the device, as ADR 0011 assumes for `reserved4`; 2 MiB a day is
far below any eMMC's endurance.

### D5. The log is read from TWRP, and decoded by a host script

From TWRP, reached by the settings row so pstore is kept as well:

```bash
adb exec-out 'dd if=/dev/block/by-name/reserved9 bs=1048576 2>/dev/null' > <file>
uv run python scripts/phone_log.py <file>
```

`scripts/phone_log.py` decodes the ring, oldest first, and prints each boot with its
reasons, the kernel's lines under it, and any pstore or panic record. Lines with the
project's prefix stand out; `--ours` prints only those, `--boots N` only the last N boots.
A torn record is reported by its block, never silently skipped. It reads a file, never the
phone, so its tests run on a recorded ring under `tests/fixtures/`, made from records the
encoder wrote.

### D6. The log stays off the repository and off GitHub

The kernel prints its whole command line at boot, and that carries
`androidboot.serialno`; the log also holds the alarms' times and the battery's state. A
ring read off the phone is a partition dump under `docs/SECURITY.md`, *What must never be
published*: it lives under `~/Local/p20-backups/` or under `logs/` at the root, which
`.gitignore` gains with the script, and is never committed, pasted into an issue or attached to one. A line quoted into
`docs/device-history/` carries no serial, as now. The boot record stores no field of
`/proc/cmdline` but the two reasons.

## Rejected alternatives

**pstore alone, as now.** It needs nothing new, but ADR 0010's power-off and every forced
restart empty it, so the log is gone exactly when a morning went wrong. *Reopens if* the
phone stops powering off between uses and a forced restart is found to keep pstore.

**pstore on a block device.** `pstore/blk` would keep the kernel's own log on the eMMC
through every reset, panics included, but it came to Linux in 5.8 and this kernel is 4.9.
*Reopens if* the kernel is rebuilt for another reason (ADR 0004, D4).

**A flush on a timer while awake.** It would catch the lines before a hang with the panel
lit, but costs a write every period in every run for a case not yet seen. *Reopens if* a
hang with the panel lit is seen and the ring holds nothing of it.

**A flush on every `failure` line.** It catches an error the moment it happens, but a
failure that repeats, such as `reading input` every second, would write the eMMC every
second. *Reopens* with a rate limit, if a failure is found missing from the ring.

**A userspace watchdog on `/dev/watchdog`.** It would turn a hang of `alarmd` into a
reset that D1 then records. Whether the SP805 driver lets userspace take it over, and what
a reset does to an alarm that is due, are unread, and it changes how the phone behaves,
not what it remembers. *Reopens as its own research issue if* a hang is seen.

**A file on `userdata` or `cache`.** It reads with `adb pull`, but brings a mount, a
journal and an `fsck` `alarmd` does not have, as ADR 0011 found for the settings.
*Reopens if* a filesystem of ours exists for another reason.

**`reserved2`, `reserved3`, or `reserved5`.** `reserved2` is 46 MiB, more than a ring
needs, and the partition ADR 0014 names for a filesystem of ours should one be wanted.
`reserved3`'s 4 MiB lasts two days at D4's rate. `reserved5` is the settings' fallback.
*Reopens if* `reserved9` is found to be written by something other than us.

**Huawei's `dfx`.** It already keeps a panic in `/init`, but the kernel's black box owns
it, and ADR 0009, D3 keeps it read-only. *Reopens* never.

**Compressing the records.** A zlib stream would hold about five times the log, but needs
a crate on the phone (ADR 0001, D7) for a ring that already lasts about a week. *Reopens
if* the ring wraps in under three days.

**Reading the log over USB in the release image.** It would skip TWRP, but ADR 0009, D6
opens no link in a release. *Reopens if* a release lifeline is decided.

**A mark on the panel that a crash was recorded.** The operator would know to fetch the
log without a Mac at hand, but it is a screen to design for a rare case. *Reopens if* a
crash goes unnoticed until its record has been overwritten.

## Consequences

- **ADR 0009, D3's table gains `reserved9`** for a power-off, a forced restart and a
  panic in `alarmd`; its hang row stands for a hang with the panel lit.
- **Follow-ups under issue 171:** the ring's codec and walk in `alarm-core`, with the
  `PARTNAME` adapter for `reserved9`; `alarmd` writing D3's records, with the panic hook;
  and `scripts/phone_log.py` with its fixture and a `logs/` entry in `.gitignore`.
- **`docs/ARCHITECTURE.md`, *Debugging without a console*,** and the `docs/manual-steps/`
  page for reading the phone gain the ring and the script when the follow-ups land.
- **The first watchdog reset or kernel panic the ring holds** is read against D1's
  assumption and recorded in `docs/device-history/phone.md`.
