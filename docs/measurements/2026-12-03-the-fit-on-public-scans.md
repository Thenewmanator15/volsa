# The fit on public scans of heads from several visits

Shows WP-F16.

Measured on 3 December 2026, on scans anyone may download, so that what lining up two dates does
on real heads can be written down and checked again.

## The scans

Eight people from the Vestibular-Schwannoma-MC-RC collection of The Cancer Imaging Archive
(https://doi.org/10.7937/HRZH-2N82, Creative Commons Attribution 4.0): VS-MC-RC-001, 003, 004,
006, 008, 009, 012 and 015, the first eight in order with three visits each and at least 16
slices in each series. Each visit is one series: mostly a thin slab of a few centimetres
through the inner ears, T2 or T1 with contrast, from Philips, Siemens and GE scanners, one to
three years apart. Twenty-four pairs of visits. They are harder than whole heads: little of the
head, different slabs at each visit, and one of them 16 slices 3.3 mm thick.

Fetched from the archive's open service (`getSeries` and `getImage`); nothing of them is in the
repository.

## How it was judged

There is no answer to compare with, so each person's three visits are checked against each
other: lining up the first with the second and the second with the third must land where the
first lined up with the third lands. The worst gap at the corners of a 180 mm box about the
first scan's middle is given. Where a pair was refused and the other two were used, the pair
was also drawn through the third visit, and Volsa's own likeness measured there and at what the
fit found.

## Before

| | |
|---|---|
| Pairs used | 19 of 24 |
| Refused | 5, all as too little alike |
| Three visits that closed | 4 people, 0.1 to 1.1 mm |

In three of the refused pairs (004, 006, 009) the line-up through the third visit is right by
eye, and Volsa's likeness on its finest copies is higher there than at what it found (0.099
against 0.075, 0.132 against 0.053, 0.132 against 0.079). On its coarsest copies the wrong
place was as alike or more. The search kept the best three starts on the coarsest copies but
refined only the best of them, so it settled on the wrong one.

## The change

- The best three starts on the coarsest copies are each climbed on every size between the
  coarsest and the finest, and the one most alike on the last of them is refined on the finest.
  Before, only the best on the coarsest copies was.
- Where another of the three, more than 16 mm from the one chosen, is at least 0.8 as alike,
  two places fit nearly as well and nothing says which is right: the fit is not used
  (`RIVAL_SHARE`). Carrying more places up let a fit for 012 that looked wrong pass every other
  test, barely (likeness 0.096 against a floor of 0.08, standout 0.142 against 0.14); it had a
  rival at 0.83 of it, 56 mm away. The fits found right here had no rival above 0.6 of them;
  a right fit on other scans of real heads had a rival close to the cut.
- Keeping six starts instead of three was tried: it found one more pair here (006, second and
  third visits) but lined a made-up slab up 8.5 mm off. Not kept.

## After

| | |
|---|---|
| Pairs used | 20 of 24 |
| Refused | 4: 004 first and second visits and 006 second and third (too little alike), 012 first and second (a rival) and second and third (too little alike) |
| Three visits that closed | 5 people, 0.2 to 1.6 mm |

Every person whose three pairs were all used closes within 1.6 mm. 012's first visit is the
slab of 16 thick slices. In 004 and 006 the right place is not among the three the search
keeps; they are refused and shown as scanned, which is what Volsa is to do when it cannot
tell.

Each fit took 0.17 to 0.52 s on 20 threads, from 0.16 to 0.48 s before.
