from __future__ import annotations

from pathlib import Path

import pytest

from phone_log import BLOCK, FAILED, Torn, boots, main, rendered, walked

RING = Path(__file__).parent / "fixtures" / "log-ring" / "ring.bin"


def ring() -> bytes:
    return RING.read_bytes()


def test_the_ring_is_walked_oldest_first_across_the_wrap() -> None:
    records, _ = walked(ring())
    assert [(record.block, record.sequence) for record in records] == [
        (2, 3),
        (3, 4),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 8),
        (8, 9),
        (0, 10),
    ]
    assert [record.kind for record in records] == [
        "kernel",
        "boot",
        "pstore",
        "kernel",
        "panic",
        "boot",
        "kernel",
        "kernel",
    ]
    assert records[-1].written is None


def test_a_torn_record_is_reported_by_its_block() -> None:
    _, torn = walked(ring())
    assert torn == [Torn(1, "its CRC fails, sequence 11 by its header")]
    assert rendered(ring()).startswith(
        "!! block 1: a torn record, its CRC fails, sequence 11 by its header\n"
    )


def test_a_record_damaged_in_the_middle_is_torn_and_the_rest_still_read() -> None:
    damaged = bytearray(ring())
    damaged[8 * BLOCK + 5000] ^= 0xFF
    records, torn = walked(bytes(damaged))
    assert [tear.block for tear in torn] == [1, 8]
    assert [record.sequence for record in records] == [3, 4, 5, 6, 7, 8, 10]


def test_records_are_grouped_under_their_boot() -> None:
    grouped = boots(walked(ring())[0])
    assert [boot.record.sequence if boot.record else None for boot in grouped] == [None, 4, 8]
    assert [[record.sequence for record in boot.records] for boot in grouped] == [
        [3],
        [5, 6, 7],
        [9, 10],
    ]


def test_a_boot_shows_its_two_reasons_and_its_time_in_utc() -> None:
    text = rendered(ring())
    assert (
        "== boot, record 8, 2026-12-14 06:10:00 UTC: "
        "reboot_reason=AP_S_COLDBOOT, normal_reset_type=RTC_ALARM ==\n"
    ) in text
    assert "== before the oldest boot the ring still holds ==\n" in text
    assert "-- kernel log, record 10, clock unread --\n" in text


def test_kernel_lines_show_their_time_and_our_lines_stand_out() -> None:
    lines = rendered(ring()).splitlines()
    assert "   [    0.000000] Booting Linux on physical CPU 0x0" in lines
    assert ">> [    0.024690] p20-bedside-clock: alarmd started" in lines
    assert "   == 6 lines lost ==" in lines
    at = lines.index("   [    0.012345] power_supply battery: uevent")
    assert lines[at + 1 : at + 3] == [
        "                  SUBSYSTEM=power_supply",
        "                  DEVICE=+power_supply:battery",
    ]


def test_pstore_and_a_panic_are_shown_under_the_boot_after_them() -> None:
    text = rendered(ring())
    assert "-- pstore, the run before this boot, record 5, 2026-12-14 05:58:00 UTC --\n" in text
    assert "   == console-ramoops-0, 199 bytes ==\n" in text
    assert ">> [   75.812345] p20-bedside-clock: ringing 06:00\n" in text
    assert "   [   80.200000] Kernel panic - not syncing: Fatal exception\n" in text
    assert (
        "-- panic in alarmd, record 7, 2026-12-14 05:58:00 UTC --\n"
        ">> panicked at crates/alarmd/src/lib.rs:812:9: a frame outside the panel\n"
    ) in text


def test_ours_prints_only_the_projects_lines_under_their_boots() -> None:
    lines = rendered(ring(), ours=True).splitlines()
    assert all(line.startswith((">> ", "== ", "-- ", "!! ")) for line in lines), "\n".join(lines)
    assert not any("dwc3" in line or "Kernel panic" in line for line in lines)
    assert ">> [    8.666190] p20-bedside-clock: ringing 06:10" in lines
    assert sum(line.startswith("== boot") for line in lines) == 2


def test_boots_prints_only_the_last_n() -> None:
    text = rendered(ring(), last=1)
    assert "record 8" in text
    assert "record 4" not in text
    assert "before the oldest boot" not in text
    assert text.startswith("!! block 1")
    assert rendered(ring(), last=9) == rendered(ring())


def test_an_all_zero_ring_holds_no_record() -> None:
    assert rendered(bytes(4 * BLOCK)) == "The ring holds no record.\n"


def test_main_prints_the_ring(capsys: pytest.CaptureFixture[str]) -> None:
    assert main(["phone_log.py", "--ours", "--boots", "1", str(RING)]) == 0
    printed = capsys.readouterr().out
    assert printed == rendered(ring(), ours=True, last=1)


def test_a_file_of_no_whole_number_of_blocks_is_refused(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    short = tmp_path / "short.bin"
    short.write_bytes(ring()[:5000])
    assert main(["phone_log.py", str(short)]) == FAILED
    assert "5000 bytes is not a whole number of 4096-byte blocks" in capsys.readouterr().err


def test_a_missing_file_is_refused(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    assert main(["phone_log.py", str(tmp_path / "absent.bin")]) == FAILED
    assert "absent.bin" in capsys.readouterr().err


def test_boots_must_be_one_or_more(capsys: pytest.CaptureFixture[str]) -> None:
    with pytest.raises(SystemExit):
        main(["phone_log.py", "--boots", "0", str(RING)])
    assert "0 is not a number of boots" in capsys.readouterr().err
