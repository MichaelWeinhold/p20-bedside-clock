# 2. Boot the vendor kernel, and replace everything above it with one program

- **Status:** Accepted
- **Date:** 2026-12-21
- **Recorded with:** the bootstrap, issue 1.

## Context

The goal is a phone that does one thing: show the time, ring an alarm, and otherwise
sleep. The Huawei P20 Lite (`anne`) runs a HiSilicon Kirin 659, for which there is
essentially no public hardware documentation. The display panel, touchscreen,
power-management IC, charger, RTC and audio each need a driver.

The image of the ROM already on the phone carries a kernel that drives all of that
hardware, and its source is published under the GPL (ADR 0004).

## Decision

**Keep the vendor kernel and replace the userspace.** The image is the existing kernel,
which runs one static Rust binary, `alarmd`, as `/init` on `system` (ADR 0006). It:

- draws the clock to the framebuffer, `/dev/graphics/fb0`,
- reads touch and buttons from `/dev/input/event*`,
- arms the wake alarm on `/dev/rtc0`, suspends, and powers off between uses (ADR 0010),
- rings through the speaker (ADR 0015) and the vibrator.

Only `system` is written, and `kernel` stays stock, so recovery and fastboot stay intact
and the `system` backup restores the phone.

## Rejected alternatives

**An operating system from scratch, on bare metal.** Every driver would be reverse
engineered from an undocumented SoC — months to years before a pixel is lit. *Reopens
if* a mainline-Linux port for the Kirin 659 appears that covers display, touch, RTC and
suspend, which would make the vendor kernel the thing to replace instead.

**Stripped Android with a kiosk clock app.** Easy, and it works, but it keeps the
Android userspace whose removal is the point, and it is not a smaller or more
understandable system. *Reopens if* an alarm cannot ring without Android's userspace.

**postmarketOS as the base.** It would bring a maintained userspace and tooling, which
the single program replaces anyway, and it has no `huawei-anne` port (ADR 0004).
*Reopens* only the choice of kernel, under ADR 0004; the single-program userspace stands
either way.

## Consequences

- **Audio is the hardest part.** Kirin audio runs through a DSP that needs firmware and
  mixer routing which Android's audio HAL normally sets up; ADR 0015 replays it.
- **There is no serial console.** A boot that fails is a black screen; ADR 0009 gives the
  debug image a serial shell over USB and keeps the kernel log in pstore.
- **The alarm depends on the RTC waking the phone**, from suspend and from power-off
  (ADR 0010).
