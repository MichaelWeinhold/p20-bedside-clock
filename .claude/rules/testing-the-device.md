---
paths:
  - "tests/**"
  - "crates/**"
---

# Testing the device code

The kit's `testing.md` holds the shared test rules; this file holds what this repository
adds to them.

- **Fakes implement the same traits.** Drive `alarm-core` through a fake clock, RTC or
  vibrator, never through an adapter.
- **Build a Rust test's state in the test**; never read a file under the repository
  outside a fixture.
- **Keep every test off the phone, `adb` and `fastboot`.** A test that needs device
  output replays a recorded fixture.
- **Return `Result` from a Rust test that uses `?`** rather than calling `unwrap`.
- Rust unit tests live in a `#[cfg(test)] mod tests` beside the code they test.

Debug one Python test with `-n 0 -p no:randomly`; never raise `timeout`.
