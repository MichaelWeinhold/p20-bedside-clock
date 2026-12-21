# 8. Light the panel only when used, and stop a charge at 80 %

- **Status:** Proposed
- **Date:** 2026-12-21
- **Issue:** #39

## Context

The operator runs the clock on its battery and charges it now and then. The question is
how long a charge lasts, and how a charge spares the old cell. Issue 39 asks it.

The readings are ADR 0007's, taken for issue 27. Of 2283 mAh:

| State | Draw | A charge lasts |
|---|---|---|
| our `/init`, panel lit | about 350 mA, measured | about 6.5 hours |
| the ROM asleep, panel off | about 38 mA, measured | about 2.5 days |

How the phone sleeps between uses is ADR 0010's.

## Decisions

### D2. The panel is lit only while the clock is used, on the cable or off it

A press of the side button lights the panel with the time, at the backlight level the
bootloader set, for the lit time: a setting of 10, 30, 60, 120 or 300 s, 10 by default. A
touch in that time keeps it lit, and the alarm lights it while it rings. Then the panel
goes off, and ADR 0010, D2 decides how the phone sleeps. The cable changes nothing.

Under our `/init` the backlight and `fb0` blank did not reach the panel the bootloader
lit, so the display adapter takes the panel over first.

### D3. A charge stops at 80 %, and `alarmd` warns at 20 %

While the cable is in, `alarmd` lets the kernel charge until `capacity` reaches the
limit, then writes 0 to `enable_charger`; the phone then runs from USB and the battery
rests until the cable comes out. A plug-in clears the 0, so `alarmd` reads the node back
on every wake and writes it again.

- The limit is 80 %. `ChargeLimit` takes 50 to 100 %, for a setting that is decided and
  not built: 100 % is for a trip, and it also lets the gauge relearn its capacity, which a
  charge that never ends full stops.
- At or below 20 %, the time drawn carries a battery mark, and the panel shows it when
  lit; off the cable the LED blinks red (ADR 0013).
- On a `HardwareError` from the battery or the charger, `alarmd` leaves `enable_charger`
  at 1 (ADR 0007, D3).

Charging between 20 and 80 % keeps the cell away from both ends, where it ages fastest,
at the cost of 40 % of each charge.

## Rejected alternatives

**The time always on screen, dimmed at night.** It costs about 100 mA dimmed, which off
the cable empties a charge in under a day. *Reopens if* the operator keeps the phone on
the cable, or a panel mode that shows the time at a few mA turns up.

**Holding the charge between 75 and 80 % while plugged in.** It answers a phone that
lives on the cable; one charged now and then needs only the stop. *Reopens with* the
alternative above.

**Charging to 100 % every time.** It gives 40 % more time between charges, and the cell
ages faster at both ends. *Reopens* never as the default.

## Consequences

- **The panel is the largest draw while the phone is awake**, so the lit time is the
  setting that most changes how long a charge lasts.
- **The gauge does not relearn its capacity** while every charge stops at 80 %, until
  the limit's setting is built.
- **A charge stop needs the phone awake on the cable**, which ADR 0010, D2 keeps
  suspended there rather than off.
