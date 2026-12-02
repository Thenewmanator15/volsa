# Open in a blink: a picture before the export has been read through

2 December 2026. Asked for by the owner ("Build open in a blink next"), the second of the four
"wow" candidates after [lit 3D](2026-12-02-volsa-lit-3d-design.md). The promise made for it:
drop a disc or a zip, a picture in under a second, the best scan picked for you, sharpening as
it loads.

## Why

A single series already shows its first slice 0.04 to 0.5 s after it is opened
(`docs/measurements/2026-10-30-large-scans.md`). What a person brings from a hospital is not
one series: it is a disc or a download of dozens of series in thousands of files. Volsa reads
the header of every one of those files before it shows anything, because the series to open
is chosen when indexing ends (`Action::IndexDone`, `open_best`). The wait grows with the
export, and on a slow drive or a cold cache it is long. The window is free all that time, but
it is empty.

The series that will be chosen is nearly always knowable after reading a few dozen headers.
So: find it first, read it first, show it, and read the rest behind the picture.

## What a person sees

- They drop a folder, a zip or a drive on the window. At once the window says what is being
  opened.
- Within a blink the most detailed scan is on the screen at its middle slice, and can be
  scrolled, windowed and turned. The list of scans fills in beside it while the rest is read.
- The 3D view comes as it does now: a rough volume first for a long series, then full detail.
- If reading the rest turns up a more detailed scan after all, and the person has not yet
  touched anything, the picture changes to it once, when reading ends. If they have touched
  anything, what they see is left alone.
- A scan they looked at last time (a kept place) still comes back as it does now, in place of
  the early pick, by the same rule.

## How it works

Three changes, each small.

1. **Likely best first** (`volsa-dicom`, `index`). Where a source can say its names and give
   readers of its own (folders and zips do), indexing begins with a scouting pass: the header
   of the first file of each folder, and of a few files spread evenly through any folder too
   large to be one series. From the scouts it estimates each stretch of files (files in the
   stretch x rows x columns, for stretches that could be a volume by the rule `best_series`
   uses) and reads the largest stretch whole, on the threads indexing already uses. It says
   progress as soon as that stretch is read, naming the series it read on purpose
   (`Index::read_first`). Then it reads everything else in name order as now. A scout's
   header is kept, not read twice. The number of scouts is bounded, so the pass costs a few
   dozen small reads however large the export.
2. **The same index whatever the order.** Today a series is described from the first of its
   headers to arrive, and its files are listed in arrival order, so reading in another order
   could change the index. The finished index is made independent of reading order (a
   series' files are taken in name order when it is put together), and `read_first` is empty
   in it. A test reads the same made-up exports in name order, reversed and shuffled and
   asks for equal indexes.
3. **Open early** (`volsa-app`, the reducer). On progress that names `read_first`, with the
   first viewport free and that series one `first_to_open` would accept, the reducer selects
   it as `IndexDone` does now, and remembers that it did (`opened_early`). Anything the
   person does to a viewport forgets it. At `IndexDone`, what was shown last time, or a
   better series, takes the first viewport only if `opened_early` is still remembered;
   otherwise nothing changes. The series opened early may gain slices when indexing ends:
   the rebuild that `IndexDone` already does covers that.

Nothing is drawn differently and nothing new is held in memory. The window's thread does no
new work: progress reports are paced as they are now.

A source that cannot say its names (none of today's, but the trait allows it) is read in
turn as now and opens its series at `IndexDone` as now.

## Budgets

Measured on a new made-up disc from `write_phantom` (about forty series in some eight
thousand files, one plainly the most detailed, laid out three ways: a folder for each
series, one flat folder, and a compressed zip), with `measure_big` and the stopwatch's
rehearsal, on the machine of the earlier measurements, and recorded in `docs/measurements/`
with the reading before the change beside it:

- the first slice of the series finally chosen within 0.3 s of opening, warm, in all three
  layouts; within 1 s with the files dropped from the file cache;
- the early pick is the final pick in all three layouts and in every made-up study the
  tests already hold;
- reading the whole export takes no more than a twentieth longer than before;
- no frame of the window's thread is longer for it (the rehearsal's opening stage).

## Approaches considered

- **Show whatever is best so far at every report.** Needs no scouting, but the picture
  would jump from series to series as better ones arrived, and a series would be shown
  while still a few slices long. Not chosen.
- **Read the disc's own list (`DICOMDIR`).** One read tells every series and its files,
  which is what it is for, and it is the only cheap answer for a flat folder on an optical
  drive. But Volsa has never trusted or even read that file, it is often missing from
  downloads and zips, and it can disagree with the files. Not now; it can later give the
  scouting pass its stretches without changing anything else here.
- **Scout, read the likely best first, open early (chosen).** Works for folders and zips
  alike, reads only files Volsa already reads, and the worst a wrong guess costs is the
  wait there is today.

## Safety and quality

- The early pick is a matter of order only. Every header is still read, the finished index
  is the same as before to the byte, and the series open when reading ends is the one the
  existing rule chooses unless the person has taken over. Tests hold each of those.
- Requirements (numbered `BL`), each with its test: the finished index does not depend on
  reading order; `read_first` names a series only when its stretch was read whole and is
  empty in the finished index; the scouts are bounded; a scout is not read twice; a source
  without names behaves as before; an early pick is opened only into a free first
  viewport; a touch forgets the early pick; `IndexDone` replaces an untouched early pick
  by a kept place or a better series and leaves a touched one; opening another export
  while the first is being read shows nothing of the first.
- Risk register: a picture that changes under the person (it changes once at most, and
  never after a touch); a less detailed scan opened and taken for the best (replaced when
  reading ends unless touched; the list of scans is complete either way); a series shown
  before all its slices are known (the slice count and the 3D volume are rebuilt when
  reading ends, as they already are).
- Usability file: whether a first-timer sees the picture before they look for a button.
- Made-up data only in tests, documents and measurements, as always.

## As built

Added on 2 December 2026 by the builder, where the work differs from what is written above.
The requirements are BL-01 to BL-15 and the times are in
`docs/measurements/2026-12-02-open-in-a-blink.md`.

- **The early pick is opened on a report of its own, not on the progress report.** A worker
  says `OpeningAction::ReadFirst` with the number of the export, just after the report that
  names the series. A report of progress carries no number, so one already on its way when
  another export is opened could not be told from the new export's; the reducer would have
  opened a series of the export just left. `Index::read_first` is as designed, and it is the
  worker that reads it.
- **Every report of an index carries the number of its export.** Found in checking the build:
  the index so far, that it is finished and that it failed carried no number either, as
  before this work, so the list of an export just left could be taken for the new one's and
  a series of it opened. A worker now marks each with its export (`OpeningAction::Of`), and
  the reducer takes in only what is said of the export being opened.
- **The end of a reading is one step for the workers.** Found in checking the build, by tests
  that failed now and then: a worker looked for the source, found none, and then looked for
  the series read first; if the reading ended between the two looks it found neither, the
  volume being built failed, and nothing asked for it again. The source is now held while
  the series read first is looked for, and the end of a reading (`Shared::end_reading`)
  swaps the one for the other while holding it.
- **A series shown early that gains slices is let go of, not rebuilt.** The design left this
  to the rebuild at `IndexDone`, which was enough while nothing could be decoded before then.
  Now slices are decoded early, and a slice decoded under one listing must never be shown
  under another. A worker that sees the series listed differently drops everything made of it
  and reads no more of it; no viewport shows it until the reading ends. The index also names
  a series only when its stretch is whole folders or that series alone, so this should be
  rare. The rebuild at `IndexDone` is now skipped for the series read first, which would
  otherwise have its 3D view started again under the person's hands.
- **Only the series read first can be decoded before the reading ends.** Any other series
  chosen meanwhile waits for the end, as it did.
- **The rest is taken in as it is read, not after.** Before, the threads were all waited for
  and progress was said only once every header had been read, so the list could not fill
  while the rest was read. A file that cannot be read still ends the reading with its error;
  files after it by name may have been listed by then.
- **A touch is what the person does to what is shown**, not only to a viewport: turning or
  cutting the 3D view, moving a plane, measuring, opening labels or a document and starting
  work on the series count too.
- **The window names nothing while it opens.** It says "Opening your scans", not what is
  being opened: a folder is often called after the patient.
- **One budget is missed as the window runs.** Read by itself the export takes no longer.
  With the picture being decoded meanwhile, the index is finished 1.2 to 2.4 times as late
  on the made-up disc; the 3D view is built sooner. See the measurements.
