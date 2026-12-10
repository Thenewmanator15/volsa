# The fit on whole heads, against SimpleITK

Shows WP-19.
Shows WP-21.

Measured on 10 December 2026, on scans anyone may download, to see how close Volsa's line-up of
two dates comes to another tool's, and what the person's own movement between scans does to it.

## The scans

The Midnight Scan Club: Gordon et al. 2017, "Precision functional mapping of individual human
brains", Neuron 95(4), 791-807; OpenNeuro ds000224, released under CC0. Five people, MSC01 to
MSC05, each with two structural visits (`ses-struct01` and `ses-struct02`), each visit a
T1-weighted and a T2-weighted scan of the whole head, 224 x 256 x 256 voxels of 0.8 mm.

The NIfTI files were written out as DICOM, one series a scan, the two scans of a visit in one
study with one Frame of Reference, so that Volsa reads them as it reads an export. Nothing of
them is in the repository.

## How it was judged

- **SimpleITK 2.5.6** lined up each pair with a rigid turn and move: Mattes mutual information
  (50 bins, 5% of the voxels sampled at random), regular-step gradient descent (400 steps at
  most), three sizes (shrunk 4, 2 and 1 times, smoothed 2, 1 and 0 voxels). Three runs a pair,
  started from the centres of brightness (two seeds) and from the scans' middles; the run whose
  metric was best on a fifth of the voxels sampled regularly is kept.
- **Volsa** lined up the same pairs with `volsa_volume::fit`, as the window does.
- Two fits are compared by how far apart they send the eight corners of a 180 mm box about the
  first scan's middle (the worst corner is given), and the middle of the head (found by
  thresholding).

Four pairs across the two visits (T1 to T1, T2 to T2, T1 to T2, T2 to T1), and the T1 to the T2
within each visit, for each person.

## Volsa against SimpleITK

| | Worst corner | Middle of the head |
|---|---|---|
| T1 to T1, T2 to T2 (10 pairs) | 0.05 to 0.19 mm | 0.01 to 0.05 mm |
| T1 to T2, T2 to T1 (10 pairs) | 0.11 to 0.97 mm, and 3.42 mm for one | 0.06 to 0.34 mm |

SimpleITK's own three runs lay 0.01 to 0.05 mm apart at the corners on pairs of one kind, and
0.11 to 0.62 mm apart on pairs of two kinds. The one pair 3.42 mm apart (MSC01, the first
visit's T1 to the second's T2) is well beyond that scatter: SimpleITK's runs lay 0.36 mm apart
at the corners and 0.06 mm at the middle of the head, where Volsa's fit is 0.34 mm from
SimpleITK's. The two tools found a slightly different turn there. Which is nearer the truth is
not known: predicted from the pairs of one kind and the movement within each visit, Volsa's fit
lies 1.65 mm from both predictions and SimpleITK's 2.31 and 4.53 mm.

## The person moves between the scans of a visit

The T1 and the T2 of a visit share a Frame of Reference, so they are placed alike as scanned;
yet SimpleITK lines them up 0.71 to 6.30 mm apart at the corners of the box (0.23 to 4.61 mm at
the middle of the head), its three runs agreeing within 0.48 mm. Most likely the head moved
between the two scans; the numbers show only that the two lie differently, and other
differences between the two kinds of scan are not ruled out.

So the fit found on the two dates' T1s and the fit found on their T2s differ, though each is
within 0.19 mm of SimpleITK's:

| | MSC01 | MSC02 | MSC03 | MSC04 | MSC05 |
|---|---|---|---|---|---|
| T1s' fit against T2s' fit, Volsa | 4.21 | 6.45 | 2.20 | 1.96 | 9.00 |
| The same, SimpleITK | 4.20 | 6.35 | 2.33 | 1.89 | 8.98 |
| With the movement within each visit taken out, Volsa | 2.55 | 1.41 | 0.39 | 0.53 | 1.16 |
| The same, SimpleITK | 2.54 | 1.60 | 0.27 | 0.44 | 1.14 |

Millimetres at the worst corner. Volsa used to fit two pairs of the two dates and call the match
fair when their fits were 4 mm or more apart: here it would have called three of the five fair
for the person's movement, not for any fault of the fit. That check is gone (WP-19): a fit is
fair or sure by what it measures of itself.

## The dates' fit fine-tuned on the two scans shown

Volsa finds one fit for two dates, on one pair of their scans; until now it used that fit for
every scan of the two. It now fine-tunes it on the two scans shown, where both are anatomical,
starting from it (WP-21). Below, the dates' fit was found on the T1s, then on the T2s (the two
are equally promising to Volsa, which takes the first the export lists), and each other pair is
shown with the dates' fit (before) and with it fine-tuned on that pair (after), against
SimpleITK's fit of that pair; millimetres at the worst corner. The fine-tunes were run with
`volsa_volume::fine_tune` from the dates' fit, as the workers run them.

| Dates' fit on | Pairs | Before | After | Volsa's own fit of the pair |
|---|---|---|---|---|
| T1s | of one kind (5) | 1.95 to 8.65 (middle value 4.26) | 0.05 to 0.21 | 0.05 to 0.19 |
| T1s | of two kinds (10) | 1.15 to 5.69 (3.35) | 0.14 to 0.94, and 3.42 for one | 0.11 to 0.97, and 3.42 |
| T2s | of one kind (5) | 1.89 to 9.03 (4.16) | 0.06 to 0.20 | 0.05 to 0.15 |
| T2s | of two kinds (10) | 1.07 to 6.73 (2.34) | 0.14 to 1.04, and 3.42 for one | 0.11 to 0.97, and 3.42 |

All 30 fine-tunes were confirmed: those of one kind sure, those of two kinds fair. Each landed
within 0.13 mm of Volsa's own full fit of that pair; the one pair at 3.42 mm is the MSC01 pair
above, where the full fit lands the same.

In that run, one after another on 20 threads, a fine-tune took 0.68 to 0.97 s and the ten fits
of the dates 0.76 to 1.17 s: a fine-tune searches a narrow space from one start, but on copies
of the same sizes. The full fits of every pair in the first table were a separate run, which
also drew pictures, and are not timed here.

Where the fine-tune is refused, and while it runs (about a second), the dates' fit is used: on
these heads it was 1.1 to 9.0 mm from SimpleITK's fit of the other pairs. A scan that is not
anatomical always rides on the dates' fit; one made at another moment of the visit may be off
by the movement in between, which was not measured here.
