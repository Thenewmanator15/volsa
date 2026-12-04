# Measurements: frames in the real window

Shows ST-01 and ST-07.

How long the frames of Volsa's own window take, by stage of a fixed rehearsal, against the
budgets of the design (`docs/superpowers/specs/2026-12-02-volsa-stage-design.md`, part 1,
"Stopwatch"). This is the first reading, taken on the night the stopwatch was built, and it
was taken in poor conditions, said plainly below. It measures; nothing was tuned to meet a
budget.

## What was run

- **Build.** `--release`, Rust 1.99.0, branch `next/watch` at `f69e32f`.
- **Machine.** Windows 11, 20 threads, 32 GB of memory, an NVMe disk. The window drew with the
  card that names itself **NVIDIA GeForce RTX 5070 Ti**, on Vulkan, which Volsa chooses itself
  on this computer. The screen is 3840 by 2160 at 160 Hz and 200%.
- **Study.** Made up by `write_phantom` and nobody's scan: `write_phantom ct FOLDER 600`, a CT
  of 512 x 512 x 600 in Hounsfield units, with the small made-up ball study written into a
  folder inside it (`write_phantom FOLDER/ball`) so that there is another series to show. Volsa
  opened the CT itself, as the most detailed series; the file says 512, 512, 600.
- **How.** From Git Bash, five times one after another:
  `VOLSA_REHEARSE=run.json volsa.exe FOLDER`. A rehearsal's window is 1440 by 900 points
  (2880 by 1800 pixels here), with the rail and the tab panel open, and reads and writes none
  of Volsa's kept files.

## The conditions, which were poor

- **Other builds were running the whole time.** Two other sessions were compiling and testing
  on the same computer; every processor thread was busy (100% when looked at, sixteen compiler
  processes). A window's thread that loses the processor loses a time slice of about 16 ms, in
  whatever phase it happens to be in. The table shows exactly that: frames of 15 to 30 ms
  whose longest phase is now the panel, now the bars, now painting. They are the other builds,
  not a slow part of Volsa, and they are in the figures all the same.
- **The screen was locked.** The window was made, drawn and given to the card, but shown to
  nobody, and its frames were not paced by the screen: they came about 3 ms apart, where a
  shown window's would come 6.25 ms apart. Each frame's own time on the window's thread is
  measured the same way either way, but the card was given frames faster than a person's
  screen would ask for them, and nobody watched.
- **The window's thread only.** A frame here is the work of the window's thread from the start
  of its logic to the end of painting, without the wait for the screen. How long the card then
  takes to draw what it was given is not in it.

So: a first reading. It should be taken again on a quiet computer with the screen unlocked
before any budget is called met.

## What the five runs gave

Times in milliseconds. The first slice was on the screen after 115 to 1,415 ms (115, 135, 154,
361, 1,415) and the volume on the card after 1,119 to 2,543 ms (1,119, 1,266, 1,426, 1,437,
2,543), both counted from the window being made.

| Stage | Frames | Median frame | 99th frame in a hundred, each run | Worst frame, each run | Frames over 16.7 ms, each run | Frames over 33 ms, each run | The worst frame's longest phase, each run |
|---|---|---|---|---|---|---|---|
| open the scan | 158 to 825 | 1.2 | 27.6, 25.6, 65.4, 49.6, 48.6 | 66, 151, 227, 62, 78 | 16, 15, 11, 11, 11 | 3, 1, 7, 4, 5 | painting 62; painting 146; uploads 226; painting 57; uploads 76 |
| step through the slices | 600 | 1.5 | 24.5, 7.4, 17.5, 10.9, 13.7 | 29, 21, 29, 24, 26 | 14, 2, 8, 2, 3 | 0, 0, 0, 0, 0 | pictures 27; panel 20; pictures 27; pictures 23; painting 26 |
| change the window | 120 | 1.3 | 10.1, 5.0, 20.6, 23.4, 15.8 | 11, 8, 23, 30, 17 | 0, 0, 3, 2, 1 | 0, 0, 0, 0, 0 | pictures 10; painting 8; painting 23; painting 29; panel 16 |
| move the pointer over a slice | 61 | 1.1 | 16.1, 17.3, 31.1, 29.2, 4.3 | 16, 17, 31, 29, 4 | 0, 1, 4, 4, 0 | 0, 0, 0, 0, 0 | painting 15; bars and rail 16; panel 27; painting 29; painting 3 |
| show the 3D view alone | 168 to 240 | 1.1 | 6.8, 25.1, 9.6, 14.1, 10.2 | 13, 38, 23, 34, 16 | 0, 7, 1, 1, 0 | 0, 1, 0, 1, 0 | pictures 11; pictures 37; bars and rail 22; painting 34; bars and rail 15 |
| turn the 3D view | 120 | 1.4 | 19.0, 10.6, 16.3, 13.8, 9.4 | 20, 15, 29, 55, 11 | 4, 0, 1, 1, 0 | 0, 0, 0, 1, 0 | panel 19; painting 14; pictures 28; pictures 54; panel 10 |
| let the 3D view come to rest | 183 to 238 | 1.1 | 9.8, 8.2, 9.7, 14.6, 7.7 | 13, 14, 11, 16, 20 | 0, 0, 0, 0, 2 | 0, 0, 0, 0, 0 | painting 13; painting 14; bars and rail 10; pictures 14; panel 19 |
| show the planes | 181 to 217 | 1.2 | 5.5, 8.5, 6.9, 23.1, 9.3 | 7, 9, 24, 27, 15 | 0, 0, 1, 3, 0 | 0, 0, 0, 0, 0 | pictures 5; pictures 7; painting 23; painting 26; panel 14 |
| move the pointer over each plane | 181 | 1.3 | 6.2, 8.0, 8.0, 21.6, 22.5 | 7, 8, 9, 29, 29 | 0, 0, 0, 2, 8 | 0, 0, 0, 0, 0 | painting 6; painting 7; painting 9; pictures 27; painting 29 |
| move the position on each plane | 184 | 1.4 | 26.9, 24.0, 27.4, 26.5, 12.5 | 34, 32, 28, 32, 16 | 7, 8, 10, 6, 0 | 1, 0, 0, 0, 0 | painting 33; pictures 23; bars and rail 26; painting 31; pictures 14 |
| show the slices again | 175 to 204 | 1.2 | 7.8, 19.6, 12.0, 19.4, 12.8 | 13, 20, 21, 23, 16 | 0, 3, 1, 2, 0 | 0, 0, 0, 0, 0 | painting 13; painting 19; painting 20; pictures 14; painting 15 |
| show another series | 4 to 13 | 1.2 | 5.9, 80.6, 138.6, 5.4, 79.8 | 6, 81, 139, 5, 80 | 0, 1, 1, 0, 1 | 0, 1, 1, 0, 1 | uploads 4; uploads 79; uploads 137; uploads 4; uploads 78 |
| show the first series again | 180 to 200 | 1.3 | 68.6, 71.9, 29.0, 85.8, 40.6 | 223, 123, 57, 114, 76 | 12, 11, 11, 15, 12 | 6, 4, 2, 6, 2 | uploads 221; uploads 71; uploads 55; uploads 113; uploads 40 |

The median frame, 1.1 to 1.5 ms in every stage of every run, is the figure the other builds
disturbed least.

## Against the budgets

The design's budgets are for this made-up CT on a discrete card: a step through slices, a
window change and a pointer move each under 8 ms on the window's thread at the 99th frame in a
hundred; and no frame over 33 ms anywhere in the rehearsal once the scan is on the card.

| Budget | Measured, five runs | Met? |
|---|---|---|
| A step through slices under 8 ms at the 99th frame | 24.5, 7.4, 17.5, 10.9, 13.7 | **Not met** (met in one run of five) |
| A window change under 8 ms at the 99th frame | 10.1, 5.0, 20.6, 23.4, 15.8 | **Not met** (met in one run of five) |
| A pointer move over a slice under 8 ms at the 99th frame | 16.1, 17.3, 31.1, 29.2, 4.3 | **Not met** (met in one run of five) |
| A pointer move over the planes under 8 ms at the 99th frame | 6.2, 8.0, 8.0, 21.6, 22.5 | **Not met** (met in three runs of five, by 0.002 and 0.027 ms in two of them) |
| The position moved on a plane under 8 ms at the 99th frame | 26.9, 24.0, 27.4, 26.5, 12.5 | **Not met** (in no run) |
| No frame over 33 ms once the scan is on the card, the stages from the slices to "show the slices again" | 1, 1, 0, 2, 0 such frames | **Not met** (met in two runs of five) |
| The same, with another series shown and the first shown again | 7, 6, 3, 8, 3 such frames | **Not met** (in no run) |

No budget is met by this reading. For the first six rows the reading cannot say whether Volsa
or the other builds is why: the frames that break them are single lost time slices in no one
phase, and the usual frame is a sixth of the budget. An earlier run the same night, of the same
timing code before the script's rests were made to last by the clock, happened on a quieter
moment and had every one of those stages inside its budget (99th frames of 2.5, 2.0, 2.8, 1.8
and 3.5 ms, and no frame over 16.7 ms from the slices to "show another series"); it is said
here for what it suggests, and is not a measurement of this build. The last row is Volsa's
own, and is the same in every run: see below.

## What was slow, and in which phase

Listed, not fixed.

1. **Handing a volume to the card stalls the window: uploads, and painting.** Every run has
   frames of 57 to 227 ms while the CT goes onto the card, as it opens and again when the first
   series is shown again, and in three runs of five a frame of about 80 to 140 ms as the other
   series goes on. The longest phase of each is uploads (where a volume's texture is made on
   the card and its slabs are handed over) or painting (the frame's own hand-over to the card,
   which carries what was queued in it). One to seven frames over 33 ms each time the
   600-slice scan goes to the card. This is
   what the design's part 2 lists for later as "uploads filled by workers into staging
   buffers".
2. **Moving the position on a plane was the slowest of the pointer stages in four runs of
   five**: six to ten frames in 184 over 16.7 ms, where the same pointer moved without the
   button held had none in three runs. The long frames are in no one phase (painting, pictures,
   bars), so this reading cannot say why. Moving the position gives the workers something to do
   each frame, and on a computer with no thread to spare that may be all it is. To be looked at
   on a quiet computer.
3. **Showing the 3D view alone** had a frame of 34 to 38 ms in two runs, once in pictures and
   once in painting. The scene waits for the card when it times a full picture, which is in
   the pictures, and which the design lists for later as "timing the card without waiting for
   it". Under this load it cannot be told from a lost time slice.

What the review of 2 December expected and this reading did not show: the value under the
pointer on a plane is read from a volume that has been put away on disk, and that stage's
frames were among the quickest (99th frame 6.2 to 8.0 ms in three runs, the worst frames in
painting). Whether the volume had been put on disk by then was not checked; if it had, its
file had just been written and would still be in Windows' own memory. A scan read back from
a cold disk was not tried.

## What this does not show

- Anything on a quiet computer, or with the screen on. Both are still to be done.
- The card's own time: a frame the card took long to draw, after the window's thread had
  handed it over, is not in these figures.
- Another card, another window size, a real scan, a compressed one, or a scan from a zip.
- A person's hand: the script's pointer and actions go through the same code as a person's,
  but at one step a frame, far faster than a hand.

## To run it again

```text
cargo run --release -p volsa-app --example write_phantom -- ct FOLDER 600
cargo run --release -p volsa-app --example write_phantom -- FOLDER/ball
VOLSA_REHEARSE=timings.json target/release/volsa FOLDER
```

With nothing else heavy running, the screen unlocked and the window left in sight. If the
window fails with "Failed to create surface", set `WGPU_BACKEND=vulkan`. The file is JSON: for
each stage `frames`, `lasted_ms`, `median_ms`, `p99_ms`, `worst_ms`, `over_16_7_ms`,
`over_33_ms`, `worst_phase` and `worst_phase_ms`, with `first_slice_ms`, `on_card_ms`, the
scan's dimensions and the adapter's name.

## Second reading: the finished work, on a quiet machine

Later the same day, with every part of the stage and the lit 3D view merged (`19e12e8`), no
other build running, the same made-up CT of 512 x 512 x 600 and the same card. Three runs. The
screen may again have been locked, so these are the times of the window's own thread, which
is what the budgets are about, and say nothing of when a frame reached the screen.

First slice shown after 473, 80 and 97 ms (the first run read the files cold); the whole scan
on the card after 834, 423 and 473 ms.

| Stage | Median ms | 99th in a hundred, each run, ms | Worst, each run, ms | Frames over 16.7 / 33 ms, all runs | The worst frame's part |
|---|---|---|---|---|---|
| open the scan | 5.9 | 8.3, 31.0, 40.3 | 38.8, 31.0, 40.3 | 10 / 2 | painting |
| step through the slices | 0.6 | 0.9, 0.9, 0.9 | 1.1, 2.0, 1.5 | 0 / 0 | painting |
| change the window | 0.6 | 1.1, 0.7, 0.7 | 1.5, 0.7, 0.8 | 0 / 0 | painting |
| move the pointer over a slice | 0.5 | 0.7, 0.7, 0.7 | 0.7, 0.7, 0.7 | 0 / 0 | painting |
| show the 3D view alone | 0.5 | 0.9, 1.1, 2.0 | 3.0, 1.9, 3.0 | 0 / 0 | painting, pictures |
| turn the 3D view | 0.7 | 1.0, 1.0, 1.0 | 1.1, 1.1, 1.2 | 0 / 0 | painting |
| let the 3D view come to rest | 0.6 | 1.0, 0.9, 0.8 | 1.4, 1.0, 1.1 | 0 / 0 | painting |
| show the planes | 0.6 | 0.8, 1.3, 0.8 | 1.6, 1.7, 1.7 | 0 / 0 | painting |
| move the pointer over each plane | 0.6 | 0.7, 0.8, 0.8 | 0.8, 1.1, 0.8 | 0 / 0 | painting |
| move the position on each plane | 0.7 | 1.3, 0.9, 1.3 | 1.3, 0.9, 1.7 | 0 / 0 | painting |
| show the slices again | 0.5 | 0.7, 0.6, 0.6 | 1.2, 1.1, 1.1 | 0 / 0 | painting |
| show another series | 2.4 | 2.6, 2.5, 2.6 | 2.6, 2.5, 2.6 | 0 / 0 | painting, uploads |
| show the first series again | 2.0 | 8.9, 9.0, 13.6 | 28.6, 25.6, 30.1 | 3 / 0 | painting |

Against the budgets:

- **A step through the slices, a window change and a pointer move under 8 ms at the 99th
  frame in a hundred: met in every run**, by a wide margin (all under 2 ms), as are turning
  the 3D view, letting it sharpen and moving over the planes.
- **No frame over 33 ms once the scan is on the card: met in every run.** Going back to the
  first series sends it to the card again, and its worst frame there was 26 to 30 ms.
- **While a scan goes to the card, not met:** two frames in three runs took over 33 ms (the
  worst 40 ms), all of it in painting, which is where the graphics library clears a whole
  texture the first time any of it is written. That is the one stall left that a person
  could notice, and it is the next thing to take out: keeping a scan on the card when
  another is shown would also spare the second sending.

The first reading above was taken while five builds ran; its misses outside opening a scan
do not appear here.
