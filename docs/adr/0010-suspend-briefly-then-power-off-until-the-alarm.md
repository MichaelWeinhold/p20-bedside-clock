# 10. Suspend for two minutes after a use, then power off until the alarm

- **Status:** Accepted
- **Date:** 2026-12-21
- **Issue:** #12

## Context

The whole project depends on the alarm waking the phone. Issue 12 asks the five
questions below; its readings were taken under the debug `/init` with the cable out. The
suspend draw under `alarmd` was read for issue 71, the off draw for issue 64 (ADR 0013).

| Question | Answer |
|---|---|
| 1. Does the RTC wake a suspended phone on time? | **Yes**, to the second, as `RTC0`, with no Android userspace |
| 2. What does it draw suspended? | **4.6 mA** under `alarmd`, with the modem booted and its radio off (ADR 0012); about 53 mA with the modem unbooted; about 336 mA with the panel lit |
| 3. Do the side button and a plug-in wake it? | **Both do**: the power key on `GPIO23`, a plug-in on `GPIO29` |
| 4. Can the RTC switch on a powered-off phone? | **Yes**, through a `CLOCK_POWEROFF_ALARM` timer; not through `wakealarm` |
| 5. Which Android pieces are missing? | **None that a suspend needs.** Deep sleep needs the modem booted, which ADR 0012 does without Android |

Powered off, the phone draws about 1.2 mA. On ADR 0008, D3's band from 80 to 20 % of
2283 mAh, that is about 7 weeks off, against about 12 days suspended, before what the
uses themselves draw.

## Decisions

### D1. The RTC wakes a suspend, through `wakealarm` and `/sys/power/state`

Arming is `echo 0`, then `echo <epoch>` to `/sys/class/rtc/rtc0/wakealarm`; suspending is
`echo mem > /sys/power/state`, which returns after the wake. These are the `WakeAlarm`
and `Suspend` adapters of `docs/ARCHITECTURE.md`. `charge_wakelock` does not stop a
direct `echo mem`, so the cable needs no special case to suspend.

### D2. After a use, the phone suspends for two minutes, then powers off

When the panel goes off — a press of the side button, or the end of ADR 0008, D2's lit
time — the phone suspends, and a two-minute window starts. A press in the window lights
the time at once and ends the window; the next one starts when the panel goes off again.
The window does not run while the panel is lit. When it ends without a press, the phone
powers off. A press on a phone that is off boots it, and the time shows once `alarmd`
draws it. The two minutes are a default, changed by a setting.

The operator keeps the power-off although a suspend draws only 4.6 mA: off, the phone
draws about a quarter of that, and the boot to the time is accepted for it.

Off the cable, it stays suspended only **while an alarm rings or is snoozed, or is due
within two minutes of the window's end**, since the phone would be switched on again at
once (D3). The RTC wakes the suspend for it, and the window starts again after it.

**A running timer holds the phone suspended as a snooze does**, with the RTC armed for
the earlier of its end and the snooze's. A timer lives only in memory, and D3 arms the
PMU for alarms alone, so a power-off would lose it.

**On the cable, the phone stays suspended** when the window ends, with the RTC armed for
the next alarm, and ADR 0008, D3's charge stop keeps running. A power-off on the cable
boots our `/init` again within about 75 s, as `BR_POWEROFF_CHARGE` (issue 53), so it
would boot again after every window. `alarmd` reads the cable from the battery's
`status`, and stays suspended when it cannot read it.

**With the settings screen's power-off toggle off, it stays suspended** when the window
ends, as on the cable, with the RTC armed for the next alarm. The toggle is on by default
and kept in the record (ADR 0011, D2).

### D3. A power-on alarm is armed before every power-off

The phone is switched on **two minutes before the alarm**, so it is booted and waiting
when the alarm rings. `alarmd` creates a `timerfd` of `CLOCK_POWEROFF_ALARM` (12), sets
it with `TFD_TIMER_ABSTIME` to 60 s before the next alarm in UTC, then powers off with
`reboot(2)`, as PID 1. The kernel arms the PMU 60 s before that target, 120 s before the
alarm; for a target less than 60 s away it arms 15 s after the call. With no alarm armed,
it powers off with none.

`wakealarm` is never what powers the phone on: `hisi_rtc_shutdown` clears the PMU's alarm
unless the power-off alarm is enabled.

### D4. The boot reads why it started

`/proc/cmdline` carries `normal_reset_type=BR_POWEROFF_ALARM` on a boot by the alarm. Then
`alarmd` waits for the alarm's minute and rings. On any other boot it shows the time, as
for a press; a plug-in to a phone that is off boots it as `BR_POWEROFF_CHARGE`. Either way
it needs the alarms from before the power-off, which `reserved4` keeps (ADR 0011).

### D5. Sleep needs no Android, and ADR 0002's kiosk stays rejected

A suspend, a wake from the RTC and a power-on from it all work without Android's
userspace, and so does deep sleep once `alarmd` boots the modem (ADR 0012). ADR 0002's
reopening condition for the Android kiosk is not met.

## Rejected alternatives

**Suspending whenever the phone is not in use.** A press always shows the time at once,
at 4.6 mA: about 12 days on the band from 20 to 80 %. The operator chose the power-off's
quarter of that draw over the instant time. *Reopens if* the operator finds the boot to
the time a nuisance in use.

**Powering off as soon as the panel goes off.** It saves the window's few mAh, and turns
every glance into a cold boot: the debug `/init` started 12.47 s in on the kernel's clock,
after bootloader stages the command line puts at 13.3 s, with the unlocked bootloader's
warning on screen. *Reopens if* a boot to the time drawn takes under 3 s.

**Powering off on the cable as off it**, so that the cable changes nothing. A power-off on
the cable boots our `/init` again within about 75 s, so the phone would boot after every
window, each time behind the unlocked bootloader's warning. *Reopens if* a power-off on
the cable is read to leave the phone off until a press or the alarm.

**Arming `wakealarm` before a power-off.** Read not to switch the phone on, and the
kernel's source says why. *Reopens if* the kernel changes.

**Stripped Android with a kiosk clock app**, ADR 0002. *Reopens if* both the power-off
and the suspend fail in use.

## Consequences

- **A press after the window is a cold boot**: `/init` starts about 26 s after the press,
  behind the unlocked bootloader's warning, and the time shows once `alarmd` draws it.
- **ADR 0008, D3's charge stop keeps running on the cable**, since the phone stays
  suspended there (D2).
- **Opening `/dev/fb0` after a suspend panicked the kernel**, so `alarmd` holds it across
  every suspend, as it holds it for life.
- **Every boot starts the modem and writes its `modemnvm` partitions** (ADR 0012, D3), and
  the phone boots several times a day.
