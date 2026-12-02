# The stage: what Volsa is built on next

2 December 2026. Volsa 0.8.0 plus the unreleased speed work (`24ed44a`).

## Why

Volsa draws one scan well. Three read-only reviews on 2 December (what the code does today,
where the window can still wait, and what people ask of viewers like it) agree on what stands
between that and a viewer people keep:

- **People.** What patients, students and researchers ask for most, and free viewers do
  worst, is looking at two scans together: an old scan beside a new one, a map over the
  anatomy it was worked out from. Next come colour, sharing a picture or a scan without a
  name on it, and planes at any angle.
- **Speed.** The window is quick, but nothing shows it stays quick. No frame is timed in the
  real window, no budget is held by a test, and a few paths still read a disk or wait for
  the card on the window's own thread.
- **Shape.** Everything is built round one scan in use: one volume kept, one on the card,
  one drawn. Comparing, overlaying and colouring all need more than one, drawn together.

So the next work is a foundation first, then features that are small because the foundation
is there.

## Goals

1. The window never waits. Its thread reads no disk, waits for no card and does no work that
   grows with the scan. This is measured in the real window and held by budgets.
2. More than one scan is on the graphics card at once, each on its own grid, all drawn in
   the one space of the patient by the shaders, as labels already are.
3. Every feature that draws is a few numbers handed to a shader, never a picture made on the
   processor.

## Not goals

- Diagnosis, findings, or anything that says what a scan means. A colour, an overlay or a
  difference is a way of looking, and the window says so where it could be read as more.
- A workstation's tool list. Each feature must pass the test the redesign set: someone who
  has never seen Volsa finds it and uses it unaided.
- Mac and Linux builds, whole-body joining and new models. They are parked elsewhere.

## The stage

Three parts, built in this order.

### 1. Stopwatch

Every frame of the window is timed on its own thread, by phase (taking in reports, the rail,
the pictures, the panel, handing work to the card). The last few hundred frames are kept in
a ring: the usual frame, the worst, how many were over 16.7 ms and over 33 ms, and for the
worst what phase it was in.

- A **rehearsal**: Volsa started with `VOLSA_REHEARSE` plays a fixed set of actions on the
  study it was given (step through slices, turn the 3D view, move the pointer over the
  planes, change window, change series), writes the timings as JSON and closes, as
  `VOLSA_CAPTURE` does for a picture.
- **Budgets** for a made-up 512 x 512 x 600 CT on a discrete card: a step through slices,
  a window change and a pointer move each under 8 ms on the window's thread at the 99th
  frame in a hundred; no frame over 33 ms anywhere in the rehearsal once the scan is on the
  card. Recorded in `docs/measurements/`, and run by hand before a release until GitHub's
  runners can hold them.
- A quiet **speed line** a person can switch on from the search, for reports of slowness.

### 2. Never wait

What the review of 2 December found on the window's thread, each fixed so that it cannot
come back:

- The value under the pointer on a plane, and a click in 3D, read a volume that has been put
  away on disk since `e4f5ceb`. Both read in place or on a worker; the window's thread never
  brings a slab back.
- A slice's three automatic windows are worked out once, from one count of its values, and
  remembered, not again on every step.
- While an export is indexed the list is not rebuilt for every 32 files.
- A card that refuses a volume has its smaller copy made by a worker.
- A slice already decoded for the volume being built is shown from it.

Later, once the stopwatch can show the gain: uploads filled by workers into staging buffers
(labels are sent whole in one frame today), timing the card without waiting for it, and the
window's latency setting.

### 3. Several scans on the card

Today `VolumeStore` keeps one volume and the card holds one. This part replaces "the one"
with a small set and a ledger:

- **A ledger of the card's memory**: what each volume, label set and curve holds, what the
  card has left, and one rule for what gives way (least recently shown first, never the scan
  on show). One place answers "is there room", and one place handles a refusal.
- **A set of volumes on the card**, each with its own placement in the patient. Going back
  to a scan shown a moment ago costs nothing: it is still there.
- **A second layer in the slice and plane shaders**: the point of the patient a pixel shows
  is already known; the shader reads a second volume there through that volume's own
  placement, as it reads labels on their own grid, and lays it over the first with a colour
  table, a threshold and a strength. Nothing is resampled on the processor.
- **A colour table on the card**: a small texture of a few maps, one row each. The first
  layer reads it too, which is all "colour" and "invert" are.

## What is built on it

In this order, each its own small design when its turn comes.

| Feature | What a person gets | What it needs of the stage |
|---|---|---|
| Colour and invert | Grey, inverted, and a few honest colour maps, with a bar that says the values | The colour table |
| Compare two dates | A second export opened beside the first; the same place in both, side by side, or one wiped over the other | The set of volumes; later a fit that lines the two up |
| One scan over another | A map (diffusion, susceptibility, a plugin's values) in colour over the anatomy | The second layer |
| Share safely | Copy a picture; a picture with its measurements; a scan saved with every name taken out | Nothing new: workers |
| Planes at any angle, thick slabs | Turn a plane; the brightest values through a slab | The plane shader, which already goes by the patient's space |
| Recent scans, a sample scan | Open where you were; try Volsa with no scan of your own | Nothing new |
| Reference lines, linked brightness and zoom | Where this slice lies in the other views | Nothing new |

## Approaches considered

- **Features first, one at a time on today's shape.** Fastest to the first visible change,
  but each of comparing, overlaying and colouring would add its own second copy and its own
  shader path, and each would have to be redone when the next arrived. Not chosen.
- **A full rewrite of the volume as bricks at several sizes first.** The right end state
  for whole-body scans and for cards with little memory, and the review recommends it. It
  is weeks of work with nothing to show a person meanwhile, and nothing above needs it.
  Deferred: the ledger and the set are designed so that a volume can later be bricks behind
  the same interface.
- **Stage first, in three parts, with one visible feature alongside (chosen).** The
  stopwatch and the stall fixes are independent of each other and of the colour table, so
  the three are built side by side; the set of volumes follows, and comparing is the first
  feature on it.

## Safety, privacy, quality

- Colour can make an ordinary scan look as if it shows something. Grey stays the default;
  any picture in colour, on the screen or saved, carries its map's bar and values; the maps
  are ones that grow evenly in brightness; none is called by a clinical word.
- A second scan drawn over a first can be a different person or a different day. The window
  says which is which on every picture, and refuses to lay one person's scan over another's.
- The rehearsal and the speed line record times and counts only: no file name, no tag.
- Each part adds its numbered requirements to `docs/quality/requirements.md` with the tests
  that hold them, its risks to the risk register, and what a person sees to the usability
  file, as every piece of Volsa does.
