# The log ring on `reserved9`

**State.** `alarmd` keeps its log in a ring of records on `reserved9` (`mmcblk0p51`,
14680064 bytes): a boot record, a pstore record when pstore held a file, the kernel's log
before every suspend, power-off and reboot into TWRP, and a panic record. Nothing on the
phone is hand-made for it; `reserved9` was backed up before its first write, and its role
is in [docs/device-history/phone.md](../device-history/phone.md). → ADR 0019.

**Read it.** Reach TWRP from the settings row, so pstore is kept as well, then on the Mac:

```bash
mkdir -p logs
adb exec-out 'dd if=/dev/block/by-name/reserved9 bs=1048576 2>/dev/null' > logs/reserved9.bin
wc -c logs/reserved9.bin    # 14680064
uv run python scripts/phone_log.py logs/reserved9.bin
uv run python scripts/phone_log.py --ours --boots 2 logs/reserved9.bin
```

The script prints the ring oldest first: each boot with its `reboot_reason` and
`normal_reset_type`, then its records. `>>` marks a line of ours, `--ours` prints only
those, and `--boots N` prints only the last N boots. A pstore record is the kernel log of
the run *before* the boot it sits under. `!! block N` is a torn record, cut by a power
loss mid-write; the records before it are whole.

⚠️ The kernel log carries `androidboot.serialno`, the alarms' times and the battery's
state. Keep a ring under `logs/` or `~/Local/p20-backups/`, both off git; never commit
it, paste it into an issue or attach it to one. A line quoted into
`docs/device-history/` carries no serial. → ADR 0019, D6; `docs/SECURITY.md`.

⚠️ The ring holds about three days of boots and wraps; read it soon after the run that
went wrong.

**Undo.** Nothing to undo: the read changes nothing on the phone.

The readings: [docs/device-history/phone.md](../device-history/phone.md), issue 178.
