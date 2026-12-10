# How the records work

Volsa keeps its records in the spirit of IEC 62304 and ISO 14971, so that approval for doctors
stays possible later. Certification is not a goal. The records are:

- [requirements.md](requirements.md): what Volsa must do, each requirement under a number that
  never changes or is reused, with the risks it controls;
- [risk-register.md](risk-register.md): what could mislead or harm someone, what controls it
  (naming the requirements) and how that is checked;
- [usability.md](usability.md): the use specification and the recorded checks;
- [`docs/measurements/`](../measurements/): the measurements against the designs' budgets;
- [trace.md](trace.md): for each requirement, every test, recorded check and measurement that
  shows it is met. **It is written by `cargo xtask records`; do not edit it.**

## Showing that a test meets a requirement

Put a line in the test's doc comment, directly above `#[test]` or its other attributes:

```rust
/// Shows UI-05.
#[test]
fn every_command_is_found_by_its_name_and_each_of_its_words() {
```

A test that shows more than one names them all, `/// Shows UI-05 and UI-07.` or
`/// Shows UI-05, UI-06 and UI-07.`, or on several such lines. Write the numbers as the
requirements table has them. When you rename or move the test, the line goes with it; nothing
else needs to change. Then run `cargo xtask records` and commit `trace.md` with the test.

A line that is only a tag is a record, not code: `cargo xtask check` does not count it
towards the 400 lines a source file may hold. A line that only starts like a tag, or does not
read as one, counts as any other.

A recorded check in `usability.md`, or a measurement in `docs/measurements/`, shows a
requirement by a line of its own in its entry, under the entry's heading:

```text
Shows LT-10.
```

The trace names the entry by the heading above the line; a line inside a code fence (` ``` `
or `~~~`) is never a heading. A requirement that no test, recorded check or measurement shows
is said to be so, in its place and at the end of the trace: that is allowed. Its Notes say whether it is shown another way, such as by reading the code, or is not
yet met. A test that bears on a requirement without showing it is met carries no tag; its Notes
can say so in words.

## What `cargo xtask check` holds the records to

The gate fails, naming the file and the line and saying what to do, when:

- a tag names a requirement that is not in the requirements table;
- a tag is not on a test (it must stand directly above a `#[test]` function or its attributes,
  with no blank line between);
- a line starts like a tag and does not read as one;
- a line reads as a tag with a slip in its first word (`Show UI-05.`, `Shows: UI-05`, `shows
  UI-05.`, two spaces after `Shows`, or `// Shows UI-05.` with two slashes): a word one letter
  from `Shows`, then a word shaped like a requirement's number. Such a line would otherwise be
  passed by as no tag;
- a requirement's Risk column names a risk that is not in the register;
- a risk's Control or Checked by column names a requirement that is not in the table: any word
  shaped like a number (`UI-99`, `WPF-3`) that is not a risk's (`R-…`) and not one of the few
  listed in `NOT_REQUIREMENTS` in `xtask/src/records/checks.rs`, such as the budgets `B5-B7`;
- a requirement's number, or a risk's, is used twice;
- `trace.md` is not what `cargo xtask records` would write now;
- `sbom.cdx.json` is not what `cargo xtask sbom` would write now.

Tags are read in the Rust files under `crates/` and `xtask/`, and in `usability.md` and
`docs/measurements/*.md`. The checker is in `xtask/src/records/`, a small file for each part.

## The parts list

`sbom.cdx.json`, at the root of the repository, lists every part built into the program for
64-bit Windows, as CycloneDX 1.5 JSON: each package with its version, licence, `pkg:cargo`
identifier and the checksum `Cargo.lock` gives it, and the typefaces the interface library
builds in. It comes from the same packages as `THIRD-PARTY-NOTICES.txt`. When the dependencies
change, run `cargo xtask notices` and `cargo xtask sbom` and commit both files.

## A release record

On the commit to be released, with nothing uncommitted, run `cargo xtask record`. It runs the
whole gate and, only if it passes, writes `docs/releases/<version>.md`: the version, commit and
date, how many tests passed, failed and were ignored, the requirements met and those not yet
met, the number of risks, and the parts list's count and SHA-256. Commit it. A version whose
record is there already keeps it, and the task says so before running anything: write it again
for the commit checked now only with `cargo xtask record --again`. The hand-written
`docs/acceptance-*.md` stay as they are.

## The tests that draw, on CI's Windows job

CI runs the gate on Windows as `cargo xtask check --no-gpu-tests`. The option sets
`VOLSA_NO_GPU_TESTS` for the test step, and every test of `volsa-render` and `volsa-app` that
would start a graphics device to draw on then skips its work, printing `skipped:` and why, and
passes. Windows' runners have only software graphics, on which `volsa-render`'s tests alone took
about 9 minutes (1 minute on Linux); the Linux job runs them all, on its software Vulkan driver.
Every other step and test still runs on Windows, and so do the tests in `volsa-render`'s
`gpu/tests.rs` of how a device is found and started, some of which are only for Windows.

The variable is read in `crates/volsa-render/src/testing.rs` and
`crates/volsa-app/src/testing/device.rs`; a new test that starts a device goes through the
helpers there, so that it is left out too. `cargo xtask check` with no option takes the variable
away for the test step, whatever the shell holds, and `cargo xtask record` always runs every test.

## Coverage floors

`cargo xtask coverage` measures the line coverage of each crate and fails when one is below its
floor; CI runs it on Linux, with no graphics device. The tests that draw skip their work there,
and the task has them skip it on every computer, so that a computer with a graphics card
measures what CI does. The files whose code runs only on a graphics device or with the
networks' runtime are left out of the count; they are listed in `xtask/src/coverage.rs`. A new
file of `volsa-render` whose code all needs a device goes in that list; one that also holds work
done on the processor stays counted.

`volsa-render` and `volsa-app` were first held to a floor on 5 December 2026. Measured then on
Windows, so counted, they stood at 87.37% (3,088 lines counted, the 27 files and folders that
need a device left out) and 87.33% to 87.34% over two runs (31,585 lines, nothing left out).
Their floors are those figures rounded down, less one: 86% each. The other seven crates keep
the floor of 80% they had. When a crate's coverage rises well past its floor, raise the floor
with it. CI measures on Linux, where code only for Windows is not built and code only for Linux
is; the margin of one percent is meant to cover that, and the first CI run shows whether it does.

## Tests that wait

A test that waits for a worker should wait for the report it needs, taking reports as they
come and giving up only after a patience no passing test reaches, and never for a set number
of frames or milliseconds: a busy computer is slower than any number chosen. In the unit
tests of `volsa-app`, the workers and the labeller are always promised 64 GiB of memory
(`TESTS_FREE_MEMORY` in `crates/volsa-app/src/worker/memory.rs`), so none of them turns on
what else the computer is running; a test about that figure sets its own with
`set_free_memory`, or, for labelling and plugins, gives a stand-in `Labeller`. The phantom
tests in `crates/volsa-app/tests/` and the example programs still ask the computer, and so
does every test that asks about the graphics cards.

These still wait on a clock, taking a short quiet as proof that nothing more will happen, or
count frames or askings. They pass on a busy computer today and are the ones to tighten first:

- `Bench::is_quiet` and `Bench::drain` in `crates/volsa-app/src/worker/tests.rs`: 400 ms
  without a report is taken as the workers having said all they will;
- `session.wait` for 300 ms, then nothing said: `session/annotation_tests.rs` (twice),
  `session/kept_tests.rs`, `session/views_tests.rs`; and for 200 ms in
  `session/value_tests.rs`;
- a sleep, then a look: `ui/scene/rest_tests.rs` and `ui/scene/sharpen/tests.rs` (250 ms, for
  the view to count as still), `worker/kept_saved_tests.rs` (50 ms),
  `worker/plugins_adding_tests.rs` (300 ms);
- a time held as the most a stop may take: `worker/plugins_adding_tests.rs` (800 ms),
  `volsa-plugins` `run/tests.rs` (3 s) and `helper/tests.rs` (2 s), `volsa-models`
  `tests/helper.rs` (2 s);
- a count in place of a patience: `until_quiet` in `ui/scene/sharpen/tests.rs` (2,000 frames),
  `ui/scene/rest_tests.rs` (10,000 frames for the volume to reach the card),
  `ui/document/lines/tests.rs` (200 passes), and `time_from` in `volsa-render`
  `offscreen_scene/timing_tests.rs` (1,000 askings).

The longest patience is 5 minutes, in `worker/susceptibility/tests.rs`; then 120 s in the
labelling stand-ins (`worker/labelling_stand_ins.rs`), `worker/labelling_look_tests.rs` and
`crates/volsa-app/tests/phantom_disc.rs` and `phantom_head.rs`; most others give 60 s. Other
paths in this list are under `crates/volsa-app/src/` unless another crate is named.
