# Manual steps

Work that cannot be scripted. Keep it current: when a PR needs a hand-made action to go
with it, the step is added in the same PR, to the file below for its subsystem.

Status legend: `[ ]` open, `[x]` done.

Each file under `docs/manual-steps/` holds one subsystem's hand-made **state** and how to
**reproduce** it: the commands, one check each, the undo, each lesson as one ⚠️ line beside
the command it constrains, and the open work. It holds how its steps are done now; git
holds how they got there. A run's output goes in the issue when it changes how the issue is
handled, in the pull request's body when it changes what the pull request delivers, and
nowhere else. When a step is done, delete its box and say in the file what is now true;
`[x]` stays only on checklists that repeat. A procedure meant to be repeated goes in a
skill. → ADR 0001, D8; kit ADR 0010.

Read this index and the file for the subsystem being changed. A new subsystem is a new file
and a new row. A reference to another file's heading is a relative link.

| # | File | What it covers |
|---|---|---|
| 1 | [github.md](manual-steps/github.md) | The repository's settings, security features, labels and rulesets |
| 2 | [before-every-promotion-to-production.md](manual-steps/before-every-promotion-to-production.md) | The checklist that repeats on every promotion |
| 3 | [phone.md](manual-steps/phone.md) | The ROM and kernel on the phone, its partitions, the stock image's backup, fastboot, the flash and the rollback |
| 4 | [modem.md](manual-steps/modem.md) | Booting the modem with its radio off from the debug shell |
| 5 | [audio.md](manual-steps/audio.md) | The HAL's DSP init and the speaker route, recorded and pushed to `system` |
| 6 | [indicator.md](manual-steps/indicator.md) | The low-battery light, read on the phone |
| 7 | [log.md](manual-steps/log.md) | Reading the log ring off `reserved9` from TWRP and decoding it on the Mac |
| 8 | [partitions.md](manual-steps/partitions.md) | Each partition's role, who writes it, the hard-brick list and the backups |
