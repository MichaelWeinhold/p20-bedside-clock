# The low-battery light

**State.** `alarmd` blinks `/sys/class/leds/red` through the `indicator` adapter while the
battery reads at or below 20 % off the cable; nothing on the phone is hand-made for it.
**The operator read it on the phone** under our `/init` on 2026-12-17: off the cable the
red LED blinks, and with the cable in it does not. Nothing is left to do here.
→ ADR 0013, issues 76 and 193.

⚠️ `alarmd` logs `opening the indicator` when the LED is absent at start-up and `driving the
low-battery warning` when a write fails, such as a kernel without the `timer` trigger.

**Undo.** Nothing to undo: a clear writes `brightness` 0, and the power-off turns the LED
off on its own.

The readings: [docs/device-history/phone.md](../device-history/phone.md), issue 76.
