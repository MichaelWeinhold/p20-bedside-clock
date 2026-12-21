# 18. Name the project for the bedside clock, and lead the README with its screens

- **Status:** Accepted
- **Date:** 2026-12-21
- **Issue:** #141

## Context

Issue 141 asks for a name, description and README the operator can point a job application
at, without the repository looking built for that. The findings are in issue 141's
*Scope*:

- **`p20-alarm-os` named one feature and claimed a system.** The image also has a timer,
  settings, a battery display and a low-battery light, and it is one program as `/init`
  on the vendor kernel (ADR 0002).
- **The name was used beyond GitHub**: in the kernel-log prefix
  (`pid1::kmsg::PREFIX`), in the debug `/init`'s USB gadget, in their tests, in
  `docs/manual-steps/`, `Cargo.toml`, `pyproject.toml` and the README's badge.
- **The description said alarm clock only**, and two topics contradicted ADRs:
  `initramfs` (ADR 0006) and `postmarketos` (ADR 0002).
- **The README showed the process before the product**: no picture, and a hand-kept
  status table of decisions as its first screen, two of its rows stale.

What bounds the answer:

- **Nothing is added only to impress.** Every change also serves someone running,
  reading or maintaining the project.
- **Nothing read off the phone is committed** (`.gitignore`, `checks / secrets`). A
  photo of the phone is the operator's own picture, not a device file, but none is in
  the repository.
- **`face::render` is a pure function of `Size` and `Face`.** A host render is the exact
  frame the phone draws, pixel for pixel, at the panel's 1080×2280.
- **kit ADR 0009.** A picture needs no new package if the host tooling encodes it.

## Decisions

### D1. The project is renamed `p20-bedside-clock`

The candidates, against three tests: does it say what the thing is, does it cover more
than the alarm, and does it claim more than the project does?

| Name | Says what it is | Covers more than the alarm | Claims no more than it does |
|---|---|---|---|
| **`p20-bedside-clock`** | the phone, and what it became | yes, a clock with alarms and a timer | yes |
| `p20-bedside-os` | the phone, and that it replaces Android | yes | no: one program, not an OS |
| `nightstand` | only with the description beside it | yes | yes, but it is unsearchable and generic |
| `anne-clock` | only to someone who knows the codename | yes | yes |
| `p20-alarm-os`, kept | the phone | no | no |

**`p20-bedside-clock`** passes all three. The description (D3) says that Android is
replaced, which is the interesting part, so the name does not have to.

### D2. One name everywhere, the history excepted

The rename reaches every place the name is used:

- **On the phone.**
  - `pid1::kmsg::PREFIX` becomes `<3>p20-bedside-clock: `.
  - The gadget's `manufacturer` and `serialnumber` become `p20-bedside-clock`, so the
    Mac sees `/dev/cu.usbmodemp20_bedside_clock1`.
  - Their tests change with them.
- **Procedures.** `docs/manual-steps/phone.md` greps for `p20-(alarm-os|bedside-clock)`.
  An image built before the rename may still be on the phone or be rolled back to, so
  both names must match, as ADR 0009, D3 says.
- **Repository.**
  - `Cargo.toml`'s `repository`.
  - `pyproject.toml`'s `p20-bedside-clock-tools`, and `uv.lock` with it.
  - `tests/test_check_dependencies.py`.
  - The `gh` calls in `docs/manual-steps/github.md`.
- **Outside the repository**, the operator's own step: the GitHub rename, which
  redirects the old URL. The local checkout's directory keeps `p20-alarm-os`, since the
  agent client's per-project memory is keyed on that path.

### D3. The description says what it is, what it does and how

> A bedside clock made from an old Huawei P20 Lite: the stock Linux kernel, and one
> static Rust program as `/init` in place of Android. Alarms, a timer, and powered off
> between uses.

The topics are `rust`, `embedded-linux`, `aarch64`, `musl`, `framebuffer`,
`alarm-clock`, `huawei` and `pid1`; `initramfs`, `postmarketos` and `android-device` are
not among them.

### D4. The README leads with the product, then how it works, then how it is worked

In this order:

1. **Title, one sentence, the screens (D5).** At most one badge: the pipeline's.
2. **What it does.** One compact paragraph, not a checklist: up to 12 alarms with
   weekdays, a fade-in and a chosen sound; a timer that runs a length without saving it;
   the panel lit only when touched; a suspend, then power off until the RTC switches the
   phone on for the alarm; the charge held at 80 %, and the LED blinking on a low
   battery.
3. **How it works.** The boot diagram, `alarmd` as PID 1, and `alarm-core` kept free of
   hardware.
4. **Running it on your own P20 Lite.**
5. **Development, License.**

What is hard about the phone and how the repository is worked are in the ADRs, the
kit's included, not in the README.

**No list of the status is kept by hand**: no status table in the README, and no
roadmap file. The closed issues and each ADR's `Status:` line are the only record of
it.

### D5. The screens are host renders, kept in `docs/images/` and tied to the fixtures

- **What is drawn.** The alarm, timer and settings tabs side by side, scaled to a
  third, each with rounded corners and a thin border so it reads on GitHub's light
  theme. They are about 1224×808 px and 140 KB. Each uses the same `Face` as the
  fixture tests for that screen.
- **How it is made, with no new package.**
  - An example in `alarm-core`, `screens`, renders the three frames and composes them.
    It writes raw RGBA.
  - `scripts/render_screens.py` runs it and encodes the PNG with the standard
    library's `zlib`.
  - The same run writes a 1280×640 social preview (D6).
- **How it stays current.** The script writes `docs/images/screens.sha256` beside the
  picture. It holds the hash of each fixture the picture depends on:
  - `face-sheet.txt`;
  - `face-timer.txt`;
  - `face-settings.txt`.

  A pytest compares those hashes against the fixtures. A change that re-records one of
  them fails the checks until the picture is rendered again.
- **A photo of the phone on the nightstand** can join the renders later, as the
  operator's own picture. D5 leaves room for it under `docs/images/`.

### D6. The social preview is the screens, set by hand

GitHub's social preview is uploaded only through the repository's settings page; no API
sets it. `docs/manual-steps/github.md` records the upload of D5's 1280×640 preview as
state, with how to repeat it.

### D7. The tone stays plain

- **No** badge wall, emoji bullets, marketing words ("blazing", "powerful", "modern"),
  or a "features" checklist with ticks.
- **No section addressed to recruiters.** No "skills demonstrated", no tech-stack logos.
- The README says what is on the phone and what is not, as `docs/manual-steps/` does.
  It names nothing that is only decided as built.
- It keeps the voice the docs already have: short declarative sentences, the reasons
  linked to their ADR.

## Rejected alternatives

**Keep `p20-alarm-os`.** It names one feature and says OS. *Reopens if* the rename's
on-device change proves to break a recorded procedure that the grep in D2 cannot cover.

**`p20-bedside-os`.** The project is one program on the vendor kernel. Calling it an OS
is the kind of claim D7 rules out. *Reopens if* the image grows beyond one program as
`/init`.

**A coined name such as `nightstand`.** Nobody can find it, and it needs the description
to explain it. *Reopens if* the project outgrows the P20 Lite, so the phone's name no
longer belongs in it.

**Keep the old name on the phone and rename only the repository.** The kernel log and
the gadget would carry a name that appears nowhere else. *Reopens if* a second image
lineage needs the old prefix kept.

**Photos instead of renders.** None is in the repository, and a render is the exact frame
the phone draws. *Reopens when* the operator takes one; it is added beside the renders,
not instead of them.

**Render the picture in CI and compare it pixel for pixel.** That needs `cargo` inside
pytest, or a new job, to catch what the fixture hashes already catch. *Reopens if* the
picture drifts from the screens without a fixture changing.

**Keep the status table in the README.** It is a second list of what the issues and the
ADRs record. Two of its rows had already gone stale. *Reopens if* a reader needs the
status in one place that the issue tracker cannot give.

**Pillow for the PNG.** The standard library's `zlib` writes an RGBA PNG in a few lines.
A package fails kit ADR 0009's first question. *Reopens if* the pictures need resampling
or text that the example cannot draw.

## Consequences

- **Kernel-log greps change.** Lines from images built after the rename start with
  `p20-bedside-clock: `. The manual steps match both prefixes. The recorded history keeps
  the old one.
- **The debug shell's device path is** `/dev/cu.usbmodemp20_bedside_clock1` for a debug
  `/init` built after the rename.
- **Every fixture change on the three list screens renders the picture again** in the
  same PR. The pytest enforces it.
- **The issues and the ADRs are the only place the status is kept.** No file lists it.
