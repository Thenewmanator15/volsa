# Lining two dates up by hand, and Volsa fine-tuning from there

3 December 2026. Asked for by the owner ("Line up by hand and a software assisted one"), with
the way of moving the scan chosen as dragging it in the picture. It builds on
[the wipe](2026-12-03-volsa-wipe-design.md), whose "Not now" list held "nudging the fit by
hand", and on the fit's work on public scans
([measurements](../../measurements/2026-12-03-the-fit-on-public-scans.md)).

## Why

The wipe is only useful when the two dates lie at the same place in the picture. Volsa lines
them up itself, and refuses when it cannot tell where they match: on public scans of heads
from three visits it lined up 20 pairs of 24 and refused 4, showing those as scanned. A
refusal leaves the person with nothing to compare. They can often see, by eye, roughly where
the second scan belongs; Volsa can often find the exact place once it is told roughly where to
look. So: the person drags the scan to about the right place, and Volsa fine-tunes from there.

Success: a pair Volsa refused can be lined up in under a minute by someone who has never done
it, and the view always says truthfully who lined it up.

## What a person sees

The owner's words: "here is the best possible, what we think is the best match", "allow
adjustments, and then can lock it". So there are three steps: Volsa's best guess, the
person's adjustments, and a lock.

- **Volsa's best guess.** Where Volsa's checks refuse its line-up, it no longer shows the two
  as scanned with nothing more: it shows the best match it found, in amber, saying "Volsa's best
  guess, not confirmed: check it". Where its search ended with more than one candidate (the
  rival case), **Next guess** steps through them ("Guess 2 of 3"), best first. The Line up
  switch still shows the two as scanned, in one action. Where Volsa found nothing at all to
  offer (no anatomical pair, too little overlap), it says so as now.
- **Adjusting.** "Adjust" (the button "Line up by hand" in the View tab, the compared scan's
  menu, and search under "line up", "align", "adjust", "by hand", "move") is offered whatever
  Volsa did: a guess, a confirmed line-up, or nothing. It starts from what is shown.
- Pressing it starts adjusting in that view. The view's corner says
  "Lining up by hand: drag to move, Shift+drag to turn". The line of the wipe stays; the person
  usually flicks (W) or drags the line to judge the match.
- **Drag** with the left button anywhere in the picture moves the scan compared, in the plane
  of the view, following the pointer. **Shift+drag** turns it about the point under the pointer
  where the drag began, about the axis that points out of the screen. The keyboard does the
  same in small steps (see below), and two keys move it through the slices, towards and away
  from the person. Only one view compares at a time, in the scan's own plane, so dragging
  cannot tilt the scan out of the screen: Fine-tune sets the tilts (the owner's choice), within
  about 10 degrees of where the person left it. A wipe in the three planes, which would let
  tilts be dragged too, is not now.
- What the person does is seen at once, every frame: the card is told the new placement, as
  when the line moves. Nothing is worked out on the window's thread beyond the six numbers.
- Three buttons while adjusting: **Fine-tune** (Volsa searches close to where the person put
  it), **Lock** (keep it as it is), **Cancel** (back to what it was before). Escape cancels;
  Enter locks. Undo (Ctrl+Z) steps back through the drags of this go.
- **Fine-tune** runs the fit on a worker, starting from the person's placement and searching
  only close to it. While it runs the view says "Fine-tuning", and the person can keep looking
  but not drag. Then:
  - Volsa's checks pass: the scan moves to what Volsa found; the view says
    "Lined up by hand, fine-tuned by Volsa" (and the fair note if the match is fair).
  - The checks fail: the scan stays where the person put it; the view says
    "Volsa could not confirm this: lined up by hand".
  Either way the person is still adjusting, and can drag again, fine-tune again, or lock.
- **Locked.** A padlock in the view's corner beside "Lined up by hand" (or "Lined up by hand,
  fine-tuned by Volsa", or "Volsa's best guess, locked by you" when the person locked a guess
  unchanged). Locked, nothing moves it: Volsa does not line those dates up again, and dragging
  is the tool's again. The Line up switch still shows the two as scanned, so the person can
  see what it does. **Unlock** (the padlock, the menu, search) lets them adjust again;
  **Forget** goes back to Volsa's own line-up or guess.
- Like Volsa's line-up, a locked one is for the two dates: every scan of the one date is
  placed by it against every scan of the other, in every view comparing them.
- A lock is remembered (the owner's choice): opening the same two dates again, in this run or a later one, shows them locked as they were. It is kept on this computer with the places Volsa keeps for where each scan was left (`places.rs`), under the two dates' Frame of Reference digests (never the identifiers) and holding six numbers and who lined it up: nothing from the files. Forget removes it there too. Locks for two dates with no Frame of Reference are kept for this run only.

## How it works

1. **The state** (`volsa-app`, `compare`).
   - A new kind of line-up for a pair of sittings, beside `Fitted`, `Already` and `Failed`:
     by hand, holding the turn and move (`Rigid`) and whether Volsa fine-tuned it. It is kept
     where Volsa's fits are kept, per pair of sittings, and wins over Volsa's while it exists.
   - `Comparing` gains whether this view is lining up by hand, the placement before it began
     (for Cancel), the steps of this go (for Undo), and whether a fine-tune is running.
   - New `CompareAction`s: begin by hand, a drag (move by so much in the patient, or turn by so
     much about a point and an axis, already worked out from the view), fine-tune, the
     fine-tune's outcome from the worker, done, cancel, undo, forget. The reducer applies a
     drag to the six numbers; all of it is cheap.
2. **The pointer and keys** (`ui/viewport`).
   - While lining up by hand, left-drag and Shift+left-drag in that view are the line-up's, not
     the tool in hand's; the wipe's grip keeps its own drag. Right and middle drags keep window
     and pan. A drag's pixels are turned into millimetres of the patient with the view's own
     mapping, so a drag follows the pointer at any zoom.
   - Keys while lining up by hand: arrows move 1 mm in the view's plane, with Shift 5 mm; two
     keys move 1 mm through the slices (with Shift 5); two keys turn 1 degree either way in the
     view's plane (with Shift 5). The arrows are taken over as `by_keys.rs` already does while a
     measuring tool is in hand. Which keys is the builder's, so long as none
     clashes with a key already in the list (the list's test says so); Alt+arrows stay the
     line's.
   - Every new button and key is an entry of the list of actions, with its reason when it
     cannot be used (not comparing; the scan compared not ready; a fine-tune running).
3. **Fine-tuning** (`volsa-volume`, `fit`).
   - A new entry point beside `fit`: given a start (`Rigid`), search from it alone: no other
     starts, the turn and move bounded close to the start (the builder sets the bounds, about
     10 degrees and 15 mm, and records why), coarse to fine as now. The outcome is the same
     `FitOutcome`.
   - **What "confirmed" means** (a call made for the owner). The fine-tuned placement must pass
     the same cover, likeness and standout floors as a fit, stay within the bounds, and be at
     least as alike as the person's placement (measured on the finest copies). The gain test
     against the scans as scanned, and the "lined up already" test, do not apply: the person
     has moved the scan, and a placement that was right already and gains nothing is
     confirmed, not refused. There is one start, so no rival check.
   - **Which scans it fits** (a call made for the owner). The same pairs Volsa's line-up uses
     for those two dates (`pairs_to_fit`, anatomical scans only), starting from the person's
     placement, which holds for every scan of the two dates. Where two pairs can be fine-tuned
     they must agree within 4 mm, as now, or the result is fair. Where the two dates have no
     anatomical pair, Fine-tune cannot be used and says why: "Volsa fine-tunes on a matching
     T1, T2, FLAIR or PD scan from each date, and these dates have none." The note "Lined up
     using a matching scan from each date" shows beside "fine-tuned by Volsa" when the pair
     was not the two shown, as it does now.
   - The worker runs it as it runs a fit now: cancellable, bounded, reported in steps.
   - **Guesses.** `fit` also hands back the candidates its search refined (up to three, best
     first, those within 16 mm of a better one left out), each with its likeness, so that a
     refused fit can be shown as a best guess and stepped through. A failed outcome keeps them;
     a used one keeps them too, unused. What counts as nothing to offer (no overlap, too coarse,
     unread) stays a failure with no guess.
4. **Words** (`compare/lining.rs`): the new sentences above, in the list of every sentence the
   wipe says, and kept to the wording rule: nothing says a change was found.

## Budgets

- A drag or a key: under 2 ms on the window's thread at the 99th in a hundred frames, as for
  dragging the line.
- Fine-tune: no slower than a full fit (0.2 to 1.4 s at full size on 20 threads), given up
  within 50 ms.
- No new memory the size of a scan.

## Approaches considered

- **Drag the scan in the picture (chosen by the owner).** The way anyone can do it; needs two
  planes to set all three turns.
- **Click matching points in both scans.** Exact, and Volsa can work out the turn and move from
  three or more pairs; but the person must know where the same spot is in each, and it needs
  both scans side by side. Kept for later.
- **Type the six numbers.** Exact and keyboard-friendly, slow to get right by eye. The keys
  give most of this.
- For fine-tuning: **a narrow search from the person's placement (chosen)**, or the full search
  with the person's placement added as one more start. The narrow one cannot wander off to a
  far hill, which is the failure the person is working around.

## What the literature says

- Clinical image-registration practice does not refuse: it shows the automatic result and asks
  a person to check it by eye, with split views, checkerboards and blends, and to adjust it
  where it is off. The AAPM's Task Group 132 report recommends exactly this checking and
  adjusting for every registration (Brock et al. 2017,
  [doi:10.1002/mp.12256](https://doi.org/10.1002/mp.12256)). A blinded comparison of brain
  registration methods found automatic ones good much of the time but "visual inspection is
  necessary to guard against large errors" (West et al. 1997,
  [doi:10.1097/00004728-199707000-00007](https://doi.org/10.1097/00004728-199707000-00007)).
  So: show the best guess, labelled, and let the person judge and adjust.
- Mutual information finds the right place only from a start close enough to it (Pluim,
  Maintz and Viergever 2003, [doi:10.1109/TMI.2003.815867](https://doi.org/10.1109/TMI.2003.815867)).
  So a rough placement by hand followed by an automatic search from it is the usual way out
  when the automatic search alone fails; 3D Slicer, for one, lets a hand-made transform start
  its automatic registration.
- Lining up by matching points is exact only with enough well-spread points, and how well the
  points line up says little about how well the rest does (Fitzpatrick, West and Maurer 1998,
  [doi:10.1109/42.736021](https://doi.org/10.1109/42.736021)). A reason to leave points for
  later and keep the check by eye.

## Safety and quality

- **A best guess can be wrong.** It is shown only labelled, in amber, as "not confirmed: check
  it", never in the words of a confirmed line-up; the switch shows the two as scanned in one
  action. This replaces the wipe's rule that a refused fit is never shown: the owner chose to
  show the best match, and the literature above shows it with a check by eye. The risk register
  entry R-WP-F1 changes to match.
- **A hand line-up can be wrong.** The view always says it was lined up by hand, and whether
  Volsa confirmed it; it can be switched off in one action; Cancel and Forget undo it. A
  fine-tune that Volsa's checks refuse is never shown as confirmed.
- **What moves under the line is the person's doing.** The help topic for comparing says so in
  plain words; nothing says a change was found (the wording test covers the new sentences).
- Requirements, numbered `WP-H` (under the wipe's), each with its test, among them: a drag of
  so many pixels moves the scan that many millimetres at the view's scale, in its plane; a turn
  is about the axis out of the screen and the point where the drag began; Cancel restores the
  placement exactly; Undo steps back one drag; Done keeps it for every scan of the two dates
  and every view comparing them; the hand line-up wins over Volsa's and Forget gives Volsa's
  back; a fine-tune starts from the person's placement and stays within its bounds; a refused
  fine-tune leaves the person's placement and says so; nothing of it runs on the window's
  thread beyond the six numbers; every new button and key is in the list.
- Risk register: a hand line-up taken for Volsa's (the words); a hand line-up left on and
  forgotten (the corner always says so); a fine-tune that confirms a wrong placement (the same
  checks as a fit, and the narrow bounds).
- Usability file: whether a first-timer finds "Line up by hand", gets a refused pair lined up
  in under a minute, and reads who lined it up.
- Made-up data only in tests, documents and measurements; the public scans may be named and
  measured, with their licence.

## Not now

Clicking matching points; typing the numbers; lining up by
hand in 3D; stretching.

## Calls made for the owner

- A lock is kept with the places of where each scan was left, keyed by the two Frame of Reference digests, at most as many as places are (500), the oldest dropped first.
- A best guess is shown by default where Volsa is not sure (the owner asked for it), in amber
  and labelled; up to three guesses.
- "Adjust" is offered even when Volsa lined the two up, so a fair match can be put
  right.
- Fine-tune searches only near the person's placement.
- "Confirmed" means the floors pass and the result is at least as alike as the person's
  placement; no gain over the scans as scanned is asked for.
- Fine-tune uses the same anatomical pairs as Volsa's line-up, and is unavailable, with a
  reason, when the dates have none.
- Through-slice moves by keys; tilts left to Fine-tune (the owner chose this).

## As built

Built on `next/hand-lineup`, 3 December 2026, as the plan
(`docs/superpowers/plans/2026-12-03-volsa-hand-lineup.md`) set out, with these calls and
changes:

- **Keys.** Ctrl+Z, Esc and the arrows belong to other entries of the list, so while a view is
  lined up by hand the view takes the arrows (1 mm, 5 with Shift), Enter (Lock), Ctrl+Z (Undo)
  and Esc (Cancel) itself; Q and E turn 1 degree about the middle of the view, A and Z move
  1 mm through the slices, five times as far with Shift, as entries of the list.
- **Line up by hand is greyed while Volsa is still lining the two up**, and the Line up switch
  while lining up by hand. Unlock begins a go from the lock; Cancel then leaves it locked.
- **Volsa's own line-up locked unchanged says "Lined up by Volsa, locked by you"**, a sentence
  this design did not have, so that the corner stays truthful.
- **A lock holds six numbers**, its turn made about the patient's origin, and who as a small
  number, in `places.json` beside the places; a lock that does not read as one is left out and
  the file's places kept; the places are read only once writes asked for before have landed.
  Locks of dates with no Frame of Reference are kept while the export is open.
- **Guesses.** The one Volsa chose first, the others by likeness on the finest copies; one
  covering less than a tenth is left out; too little overlap keeps none; with several pairs
  tried, the guesses of the first pair that has any.
- **Fine-tune** ending past its bounds is refused as `FarFromStart`; how far it has got is not
  said ("Fine-tuning" alone); its answer after Cancel, or for other dates, is ignored.
- **A Shift+drag turns only once the pointer, and the pointer before it, are 8 points from
  where the drag began.** Stopping the comparison mid-go drops the go. Undo keeps 100 steps.
- **Names in the list.** Search finds every action in its first eight results by its name and
  each of its words; to keep that, the entries' names are "Keep the scan on the right where it
  is" (Lock), "Put the scan on the right where it was before adjusting" (Cancel), "Undo the last
  move of the scan", "Unlock the scan on the right to adjust it again", "Forget the lining by
  hand and use Volsa's again", "Let Volsa fine-tune from where you put the scan", and on the card
  "Line this scan up by hand" and "Unlock this scan to adjust it again"; their labels are the
  design's. On the card of the scan compared, these take the place of "Compare with the scan
  shown".
- **The help has no topic for comparing**, so the plain words are in the entries' hints and two
  rows of the help's mouse list.
- **Measured.** Fine-tune 0.48 s at full size, 0.21 mm from the truth, given up in 0.8 ms. The
  window's frames while lining up by hand missed 2 ms at the 99th in the runs made, as did every
  other stage of those runs, unchanged ones included; see
  `docs/measurements/2026-12-03-hand-lineup.md`.
- **Not done.** No picture of the window lining up by hand was looked at; nobody but the
  builder's tests and script has used it.
- **After the whole-branch review.** A fine-tune's answer carries the placement it was asked
  from, and only the go still there takes it: an answer for a go cancelled is not taken by a
  go begun since. A Shift+drag turns only while the way the pointer went, not only its two
  ends, stays 8 points clear of where the drag began. Q and E turn about the middle of the
  slice, wherever the view is moved. The view takes the arrows, Enter and Ctrl+Z only while it,
  or nothing, has the keyboard; while Volsa fine-tunes they do nothing, so Ctrl+Z takes back no
  measurement. Two scans of one sitting are not lined up by hand ("These two scans were made in
  one sitting and lie as scanned: there is nothing to line up by hand."), since a lock of them
  would be one of every pair of that sitting's scans. A places file whose locks are not a map
  (nothing, a list) keeps its places.
- **Leftovers of the review, put right on 10 December 2026.** Cancel's hint says when Esc does
  the same (the pointer over the picture, no measuring tool in hand); Lock's no longer says a
  lock is always kept on this computer (of dates whose files do not say how their scans were
  placed, until they are closed). A number too large to be read in `places.json` (`1e999`)
  drops the place or lock holding it, not the whole file: such numbers are marked as the file
  is read (`kept_file/past_range.rs`) and the entries holding them left out, while anything
  else that does not read still leaves the file unread and put aside. A lock the file would
  not give back (a move past 1000 mm) is not written, and an older lock kept for the two dates
  is forgotten in its place, so that what is written is what is read. Reading the places no
  longer holds a worker for up to 5 s while a write is under way: the thread that finishes the
  last write reads them. Switching Line up on while a best guess shows does not fit the two
  dates again, as WP-H2 has it (the same dates give the same fit); the changelog now says so,
  and where Volsa had nothing to offer, switching it on still tries again (WP-16).
- **No agreement of two pairs** (10 December 2026). A fine-tune by hand now uses the first
  pair it can confirm, a fair match unless the fine-tune itself is sure, as Volsa's own line-up
  does (WP-19, WP-H11): two pairs of one visit's scans differ by the person's movement between
  them, which the 4 mm agreement took for a poor fit. Where the two scans shown are both
  anatomical, Volsa's own line-up is also fine-tuned on them from the dates' fit (WP-21, the
  wipe design's As built); a lock still wins over it. So that Fine-tune does not pull two such
  scans back to another pair's fit, it searches the two shown first, then the dates' pairs.
