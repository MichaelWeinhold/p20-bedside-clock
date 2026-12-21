# 14. Keep alarm sounds on `system` and the settings on `reserved4`

- **Status:** Proposed
- **Date:** 2026-12-21
- **Issue:** #82

## Context

ADR 0011 keeps the settings in a raw record of two 4 KiB slots on `reserved4`, with no
filesystem, and would take a filesystem only if the settings outgrew a slot. Issue 31 asks
for alarm sounds kept on the phone, and for saved alarms, saved timers and a power-off
toggle in the record. This ADR decides where sounds and settings are kept; how a sound
plays is ADR 0015's. The readings, from TWRP on 2026-11-21, were taken for issue 82:

- **`system` already holds the ROM's alarm sounds**: eleven Ogg Vorbis files in
  `/system/media/audio/alarms`, 44.1 kHz stereo, 1.5 s to 23.7 s, 3016 KiB in all, and 15
  more under its `media/audio/alarms`. Ringtones and notifications beside them are 12420
  KiB and 2236 KiB.
- **`system` has 1871996 KiB free** of 3753456, by `df` on a read-only mount.
- **`userdata` has 44862988 KiB free** of 51895076.

## Decisions

### D1. The settings stay on `reserved4`, in ADR 0011's record

A slot holds 4068 bytes of payload. Each count is one byte, so at most 255 alarms and 255
timers. Format version 9 (ADR 0011, D2) is at most:

| Field | Bytes, at most |
|---|---|
| the offset, the window, the power-off toggle and the alarms' count | 10 |
| the alarms, 255 × 4 | 1020 |
| the saved timers: a count and 255 × 3 | 766 |
| the lit time, the volume, the sound and the vibration | 5 |
| the chosen sound's name, by D4 | 65 |
| the ramp | 2 |
| **total** | **1868** |

**The worst case leaves 2200 bytes free, 54 % of the slot**; ten alarms and ten timers
with the longest name take 153. ADR 0011's reopening condition on size is not met, so the
settings stay where a power cut costs nothing (ADR 0011, D3).

### D2. Alarm sounds are files on `system`, read-only

A sound is a file on `system`, our root, which the kernel mounts read-only (ADR 0006, D4).
`alarmd` opens it by path and never writes it. It is a WAV file the host converted
(ADR 0015, D3), under `/system/media/audio/alarms` beside the ROM's Vorbis alarms, which
`alarmd` does not play. No sound is committed to the repository; `.gitignore` lists
`*.wav`.

**A sound of the operator's own goes there too.** Its size is no constraint: every ROM
alarm decoded to 16-bit PCM is 16.1 MiB, and `system` has 1.8 GiB free.

**A power cut under `alarmd` costs nothing**, since nothing on `system` is written while
it runs. A cut during a write from TWRP is D3's.

### D3. A sound reaches the phone over `adb` from TWRP, and replaces nothing in place

`scripts/system_push.py` does it from TWRP, the way `/init` reaches `system` (ADR 0006,
D3): mount `system` read-write, push the file under a temporary name, `sync`, check its
sha256 and size against the host's, then rename it into place and unmount. A cut before
the rename leaves a stray temporary file and every sound that was there; ext4's journal
replays at the next mount, read-only included.

### D4. The record names the chosen sound by its file name

One sound serves every alarm and the timer: a setting, not a field per alarm. It is stored
as the file name, at most 64 bytes, behind a length byte, so a sound added or removed
does not shift another's reference.

A name is `A`–`Z`, `a`–`z`, `0`–`9`, `.`, `_` and `-`, starts with a letter or a figure
and ends in `.wav`; a length of 0 is no sound chosen, and so is a blank record. A record
older than version 8 loads with `ringtone.wav` chosen, the file those versions played. The
settings screen lists the names under `/system/media/audio/alarms` that the rule takes,
read once at start-up, and `alarmd` loads the chosen file at start-up and again whenever
the choice changes. A name that does not open is `HardwareError`, and the alarm rings on
the vibrator alone (architecture rule 3); it is never replaced by another sound.

## Rejected alternatives

**Sounds in a file on `userdata`.** It has the room, but it is an ext4 shared with
the ROM's data: `alarmd` would mount it read-write, replay its journal, and need an `fsck`
it does not have, and a factory reset from TWRP wipes it (ADR 0011). `system` is already
mounted and holds the ROM's sounds. *Reopens if* `system` stops holding a filesystem a
file can be added to.

**A filesystem of ours on a spare partition**, ext4 on `reserved2` (46 MiB). It is a
second mount, a partition to back up and format, and a `mkfs` from TWRP, for files that
`system` holds with nothing new. *Reopens if* `system` stops holding a filesystem a file
can be added to and `userdata` is not wanted.

**Sounds raw on a spare partition**, packed by the host and written with `dd`. It needs no
mount, but an index and a framing of ours for every sound, and a rewrite of the whole
pack to add one. *Reopens if* reading a file on `system` costs `alarmd` more than an
adapter that reads a raw partition.

**Sounds built into the binary.** It needs no file at all, but a sound changed means a new
`/init`, and a sound of a few MiB would make the binary many times as large. *Reopens if*
a single fallback sound is wanted for when the chosen one does not open.

**The settings moved beside the sounds**, as a file on `system`. `system` is read-only
while `alarmd` runs, and remounting it for each save is ADR 0011's first rejected
alternative. *Reopens with* that alternative.

**A sound pushed over the serial shell** (ADR 0009). It carries `base64` through a
terminal, and `system` is read-only under our `/init`, so it would need a remount there.
*Reopens if* TWRP is no longer reachable.

**A sound written by `alarmd` itself.** The phone has no source of sounds: no network,
no storage the operator writes to. *Reopens if* the phone gains a way to receive a file.

**A sound per alarm.** At 69 bytes an alarm, 255 alarms are 17595 bytes, more than four
slots. *Reopens if* a sound per alarm is wanted, with the alarms capped at 50.

## Consequences

- **A new sound is a push from TWRP**, never a change made on the phone (D3).
- **`system` stays the ROM's** while its files are used, as for its `mksh` (ADR 0009,
  D2). A filesystem of ours alone on `system` (ADR 0006, D4) carries the sounds it needs.
