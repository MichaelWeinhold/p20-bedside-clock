# The partitions

**State.** Each partition below has a known role. A partition not listed here is read, and
its role added here, before anything writes it. → ADR 0005, D4; `CLAUDE.md`.

| Partition | Device | Role | Written by |
|---|---|---|---|
| `kernel` | `mmcblk0p31` | the boot image; stays stock | only by *flashing-the-phone*, for a try |
| `system` | `mmcblk0p52` | our `/init` and `/system/etc/alarmd/` | us, from TWRP → ADR 0006 |
| `reserved4` | `mmcblk0p14` | the settings record; unused by the ROM, the bootloader and TWRP | `alarmd` → ADR 0011 |
| `reserved9` | `mmcblk0p51` | the log ring; unused by the ROM, the bootloader and TWRP | `alarmd` → ADR 0019 |
| `misc` | `mmcblk0p20` | the bootloader control block | the ROM, by `adb reboot recovery` |
| `dfx` | `mmcblk0p41` | Huawei's record of the last boot's kernel log | the kernel |
| `bootfail_info`, `rrecord` | `mmcblk0p49`, `mmcblk0p50` | the boot-fail monitor's state, through `/dev/hw_bfm` | the bootloader and the ROM |
| `modemnvm_img` | `mmcblk0p11` | the modem's working NV | the kernel, at modem boot → ADR 0012 |
| `modemnvm_backup`, `_factory`, `_system`, `_update` | `p10`, `p6`, `p12`, `p21` | raw copies of the modem's NV | the kernel, through `bsp_blk` |
| `modem_secure`, `modem_fw` | `mmcblk0p17`, `mmcblk0p37` | the modem's images | nobody |
| `modem_om` | `mmcblk0p18` | the modem's logs | the modem |
| `secure_storage` | `mmcblk0p13` | the secure OS's store | `teecd` |
| `odm`, `vendor` | `mmcblk0p44`, `mmcblk0p57` | the audio HAL and its routing; mounted read-only | nobody |
| `recovery_ramdisk` | `mmcblk0p33` | TWRP | nobody |
| `erecovery_kernel`, `erecovery_ramdisk` | `mmcblk0p28`, `mmcblk0p29` | Huawei's eRecovery; never read | nobody |

**Leave these unwritten; they can hard-brick the phone:** the eMMC boot areas
(`mmcblk0boot0`, `mmcblk0boot1`), `xloader`, `ptable`, `vrl` (`mmcblk0p1`), `vrl_backup`
(`mmcblk0p2`), `fastboot` (`mmcblk0p5`), `nvme` (`mmcblk0p7`) and `oeminfo` (`mmcblk0p8`).
→ ADR 0005, D4.

There is no `boot` and no `ramdisk` partition.

**Reproduce.** Every partition is backed up to `~/Local/p20-backups/` before its first
write, and that folder is never deleted:

```bash
adb root
adb shell ls -l /dev/block/by-name/
adb exec-out 'dd if=/dev/block/by-name/<name> bs=1048576 2>/dev/null' \
  > ~/Local/p20-backups/<name>-<device>-<date>.img
```

**Verify.** `adb shell sha256sum /dev/block/<device>` and `shasum -a 256` of the backup
print the same hash.

**Undo.** Write the backup back with `dd` from TWRP, then verify as above.
