---
name: writing-system
description: How our /init, a sound or another file is written to the phone's system partition from TWRP and taken back off it — check the file's sha256 and size, write it, read the hashes back, clear misc, reboot, read what came up, undo. Use before every write to system, a rollback included.
---

# Writing to system

**Read `CLAUDE.md`, *Device safety*, before the first command**; it says what runs
without asking and what never runs. The commands are in `docs/manual-steps/phone.md` and
`docs/manual-steps/audio.md`; run them from there, by the paragraph each step names. A
write to `kernel` follows `flashing-the-phone` instead. → ADR 0006, D3.

1. **Know the sha256 and size each file must have** — the ones its build printed, or the
   table in `audio.md`.
2. **Reach TWRP by *TWRP*** in `phone.md`, until `adb devices` lists it as `recovery`.
3. **Read which `/init` is on before writing one.** Mount `system` by *Our `/init` on
   `system`*, then hash `init` and `init.rom` before its `mv` line:
   - `init` alone, with the ROM's hash from *Undo* — go on.
   - `init.rom` with the ROM's hash — ours is on: put the ROM's back by `rm` and `mv`, as
     *Undo* does, then go on.
   - Anything else — stop and tell the operator; never `mv` onto `init.rom`.
4. **Write `/init` by the rest of *Our `/init` on `system`***, a sound by
   `alarm_sound.py` in `audio.md`, *Alarm sounds*, and any other file by
   `system_push.py` as `audio.md` pushes the DSP init.
5. **Read the hashes back.** `init` is step 1's and `init.rom` the ROM's, by *Our `/init`
   on `system`*; a pushed file's are the ones its script prints. **Stop and undo when one
   differs.**
6. **Clear `misc` and reboot**, by the last two lines of *Our `/init` on `system`*, after
   every write; a `misc` left set brings TWRP up again.
7. **Read what came up.** The screen, which the operator reports; under the debug
   `/init`, `scripts/serial_shell.py` in *The debug `/init`*; a boot that never came up,
   from TWRP by *Read it*. On eRecovery, choose nothing and reach TWRP with the keys.
8. **Roll back** when the try is over or the image never came up: `/init` by *Undo*,
   ending on `init` hashing to the ROM's; a sound or a file by its own *Undo* in
   `audio.md`.
9. **Record the run in the issue**: each file's sha256, what the phone showed, and the
   hash after the rollback.
