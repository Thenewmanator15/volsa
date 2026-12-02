# Measurements: open in a blink

2 December 2026, on the branch `next/blink`. How soon a picture is on show when an export of
many series is opened, before this work (`8ea3d3a`, main) and after it, against the budgets of
the design (`docs/superpowers/specs/2026-12-02-volsa-open-in-a-blink-design.md`).
Requirements BL-01 to BL-15. Nothing was tuned to meet a budget, and none was moved.

## What was run

- **Machine.** As in the earlier records: Windows 11, 20 threads, 32 GB of memory, an NVMe
  disk, an NVIDIA GeForce RTX 5070 Ti. The made-up disc is on that disk. Nothing here says
  how an optical drive, a memory stick or a network share behaves.
- **Build.** `--release`, Rust 1.99.0. "After" is this branch; "before" is the tree of
  `8ea3d3a` with the same `measure_open.rs` copied into its examples, built into a target
  folder of its own. (A first comparison was made with both trees built into one target
  folder. Cargo files a workspace's libraries under names that do not depend on where the
  workspace lies, so each build took the other's: that comparison was of a build with
  itself, was seen to be when both gave the same times, and is not used here.)
- **Study.** The made-up disc of `write_phantom disc`, nobody's scan: forty series of the
  made-up body in 8,000 files, one of them 512 x 512 x 400 and the next largest an eighth of
  its voxels, laid out three ways: a folder for each series (835 MB), every file in one
  folder numbered through (835 MB), and the first of those in a compressed zip (288 MB).
- **How.** `tools/measure/open.ps1` runs `measure_open`, which opens the export through a
  session as the window does, with no window, and prints the time from asking to: the first
  slice of the series finally chosen on show (decoded, its window chosen), the finished
  index, and the 3D view of that series built. One run was made first and not counted; then
  nine of each build, a run of the one and then of the other, so that both met the same
  computer. **Warm** is the files as the run before left them in Windows' file cache;
  **cold** is every file's cached pages dropped before each run, by opening it unbuffered
  (the list of files and what the system keeps of each stay in memory). "Alone" is the export
  read through by `volsa_dicom::index` with nothing shown or decoded
  (`VOLSA_MEASURE_INDEX_ONLY`).
- **The window.** `VOLSA_REHEARSE=run.json volsa.exe DISC`, five times each build in turn, on
  the layout of a folder for each series. The session was a remote desktop one, and whether
  anyone had it on a screen was not known; frames are not paced by a screen in a rehearsal.

**The load.** Other sessions were working on the same computer. The processor was 0 to 45%
busy when looked at before each run, 2 to 26% at the middle of each set of runs. The medians
are of nine runs and the ranges are given; a difference smaller than the ranges is not one.

## Times

Milliseconds from asking for the export: the median of nine runs, and the least and the most.

### The first slice of the series finally chosen

| Layout | Files | Before | After |
|---|---|---|---|
| a folder for each series | warm | 151 (125 to 171) | 25 (20 to 33) |
| | cold | 383 (347 to 410) | 37 (23 to 50) |
| one flat folder | warm | 131 (117 to 181) | 24 (22 to 57) |
| | cold | 373 (348 to 395) | 49 (42 to 53) |
| a compressed zip | warm | 246 (224 to 272) | 68 (62 to 79) |
| | cold | 571 (492 to 642) | 388 (348 to 488) |

With the 3D view wanted, as the window starts. With none wanted the first slice came at the
same times within a few milliseconds (after, warm: 23, 24 and 70; cold: 40, 45 and 352).
In every run of either build, in all three layouts, warm and cold, the series shown first was
the series shown at the end: the 512 x 512 x 400 one.

### The finished index, and the 3D view built

| Layout | Files | Index, before | Index, after | 3D view, before | 3D view, after |
|---|---|---|---|---|---|
| a folder for each series | warm | 133 (112 to 148) | 281 (245 to 339) | 324 (297 to 344) | 220 (188 to 283) |
| | cold | 365 (330 to 397) | 488 (452 to 510) | 565 (536 to 598) | 236 (218 to 254) |
| one flat folder | warm | 116 (104 to 160) | 274 (260 to 309) | 314 (293 to 365) | 214 (197 to 244) |
| | cold | 358 (337 to 381) | 491 (470 to 522) | 551 (523 to 576) | 240 (229 to 254) |
| a compressed zip | warm | 228 (211 to 254) | 360 (335 to 787) | 435 (415 to 474) | 290 (266 to 791) |
| | cold | 557 (481 to 626) | 691 (650 to 811) | 788 (704 to 844) | 615 (562 to 731) |

With no 3D view wanted the index was finished at much the same times (after, warm: 288, 273
and 346; cold: 493, 479 and 685; before, warm: 120, 117 and 230; cold: 361, 349 and 537).

### The export read through alone

| Layout | Files | Before | After | After against before |
|---|---|---|---|---|
| a folder for each series | warm | 123 (106 to 152) | 128 (116 to 150) | 3.5% longer |
| | cold | 375 (342 to 414) | 358 (329 to 378) | 4.6% shorter |
| one flat folder | warm | 129 (105 to 136) | 115 (105 to 131) | 11.1% shorter |
| | cold | 345 (318 to 388) | 332 (305 to 367) | 3.7% shorter |
| a compressed zip | warm | 227 (209 to 253) | 214 (194 to 236) | 5.9% shorter |
| | cold | 581 (503 to 636) | 550 (493 to 648) | 5.3% shorter |

The finished index had the same digest before and after in every run: `50aa89e124288719` for
the folder for each series and for its zip, whose names are the same, and `16551646954c65d5`
for the flat folder. The digest is worked out from every study, series, slice, skipped and
refused file and document of the index.

### The window's own frames while it opens (the rehearsal's first stage)

| | Before, five runs | After, five runs |
|---|---|---|
| First slice on the screen, from the window being made | 205 to 238 | 91 to 100 |
| The volume on the card | 420 to 466 | 349 to 380 |
| Frames in the stage | 102 to 148 | 36 to 37 |
| Median frame | 0.5 to 0.8 | 7.0 to 7.8 |
| 99th frame in a hundred | 31.6 to 44.0 | 29.3 to 34.5 |
| Longest frame | 46.3 to 61.3 | 29.3 to 34.5 |
| Its longest phase | upkeep, 28.9 to 38.2 | painting, 26.5 to 31.7 |
| Frames over 16.7 ms | 2 to 3 | 3 to 4 |
| Frames over 33 ms | 1 to 2 | 0 to 1 |

## Against the budgets

- **The first slice of the series finally chosen within 0.3 s warm, in all three layouts:
  met.** 25, 24 and 68 ms at the median, and 83 ms at the most in any run, with or without a 3D
  view. Before it was 151, 131 and 246 ms:
  under 0.3 s too on this disk, where reading 8,000 headers takes an eighth of a second.
- **Within 1 s with the files dropped from the file cache: met.** 37, 49 and 388 ms at the
  median, and 496 ms at the most in any run. This is one fast disk. The zip is the slowest by
  far; why was not looked into.
- **The early pick is the final pick in all three layouts, and in every made-up study the
  tests hold: met.** In every run here; at a tenth of the size in
  `crates/volsa-app/tests/phantom_disc.rs`; and no test that opens a made-up study and says
  which series ends up on show had the series it expects changed.
- **Reading the whole export takes no more than a twentieth longer than before: met for the
  reading by itself, and missed for the moment the index is finished while a picture is being
  made.** Read alone the export took between 11.1% less and 3.5% more, and each of those
  differences is smaller than the spread of its nine runs. But in the session, as the window
  runs it, the index was finished later than before: at 281 ms where it was 133 with a
  folder for each series (2.1 times as late), at 274 where it was 116 in one flat folder
  (2.4 times), and at 360 where it was 228 in the zip (1.6 times); with the files dropped
  first, 1.3 times, 1.4 times and 1.2 times as late. The same threads that read headers are
  now sharing the processor and the disk with the decoding of the 400 slices on show and
  the building of their volume, which before did not begin until the index was finished.
  The work is the same and is done sooner as a whole: the 3D view was built at 220, 214
  and 290 ms where it was built at 324, 314 and 435. What comes later is the list of scans
  being complete, and with it the thumbnails and what was kept from the last time.
- **No frame of the window's thread is longer for it: met as to the longest frame.** The
  longest frame of the opening stage was 29 to 35 ms where it was 46 to 61, and the 99th in
  a hundred 29 to 35 where it was 32 to 44. The longest phase of
  that frame was upkeep before, where the workers' reports are taken in, and is painting
  now. One more frame in a
  run went over 16.7 ms (3 to 4 where there were 2 to 3), and the median frame is 7 ms where
  it was under 1: the stage used to be a hundred frames of an empty window waiting for the
  index, and is now 36 frames that draw a picture and hand its volume to the card.

## What follows from the times, and what they do not show

- On this computer the first slice comes after a fortieth of a second where it came after
  about a seventh, warm, which a person would hardly see; cold, after about a twentieth
  where it came after nearly four tenths. The
  design is for slower places: a disc in a drive, a download on a slow disk. None was
  measured. There the wait before was the reading of every header, and the wait now is the
  scouts and one series.
- Whether the index should be finished first and the 3D view begun after, as before, is a
  choice this work did not make differently from the design, which has the 3D view come as
  it does now. Holding the decoding back until the index is finished might meet that
  budget, and would give up the earlier 3D view; it was not tried.
- The zip's "warm" times depend on what Windows still holds of the file. In an earlier set
  of runs, not used here, the same build read the zip alone in 180 ms just after the whole
  file had been read and in 500 to 900 ms a few seconds later, before and after alike. That
  is why each run of one build is followed by a run of the other.
- Reading every file to its end before each run, to have all of the export in the file
  cache, made the runs on folders slower and uneven (the index finished at 130 to 650 ms
  before this work), most likely the virus scanner looking at 8,000 files just opened. Those
  runs are not used either.
- `measure_big` still waits for the index before it looks for the first slice, so its
  "first slice" line now says when the index was finished and the slice was there, not when
  the slice first was. `measure_open` says the first.
