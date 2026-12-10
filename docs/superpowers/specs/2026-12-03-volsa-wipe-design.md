# Wipe between two dates: an old scan and a new one in one view

3 December 2026. Chosen by the owner ("Wipe between the two") as the third of the four "wow"
candidates, after [lit 3D](2026-12-02-volsa-lit-3d-design.md) and
[open in a blink](2026-12-02-volsa-open-in-a-blink-design.md). It is the first feature built
on part 3 of [the stage](2026-12-02-volsa-stage-design.md), several scans on the card, and
builds as much of that part as it needs.

## Why

The question a person brings two scans for is "what changed". Today they put the scans in
two views and look from one to the other, holding the first in their head. A wipe puts both
in one place: a line down the picture, one scan on its left and the other on its right, at
the same place in the body, and the line is dragged across the thing they want to compare.
What moves under the line as it passes has changed; what does not, has not.

Three things stand in the way today. The card holds one scan. Two scans made on different
days do not lie in the same place: the person lay differently. And a second export cannot be
opened beside the first: opening one closes the other.

## What a person sees

- With a scan in a slice view, they choose another scan to compare it with: from the menu of
  a scan in the list ("Compare with the scan shown"), by an action found by "compare" and
  "wipe", or by dragging a scan onto the view with Alt held. The scan may be of another day.
- The view then shows one picture with a line down it: the scan that was shown on the left,
  the other on the right, at the same place in the patient. Each side says in its top
  corner which scan it is, with its date. The line is dragged with the pointer; the left
  and right arrow keys with Alt held move it; a key shows all of one, all of the other, or
  half and half, so that pressing it flicks between the two.
- Scrolling goes through the slices of the first scan, and the other follows.
- Brightness and contrast are each scan's own: what is changed applies to the side the
  pointer is over, and the buttons of the View tab to the side last pointed at.
- Under the picture's corner text the view says how the two were lined up: "As scanned",
  when the files say both were made in one sitting, or "Lined up by Volsa: turned and
  moved, not stretched", when Volsa fitted one to the other. One action switches the fit
  off and on, so that the person can see what it did. The same action lines up two scans
  of one sitting too, off until asked: their shared reference does not know if the person
  moved between them, which shifts one by a few millimetres.
- While the second scan is read and fitted the view says so, and the first scan stays as it
  was: nothing waits.
- "Stop comparing" (the same menu, Escape with the pointer in the view) puts the view back.
- An export on another disc or in another folder is added beside the one open, by "Add
  another export" beside Open: the list then holds both, under their dates.

## How it works

Four parts. The fit is independent of the others; the wipe needs all three.

1. **Two exports in one list** (`volsa-dicom`, the reducer, the workers).
   - The header's Frame of Reference UID is read and kept for each series as a short digest,
     never the identifier itself. Two series with the same one share patient coordinates.
   - `Action::AddPath` indexes another source and joins its index to the one open, keeping
     everything shown. The workers keep the sources they have opened; a file of an added
     source is named with a prefix that says which, so the names of the first do not change
     and no two collide. Opening (not adding) still closes everything, as now.
   - A folder that holds two exports already opens as one list of two studies. Nothing
     changes there.
2. **A second scan on the card** (`volsa-render`, the store, the workers): the part of the
   stage's "several scans on the card" that this needs.
   - **The ledger.** One place that knows what each thing on the card holds (the scan
     shown, the scan compared, labels, the curve, the averaging picture) and what the card
     has left, and answers "is there room" for all of them. One rule for what gives way:
     the scan compared before the scan shown; the scan shown never. The memory budget of
     the processor counts the second scan as it counts the first.
   - **A second slot.** The store keeps a second volume beside the first, and a worker
     builds it without giving up the first. On the card it is one texture, sampled by
     blending: a scan too large for one texture is held halved, and the view says "at half
     detail". It is handed to the card in the same paced pieces as the first, the two
     sharing the 16 MiB a frame.
   - **A second layer in the plane shader**, which already goes from a pixel to a place in
     the patient: that place is taken through the second scan's own placement (and the fit)
     to its texture, as labels are read on their own grid, with the second scan's own
     mapping of texels to values, its own window and its own colours. A slice view that is
     comparing is drawn by this path. Nothing is resampled on the processor.
3. **The fit** (`volsa-volume`, new, on worker threads only).
   - A turn and a move (six numbers), found by making the two scans' mutual information as
     large as it goes: the measure used for scans of different kinds, since it asks only
     that the same tissue has the same brightness within each scan, not across them.
   - Coarse to fine on reduced copies (about 32, 64, then 128 voxels a side), starting with
     the two scans' middles together, by a search that needs no slopes. It is bounded: a
     fixed most of steps at each size, and it can be given up when the person stops
     comparing.
   - It gives the six numbers, how good the match is beside how good it was before, and how
     much of the first scan the second covers. A fit that does not improve the match, or
     that leaves little overlap, is said to have failed: the view then says "Could not line
     these up" and shows them as scanned.
   - No new dependency: the turn is written out by hand over `Affine`.
4. **The wipe** (`volsa-app`).
   - `ViewportState` gains what is compared: the other series, its window, where the line
     is (a share of the view's width), whether the fit is used, and how the lining up
     stands (as scanned, being fitted, fitted, failed).
   - The shader takes the line's place and draws the first layer to its left and the second
     to its right. The line itself, its grip and the words on each side are drawn by the
     interface over the picture.
   - Dragging the line changes one number sent to the card. No work is done on the window's
     thread but that.
   - Comparing needs the first scan drawn from the card whole. Where it cannot be (a
     picture in colour, one volume of several, a scan held halved), the action is greyed
     and says why.

## Budgets

On a made-up pair from `write_phantom` (the same made-up head on two dates, 256 x 256 x 200
each, the second turned by a few degrees and moved by a centimetre or two, with one small
thing changed between them), on the machine of the earlier measurements, recorded in
`docs/measurements/`:

- dragging the line: every frame of the window's thread under 2 ms at the 99th in a hundred;
- stepping through slices while comparing: no slower on the window's thread than without;
- the fit: done within 3 s on the workers, with no frame of the window's thread longer for
  it; within 1 mm and 1 degree of the turn and move the pair was made with;
- memory: the processor's budget and the card's ledger both count the second scan, and
  neither is exceeded; a pair too large for the card is compared with the second halved.

## Approaches considered

- **Two views side by side, kept at one place.** Needs no second layer, but it is what
  people can nearly do already, and the eye still has to carry one picture to the other.
  Views of two dates kept in step is worth having and is left for after: it needs only the
  fit.
- **Resample the second scan onto the first on the processor, then draw as now.** Simple
  to draw, but it makes a third copy the size of a scan, takes seconds on the processor
  each time the fit changes, and blurs the second scan once more than it need be. Not
  chosen: the card reads the second scan in place.
- **Line up by landmarks the person marks.** Trustworthy, and slow: three or four points in
  each scan before anything is seen. Kept in mind as the way out when the fit fails.
- **A second layer on the card, a fit by mutual information on the workers, a line to drag
  (chosen).**

## Safety and quality

- **A fit can be wrong, and a wrong fit looks like change.** So: the view always says how
  the two were lined up; the fit can be switched off in one action; the flick between all of
  one and all of the other lets a person see a shift for what it is; a fit that did not
  improve the match is not used; and the wipe never measures: rulers and values are of the
  scan under the pointer, in its own place.
- **The two scans may be of different people.** Their files' names and identifiers are
  compared as the list compares them. Where they differ the view says "The files name two
  different people" in its corner for as long as they are compared. It is not refused:
  hospitals give one person different identifiers.
- **The second scan may be shown at half detail** when the card is short of room. The view
  says so.
- Requirements (numbered `WP`), each with its test, among them: the left of the line is the
  first scan and the right the second, to the pixel, against each drawn alone; with the same
  placement and no fit a point of the patient is at the same pixel on both sides; the fit
  recovers a known turn and move of the made-up pair within the budget; a failed fit is
  said and not used; the ledger never lets the card be asked for more than it has; the scan
  shown never gives way; stopping the comparison frees the second scan; adding an export
  changes nothing shown; a file's name in an added export never collides with one of the
  first; the Frame of Reference is kept only as a digest.
- Risk register: a misfit read as change; two people compared; a halved scan taken for a
  blurred one; a stretch (a body, not a head) that a turn and a move cannot follow; the
  card running out part-way.
- Usability file: whether a first-timer finds how to compare, drags the line unprompted,
  and reads the words about lining up.
- Made-up data only in tests, documents and measurements.

## Not now

Stretching fits; fitting on the card; more than two scans in one view; a wipe in the three
planes and in 3D; views of two dates kept in step side by side; a checkerboard and a
see-through blend (the second layer makes both cheap, later); nudging the fit by hand.

## As built

Added on 3 December 2026 by the builder of parts 1, 2 and 4, where the work differs from what
is written above. The requirements are WP-01 to WP-18 (the fit's own are WP-F1 to WP-F9), the
risks R-WP-01 to R-WP-08, and the times are in `docs/measurements/2026-12-03-wipe.md`.

- **An added export is numbered as the export open.** Adding does not move the count of
  exports opened: what is kept for the export open (where its series were left, the files of
  the tags window) is not let go of by an add. Opening another export still leaves an add
  behind, its late reports changing nothing. Adding is greyed while an export is being opened
  or added, so that no add meets an early pick. The added export's index is joined to the open
  one's in the state, which keeps the index as it was until the add is read through.
- **Names of added files** begin with a NUL character, the number of the add and a `/`; a
  zip's own names have any NUL replaced as they are read, so no name of an export open can be
  one of an added export's. A join of a join reads three exports, and so on.
- **What is kept for added scans** (where each was left, its colours) is not read when they
  are added: an added scan opens as a scan never seen before. An export added twice adds no
  scan and says "Those scans are open already"; its documents are listed twice.
- **The ledger** is in `volsa-render` and is kept by the window, which notes each frame what
  the scan shown, the labels and the curve hold, and tells the workers the room left for the
  scan compared, to which they halve it. The averaged pictures of the 3D view are a heading of
  the ledger and are counted as nothing: they were not wired in. When the scan shown or the
  labels need room only the scan compared can give, the scan compared is let go of and the
  view says there is no room for it, rather than being halved again.
- **The scan compared is built by the same build as the scan shown**, marked as the second, so
  that it is counted against the budget and spilled to disk as the first is, but neither shows
  a preview nor is shown from while it builds. Where it is halved, both it and its halved copy
  are kept, counted together.
- **The lining up is composed on the processor** into the three rows the shader reads: the
  `Affine<Patient, Patient>` then the scan compared's own placement, a dozen numbers a frame.
- **One comparison at a time.** Comparing in one view ends a comparison in another. A
  comparison ends when its view shows another scan, or when the 3D view's scan (which the
  slices drawn from the card read) moves to another, as choosing a view that shows another
  scan does. It is greyed, with why, while an export is being read: found in a picture of the
  window, where a scan compared was built from the 25 slices listed so far.
- **The key that flicks is W**, and goes all of the scan shown, all of the scan compared, half
  and half, in turn. Escape stops comparing only with no measuring tool in hand, since Escape
  first puts a tool down.
- **The value under the pointer** right of the line is the scan compared's, read in its own
  place and said with "scan compared". It was read on the window's thread with
  `value_in_place`, which reads one number from the spill file where the scan compared was put
  away on disk; so was the scan shown's, left of the line, and a plane's. Since 10 December
  2026 every value under the pointer is read from memory alone on the window's thread
  (`HeldVolume::value_in_memory`, which never waits for a slab), and one that is on disk is
  read by a worker (`Workers::value_of`), which says `Action::ValueRead` so that the window
  looks again a frame later (NV-01).
- **Measuring is of the scan shown alone, left of the line** (10 December 2026). Rulers drawn
  right of the line used to measure the scan shown over the picture of the scan compared,
  against the rule above that rulers and values are of the scan under the pointer. Measuring
  the scan compared there was weighed and not chosen: what is measured is kept with the scan
  shown (in its millimetres, under its series), so a ruler laid on the scan compared would come
  back on the scan shown, where it measures something else, and a region's values would have
  to be read from a scan the list of measurements does not hold. So the simplest honest rule:
  a press right of the line begins nothing, and a measurement with any part right of it (the
  whole of a region's ellipse counts) is not added; both say "Only the scan left of the line is
  measured: nothing was added. To measure the other scan, show it on its own." The scan
  shown's measurements are drawn left of the line alone, as its picture is. With the line at
  the right edge (the flick's "all of the scan shown") the whole picture is measured as before
  (WP-20). The line counts only while the view is drawn with both scans: while the scan
  compared is read, or cannot be shown, all of the picture is the scan shown, for measuring and
  for the value under the pointer alike (found by the whole-branch review).
- **The window's thread is put first** (`volsa_models::put_this_thread_first`), and the scan
  compared is handed over 2 MiB a frame, not 16: both found as the causes of the long frames
  when comparing begins (the measurements). Since 10 December 2026, 512 KiB a frame: writing
  2 MiB took the window's thread about 1.5 ms while the workers built and lined up.
- **The scan offered for comparing** is one of another date, the same plane and the same kind
  first, then the first listed of the rest.
- **The fit is found once for each pair of sittings, not for each pair of scans.** Every scan
  of one sitting shares one Frame of Reference, so a fit found between two sittings lines up
  any two of their scans. On real exports the fit lined up two dates only where both scans
  were of one kind (one plane and weighting, like spacing) and refused nearly every pair of
  different kinds (numbers given to the builder, the scans not read here), and the owner asks
  that every kind of MRI can be compared. So every scan of a date rides on its date's fit,
  whatever its kind (diffusion, ADC, perfusion, phase, any plane), and the fit is found on the
  dates' anatomical scans alone: those whose description or plain name says T1, T1 in 3D, T2,
  FLAIR or proton density, never phase, diffusion, ADC, perfusion or locating scans, nor scans
  read out in one shot. Pairs of one contrast and one plane come first, then the finest and
  those that cover most; three at most are tried in turn on a worker, built for the fit alone
  when they are not kept, and the first that lines up is kept. The view then says "Lined up
  using a matching scan from each date". A scan whose files name no Frame of Reference is a
  sitting of its own.
- **Two fits, where two can be had** (until 10 December 2026). A single fit on real scans can
  be off by several millimetres. Where two dates had more than one pair of anatomical scans, two
  pairs were fitted: fits that agreed within 4 mm at the corners of a 180 mm box about the first
  scan's middle gave the better, said no more of; fits that disagreed gave the one that stood
  out more, said to be a fair match. The fit's own "lined up as scanned"
  (`FitOutcome::AsScanned`) says "Already lined up as scanned". On real scans fits came out fair
  nearly always, so "A fair match: press Line up to see the two as scanned" was the usual
  sentence.
- **One fit for the dates, fine-tuned on the two shown** (10 December 2026). On public whole
  heads (`docs/measurements/2026-12-10-the-fit-on-whole-heads.md`) Volsa's fits were within
  0.19 mm of SimpleITK's for pairs of one kind, but the person moved 0.7 to 6.3 mm between the
  T1 and the T2 of one visit: the scans of a sitting share a Frame of Reference, not a head
  held still. So the fits of two pairs of the same two dates lay up to 9 mm apart though each
  was right, and the check above called three of five people's dates fair for the movement.
  The check is gone: the first pair whose fit can be used is used, fair unless the fit itself
  is sure (WP-19), and no second fit is waited for. And where the two scans
  shown are both anatomical and not the pair the dates' fit was found on, a worker fine-tunes
  the dates' fit on them from it (`fine_tune`, as a hand line-up is fine-tuned); the dates' fit
  is shown meanwhile, and what is confirmed is swapped in and kept for the two while the export
  is open; a refusal keeps the dates' fit and says nothing new (WP-21). Scans that are not
  anatomical ride on the dates' fit as before, since their brightness says little of where the
  head lies; they can be off by the person's movement, a residual of R-WP-F1. A lock wins over
  both. A fit that found the dates lined up already is fine-tuned from as scanned too, since
  the movement within a visit does not depend on it; a fine-tune by hand searches the two shown
  first where both are anatomical, so that it does not pull them back to another pair's fit; a
  fine-tune whose scans could not be read says nothing and is asked again next time (found by
  the branch review).
- **Nothing to put right is not a failure.** A fit that moves nothing, or that does not better
  the scans as scanned (within one sitting, shifts under a millimetre), says "Already lined up
  as scanned". "Could not line these dates up" is said only when no pair lines up, or the dates
  have no anatomical scan, for every scan of the two dates, until the person switches Line up
  off and on, which tries again. A fit the
  fit calls fair says "A fair match: press Line up to see the two as scanned": on real scans a
  good fit was fair, not sure.
- **The help has no topic of its own** for comparing: the help lists every topic within its
  narrowest room, and a ninth does not fit. The book (A closer look) and the actions' own
  hints describe it.
- **One budget is missed.** While comparing begins a few frames of the window's thread took 9
  to 13 ms. The causes were found (the window's thread waiting for a core, and the first large
  piece handed to the card) and dealt with; a few frames of 3 to 7 ms remain. Dragging the line,
  stepping through slices while comparing, the fit's time and its accuracy are within budget.
  Looked at again on 10 December 2026 with every frame over 2 ms listed by part: the hand-over
  of the scan compared (about 1.5 ms a 2 MiB piece) and the first frame of comparing were the
  long ones. The hand-over is now 512 KiB a frame, about 0.4 ms. The first frame (the Compare
  section and the corners' words appearing, the build starting) was not changed, and the machine
  was too busy then to show the budget met or missed; it stays to be measured on a quiet one.
