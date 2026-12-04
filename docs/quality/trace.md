# Trace of the requirements

`cargo xtask records` writes this file from the requirements in `docs/quality/requirements.md` and the tags that say what shows each: `/// Shows UI-05.` above a test, and `Shows UI-05.` in an entry of `docs/quality/usability.md` or `docs/measurements/`. Do not edit it by hand: `docs/quality/README.md` says how to tag a test.

282 requirements: 0 shown, 282 not yet met.

## UI: the window (design: 2026-10-30-voxa-ui-redesign-design.md)

### UI-01

The window has one top bar holding Open, the study's name and date, the search box, help, theme and a menu; a rail of scans at the left; the pictures in the middle; a panel with the tabs View, Measure, 3D, Labels and Tools at the right; and a bottom line holding the disclaimer and the notices.

Not yet met: no test, recorded check or measurement shows it.

### UI-02

The disclaimer "Volsa is not a medical device and is not for diagnostic use." is on screen, word for word, in every window size from 640×480 up.

Not yet met: no test, recorded check or measurement shows it.

### UI-03

Every action a person can take is described once, in one list, with its name, other search words, key, place, when it can be used and why not, and what it does.

Not yet met: no test, recorded check or measurement shows it.

### UI-04

Every button, menu item and key reads its name, hint and key from that list; a control not in the list is a test failure.

Not yet met: no test, recorded check or measurement shows it.

### UI-05

Search, opened by Ctrl+K, `/` or a click, finds every action by its name and by each of its other words, and finds parts, scans and help topics; Enter runs the chosen action.

Not yet met: no test, recorded check or measurement shows it.

### UI-06

An action that cannot be used now is listed with the reason, and running it posts the reason instead of doing nothing.

Not yet met: no test, recorded check or measurement shows it.

### UI-07

An action that throws work away asks first or can be undone, from any place it is run.

Not yet met: no test, recorded check or measurement shows it.

### UI-08

Nothing typed into search is kept between runs.

Not yet met: no test, recorded check or measurement shows it.

### UI-09

Scans (every series of pictures of the body, including single images, many-frame series and series Volsa cannot read yet) are listed before all other files; locating images, reports and other documents, and series whose Modality is SC, OT or DOC are in a group "Other files", closed by default.

Not yet met: no test, recorded check or measurement shows it.

### UI-10

Each scan's card shows a plain name and, beneath it, the scanner's own description unchanged.

Not yet met: no test, recorded check or measurement shows it.

### UI-11

A plain name is made only from what the files say; no weighting is worked out from timings.

Not yet met: no test, recorded check or measurement shows it.

### UI-12

A series shown as a plain stack, or that cannot be read, carries a mark on its card; its full sentence is in the card's hover text and is posted as a notice when it is opened.

Not yet met: no test, recorded check or measurement shows it.

### UI-13

While patient details are off, the patient's name and identifier appear nowhere in the window, and the card of a scanned page, or of a radiotherapy image or dose, shows an icon instead of a thumbnail.

Not yet met: no test, recorded check or measurement shows it.

### UI-14

When an export holds studies of more than one person, the rail says so and groups the studies by person.

Not yet met: no test, recorded check or measurement shows it.

### UI-15

The pictures are shown in one of four arrangements chosen from a strip: Slices (1, 2 or 4), Slices + 3D, Planes, 3D.

Not yet met: no test, recorded check or measurement shows it.

### UI-16

Volsa opens an export on Slices with the remembered number of viewports (one on a first start), showing the best scan as chosen today; with no such scan, the scan with the most pixels; with no scans, the first of the other files.

Not yet met: no test, recorded check or measurement shows it.

### UI-17

Each scan has a profile, CT, MR or basic, chosen from its Modality.

Not yet met: no test, recorded check or measurement shows it.

### UI-18

For a CT scan the View tab offers the windows brain (W80 L40), soft tissue (W400 L40), lung (W1500 L−600) and bone (W1800 L400), and Auto.

Not yet met: no test, recorded check or measurement shows it.

### UI-19

The value under the pointer is shown; for a CT scan whose rescale says HU or says nothing, in HU; otherwise with no unit unless the file names one.

Not yet met: no test, recorded check or measurement shows it.

### UI-20

For an MR scan the View tab offers Auto, Soft and Hard, as 0.6.0 does.

Not yet met: no test, recorded check or measurement shows it.

### UI-21

Patient details are hidden unless "Show patient details" is turned on; the setting starts off in every run.

Not yet met: no test, recorded check or measurement shows it.

### UI-22

Rulers, angles, regions and markers can be drawn on the slices as well as on the planes and in 3D, as soon as a slice is shown, without waiting for a 3D volume; measurements kept by 0.6.0 still open.

Not yet met: no test, recorded check or measurement shows it.

### UI-23

A scan with a pixel spacing but no position is measured within the picture and its measurements say they come from the file's pixel spacing.

Not yet met: no test, recorded check or measurement shows it.

### UI-24

A scan with no pixel spacing is not measured in millimetres, and the tools say why; a detector's spacing alone is never taken as the body's.

Not yet met: no test, recorded check or measurement shows it.

### UI-25

Measurement labels drawn over a picture never overlap one another.

Not yet met: no test, recorded check or measurement shows it.

### UI-26

The Labels tab shows who made the labels and the model's own check before any part, then an overview by group, then the list of parts.

Not yet met: no test, recorded check or measurement shows it.

### UI-27

The Tools tab lists "Label this brain scan" under "Part of Volsa" with its state, progress and stop, and has a section "Added by you" that the plugin system can fill.

Not yet met: no test, recorded check or measurement shows it.

### UI-28

Notices are in one place at the bottom right: the newest, how many, and a list of all with Dismiss.

Not yet met: no test, recorded check or measurement shows it.

### UI-29

Light and dark themes and the system's choice; the pictures stay on black in both; every pair of text and background meets WCAG AA contrast.

Not yet met: no test, recorded check or measurement shows it.

### UI-30

The window works down to 640×480: both side columns fold, and the top bar keeps Open, search and the menu.

Not yet met: no test, recorded check or measurement shows it.

### UI-31

On first start the window fits the screen it opens on; F11 enters and leaves full screen; the interface size is chosen in the Settings window, which the menu opens, and remembered.

Not yet met: no test, recorded check or measurement shows it.

### UI-32

The rail and the tab panel can be dragged wider or narrower and folded, and their widths and folds are remembered.

Not yet met: no test, recorded check or measurement shows it.

### UI-33

Every control, scan card and viewport has a screen-reader name; the hand-drawn ones say what they show.

Not yet met: no test, recorded check or measurement shows it.

### UI-34

A DICOM structured report is listed in Other files and opens as text, headed "Shown as text.

Not yet met: no test, recorded check or measurement shows it.

### UI-35

A PDF stored in DICOM is listed and can be saved as a PDF file where the person chooses; Volsa starts no other program.

Not yet met: no test, recorded check or measurement shows it.

### UI-36

A settings file written by 0.6.0 opens without error and its settings are honoured; 3D views and measurements kept per series are kept.

Not yet met: no test, recorded check or measurement shows it.

### UI-37

Drawing the bars, rail and panel adds no work per frame that grows with the scan's size: with a made-up study of 500 series the rail lays out only the cards in sight, and the search's index is not rebuilt while nothing changes; a recorded measurement shows the frame no slower than 0.6.0's bars and list.

Not yet met: no test, recorded check or measurement shows it.

### UI-38

No wording on screen says or suggests a finding: no "normal", "abnormal", "lesion" or score.

Not yet met: no test, recorded check or measurement shows it.

### UI-39

Help topics on opening an export, finding your scan, brightness, colour (CM-06), measuring and where its millimetres come from, left and right, labels, and what Volsa is not for, are found by search and listed under help.

Not yet met: no test, recorded check or measurement shows it.

### UI-40

A DICOM file whose sequences nest more than 64 deep is not given to the DICOM library: indexing lists it, by its own name and with the reason "nested too deeply to read safely", in a warning naming each file not read, and the rest of the export opens; opened whole (for its pictures, its tags, its report or its PDF), it is refused with that reason.

Not yet met: no test, recorded check or measurement shows it.

### UI-41

What a person reads about Volsa outside its window (the README, which is a short front page; the README.txt in the zip; and the user guide published on GitHub Pages, an mdBook built from `book/`) says what Volsa is for in the words of `docs/intended-use.md`, holds no wording that suggests a finding, and leads nowhere broken: every page of the guide is in its table of contents, every link between its pages and every file it includes is there, and every link into the repository or to the guide leads to a file or a page.

Not yet met: no test, recorded check or measurement shows it.

## LS: very large scans (design: 2026-10-30-voxa-large-scans-design.md)

### LS-01

A series' decoded values are held at most once in ordinary memory; no 32-bit copy is kept beside a 16-bit one.

Not yet met: no test, recorded check or measurement shows it.

### LS-02

Every value read from a series held in 16 bits equals, to the bit, the value 0.6.0's decoding gives, for unsigned, signed, 8-bit and rescaled values; a series that cannot be held so exactly is held in 32 bits.

Not yet met: no test, recorded check or measurement shows it.

### LS-03

Building a volume never holds every decoded slice beside the volume; the peak while building is within B5 and B6.

Not yet met: no test, recorded check or measurement shows it.

### LS-04

No thread but the window's hands work to the window's graphics card; resizing the window while a volume loads never stops Volsa (B12).

Not yet met: no test, recorded check or measurement shows it.

### LS-05

A picture read back from the card is copied a row at a time (B9).

Not yet met: no test, recorded check or measurement shows it.

### LS-06

A slice's preset windows are worked out when it is shown, not when it is decoded for a volume, and are the same windows as 0.6.0's.

Not yet met: no test, recorded check or measurement shows it.

### LS-07

A series longer than the card's largest 3D side is drawn in full detail from up to four slabs; a picture or plane across a slab boundary equals one drawn from a single texture to within one grey level, and the slabs keep the series' order and orientation.

Not yet met: no test, recorded check or measurement shows it.

### LS-08

The window's device asks for the card's own largest 3D side and buffer, and for 16-bit normalised textures where offered.

Not yet met: no test, recorded check or measurement shows it.

### LS-09

The card holds 16-bit values as stored where it can, and otherwise as 16-bit floats converted a slab at a time.

Not yet met: no test, recorded check or measurement shows it.

### LS-10

A series is drawn at reduced detail only when it fits neither four slabs nor the room the card has, and the 3D view then says so.

Not yet met: no test, recorded check or measurement shows it.

### LS-11

For a series of more than 256 slices a preview is drawn first and labelled as one with how far loading has got; while it is drawn nothing is measured or picked in 3D and no plane view is drawn from it; the full volume replaces it when all of it is on the card.

Not yet met: no test, recorded check or measurement shows it.

### LS-12

The slice on screen is decoded before any other slice of its series.

Not yet met: no test, recorded check or measurement shows it.

### LS-13

Indexing reads files' headers on several threads and gives the same index as 0.6.0.

Not yet met: no test, recorded check or measurement shows it.

### LS-14

The decoded values held in ordinary memory stay within the budget (default 2 GiB or a quarter of the computer's memory, whichever is less) plus one slab (B13); on an integrated card, together with the card's copy.

Not yet met: no test, recorded check or measurement shows it.

### LS-15

The spill file is used only past the budget, lives in Volsa's local folder, is opened by Volsa alone, holds no names or tags, and is deleted when its volume gives way, when Volsa closes, and at the next start after a stop.

Not yet met: no test, recorded check or measurement shows it.

### LS-16

Before building a volume Volsa checks that Windows can still promise the memory it will hold (the values, or at most the budget and one slab), and says in a sentence when it cannot instead of failing.

Not yet met: no test, recorded check or measurement shows it.

### LS-17

Opening a stored zip takes no more than 1.2 times as long as the same files in a folder, and a compressed zip no more than 1.5 times (B10).

Not yet met: no test, recorded check or measurement shows it.

### LS-18

Labelling's input is made from the held volume for the run only, and can be a range of slices.

Not yet met: no test, recorded check or measurement shows it.

### LS-19

The smooth planes' curve is not worked out on the processor for a series past the budget, and the person is told why.

Not yet met: no test, recorded check or measurement shows it.

### LS-20

The budgets of section 4 are measured with `measure_big` and `volsa.exe` on the made-up studies, and the results recorded.

Not yet met: no test, recorded check or measurement shows it.

### LS-21

A slice of the series in the 3D view, grey and of one volume, is drawn from that volume where the graphics card already holds it whole (not halved to fit, not a preview, not of another series), as the plane views draw theirs: stepping through or playing the slices decodes, copies and uploads nothing, and the picture is the one the plane views draw of the same plane.

Not yet met: no test, recorded check or measurement shows it.

## KF: what Volsa keeps between runs (code review of 9 November 2026)

### KF-01

The measurements kept for a series are never written over before they have been read: a list changed while they were being read is written only once they have come, with them before its own, numbered on from theirs, at every step that can be undone.

Not yet met: no test, recorded check or measurement shows it.

### KF-02

A file of saved views that cannot be read is put aside under another name before a new one is written; it is never written over.

Not yet met: no test, recorded check or measurement shows it.

### KF-03

The measurements' file is never written in a form Volsa cannot read back: a value that is not a finite number is left out of a region's statistics, and a list holding one is not written and is said not to have been.

Not yet met: no test, recorded check or measurement shows it.

### KF-04

Of two saves of one series the later is the one left in the file; a save of another series never leaves this series' out.

Not yet met: no test, recorded check or measurement shows it.

### KF-05

Every file Volsa keeps between runs (saved views, measurements, preferences, what was chosen for labelling, where each series was left) is read and written by one rule, kept in one place: a file that is missing holds nothing; one that cannot be read holds nothing, is left alone, and is put aside under its own name with `.unread` after it before another is written in its place; a file is written beside itself and moved over the old one.

Not yet met: no test, recorded check or measurement shows it.

## SF: not stopping or standing still on large or unusual files (code review of 9 November 2026)

### SF-01

Where textures are made on the graphics card and filled, a card with no room for one is answered by giving up what was made and saying so to the caller, never by stopping Volsa; a mistake of the program's own made with room to spare still stops it, and what follows a lost device stops nothing.

Not yet met: no test, recorded check or measurement shows it.

### SF-02

Whether a scan is too thin or too large to label is decided from its sizes and its place alone, before the 32-bit copy a run is given is made; memory that is not to be had for that copy is refused, not fatal.

Not yet met: no test, recorded check or measurement shows it.

### SF-03

A file of many frames is read and parsed once for the volume built from it, however many slabs the volume is filled in.

Not yet met: no test, recorded check or measurement shows it.

### SF-04

Pairing the left and right parts of a label set takes work in proportion to the number of parts, up to the 65,535 a set may have.

Not yet met: no test, recorded check or measurement shows it.

### SF-05

Memory for a label file's values is asked for in a way that can be refused; a header that claims more than can be had is a file too large.

Not yet met: no test, recorded check or measurement shows it.

## SW: showing what is there (code review of 9 November 2026)

### SW-01

When the reading of an export ends, the slices of every series a viewport shows are asked for again, so a series chosen while it was being read is shown without being scrolled.

Not yet met: no test, recorded check or measurement shows it.

### SW-02

A measurement begun in a plane view is given up when that view shows another layer; every point of a measurement made there lies in one layer.

Not yet met: no test, recorded check or measurement shows it.

### SW-03

A region is drawn in a plane view along its own two half-widths, whichever way the view's sides run.

Not yet met: no test, recorded check or measurement shows it.

### SW-04

The tags window never lists a file of an export that is no longer the one open: a file named for it is let go of when another export is opened.

Not yet met: no test, recorded check or measurement shows it.

### SW-05

Once a volume is on the graphics card, by whichever way it was put there, it is the volume that is drawn and not the preview before it.

Not yet met: no test, recorded check or measurement shows it.

### SW-06

The window is not changed by a drag until the slice shown has given its own; the automatic window is then still taken.

Not yet met: no test, recorded check or measurement shows it.

### SW-07

A slice is shown by one convention however its file stores it, the same as the plane views': from above or from the front the patient's left is on the right of the screen while Radiological is on and on the left otherwise, with the front of the head at the top from above and the head at the top from the front; from the side the front of the head is on the left and the head at the top.

Not yet met: no test, recorded check or measurement shows it.

## PL: plugins (design: 2026-10-31-volsa-plugins-design.md)

### PL-01

Adding a plugin copies only the files its description lists, only after every check passes, into a folder named by the description's sum, and checks the copy again; a folder that fails a check is not copied and the first failure is said in a sentence.

Not yet met: no test, recorded check or measurement shows it.

### PL-02

Every listed file is checked for a plain name, being a regular file, its size and its SHA-256 when added; the network file again by the helper before every run.

Not yet met: no test, recorded check or measurement shows it.

### PL-03

A network that names a non-standard operator domain anywhere (subgraphs included), holds local functions, keeps data outside the listed files, or passes the reader's limits is refused.

Not yet met: no test, recorded check or measurement shows it.

### PL-04

A description missing any setting that changes the answer, or holding an unknown value, is refused with the field named.

Not yet met: no test, recorded check or measurement shows it.

### PL-05

The confirmation card shows "Added by you, not part of Volsa.

Not yet met: no test, recorded check or measurement shows it.

### PL-06

A plugin's memory is measured when it is added and on any new device or runtime; a run starts only where the measured need fits; the helper's ordinary memory is capped by the system at that need.

Not yet met: no test, recorded check or measurement shows it.

### PL-07

Plugin networks run only in the helper; when it fails, is stopped or ends early, Volsa keeps running and says why.

Not yet met: no test, recorded check or measurement shows it.

### PL-08

A scan of a modality the plugin does not list, or with none, is refused before anything runs.

Not yet met: no test, recorded check or measurement shows it.

### PL-09

When the scan's description names a contrast other than the plugin's, Volsa warns in plain words and runs only on confirmation; the mismatch is stamped on the result.

Not yet met: no test, recorded check or measurement shows it.

### PL-10

When the scan's description names no contrast, the result is stamped "Contrast not confirmed".

Not yet met: no test, recorded check or measurement shows it.

### PL-11

The banner and the stamps are on the result in the Labels tab, the plane and 3D captions, the kept files, a saved table and the exported CSV.

Not yet met: no test, recorded check or measurement shows it.

### PL-12

The grid follows `spacing_mm`, `axes` and `layout`; a whole grid is centred and its cut said; blocks cover every voxel; mapping back puts each label where its voxel lies, for every axis code.

Not yet met: no test, recorded check or measurement shows it.

### PL-13

Each scaling gives the figures section 8.3 defines.

Not yet met: no test, recorded check or measurement shows it.

### PL-14

Scores, chances and labels are finished as section 9.1 says; a label not named, a number not finite, or an answer of the wrong size stops the run with a sentence.

Not yet met: no test, recorded check or measurement shows it.

### PL-15

In blocks, each voxel takes its label from the nearest block's centre, and Volsa's memory does not grow with the number of parts.

Not yet met: no test, recorded check or measurement shows it.

### PL-16

SynthSeg's labels are unchanged: its golden tests pass unchanged.

Not yet met: no test, recorded check or measurement shows it.

### PL-17

Remove deletes Volsa's copy and keeps the results, which still name the plugin and version.

Not yet met: no test, recorded check or measurement shows it.

### PL-18

A plugin with the same id and another version replaces the old only after the person confirms, naming both versions.

Not yet met: no test, recorded check or measurement shows it.

### PL-19

Volsa never downloads a plugin, and shows a plugin's source only as text.

Not yet met: no test, recorded check or measurement shows it.

### PL-20

A description's words are shown only inside the "Added by you" frame, printable, cut to their lengths.

Not yet met: no test, recorded check or measurement shows it.

### PL-21

No scan value is written to disk to run a plugin.

Not yet met: no test, recorded check or measurement shows it.

### PL-22

Each plugin is an action "Run *name*" in the list of actions, found by search.

Not yet met: no test, recorded check or measurement shows it.

### PL-23

A plugin run and a labelling run never run at once; a new one stops the old.

Not yet met: no test, recorded check or measurement shows it.

### PL-24

The plugin screens work pressed in order in the window as it now is: "Add a plugin…" in the Tools tab asks for a folder and adds nothing; the card's Add adds the plugin and it is listed once measured; Run runs it on the scan in the scene, after Run anyway where it warns, and the labels say which plugin made them; Remove asks first and its Remove takes the plugin off the list.

Not yet met: no test, recorded check or measurement shows it.

### PL-25

While labels a plugin made are open on this series, its entry in the Tools tab shows a switch, "Show on the scan", that shows or hides all of their parts at once, and a "Strength" slider, from a tenth to whole, greyed while they are hidden, that sets how solid all of them are.

Not yet met: no test, recorded check or measurement shows it.

## EX: saying what kind of scan it is (12 November 2026)

### EX-01

The kind of a scan is told only from the scanner's own words that are in the vocabulary of the plain names, and from the modality its files state; never from a timing.

Not yet met: no test, recorded check or measurement shows it.

### EX-02

A way of making the picture is told before the contrast written with it (T2 FLAIR is a FLAIR, T1 FLAIR is its own kind, diffusion with ADC is the ADC map); kinds that do not go together are told as no kind.

Not yet met: no test, recorded check or measurement shows it.

### EX-03

What is bright and dark is not said where the files say something that could change it: a description that also writes a word for fat suppression, a dye, an inversion or a worked-out picture; a series of several volumes; a picture in colour.

Not yet met: no test, recorded check or measurement shows it.

### EX-04

How fine a scan is comes only from distances its files gave: the slices and their plane, the distance between them, the size of a pixel, and that from the other two sides it is no sharper than the distance between slices.

Not yet met: no test, recorded check or measurement shows it.

### EX-05

Every sentence describes a kind of scan and none the person's own: each ends with "This describes the kind of scan, not what yours shows.", none holds a word that suggests a finding, and a file that is no scan of the body is told only that.

Not yet met: no test, recorded check or measurement shows it.

### EX-06

The scanner's description is made printable before it is repeated, the sentences wrap within the narrowest panel, and nothing is drawn with no scan shown.

Not yet met: no test, recorded check or measurement shows it.

## LO: opening where you left off (12 November 2026)

### LO-01

A series opened again is put back as it was left: on the slice shown, in the window if the person had set one themselves, in the colours it was left in (CM-10), and zoomed, moved, flipped and turned as it was.

Not yet met: no test, recorded check or measurement shows it.

### LO-02

A study opened again opens on the series last shown in its first viewport, in place of the series Volsa would choose itself, when that series is still in the export.

Not yet met: no test, recorded check or measurement shows it.

### LO-03

A kept place never takes the place of what the person has done: it is put back only on a viewport that still shows its series and is still as choosing the series left it (the middle slice, fitted, Volsa's own window, not playing).

Not yet met: no test, recorded check or measurement shows it.

### LO-04

Nothing is written where the places are kept until what is kept for the open export has been read, so that Volsa's own starting place is never written over the one the person left; what was read for an export no longer open is ignored.

Not yet met: no test, recorded check or measurement shows it.

### LO-05

The file holds a hash for each series and each study (the hash the saved views are filed under), numbers, and a running count of what was written: no identifier, no description, no name, no path and no date or time.

Not yet met: no test, recorded check or measurement shows it.

### LO-06

The file holds places for at most 500 series and first series for at most 500 studies; past that the ones written longest ago are dropped, told by the running count and not by a time.

Not yet met: no test, recorded check or measurement shows it.

### LO-07

The file is read and written by the one rule every kept file follows (KF-05): missing, it holds nothing; one that cannot be read holds nothing, is left alone, and is put aside with `.unread` after its name before another is written; the places of other series are left as they are.

Not yet met: no test, recorded check or measurement shows it.

### LO-08

Numbers read from the file are trusted no further than a place can be: a slice past the last becomes the last; a number that is not a number, a zoom Volsa does not go to, a picture moved out of all reach or more than three quarter turns makes the place one that is ignored; a window is held as any window is.

Not yet met: no test, recorded check or measurement shows it.

### LO-09

A place is written when its series leaves its viewport, when another export is opened, when the window closes (before it has closed), and at a slow pace while the window is in use; not at every slice scrolled to.

Not yet met: no test, recorded check or measurement shows it.

## SL: sliders (13 November 2026)

### SL-01

The View tab has Brightness and Contrast sliders beside the W and L numbers, moving the same window: sliding right is brighter and sharper.

Not yet met: no test, recorded check or measurement shows it.

### SL-02

The View tab has a Slice slider (for a series of two slices or more) and a Speed slider for playback, each named for a screen reader and fitting the narrowest panel.

Not yet met: no test, recorded check or measurement shows it.

### SL-03

A series' card in the rail can be dragged and let go over any slice viewport, which then shows it; while it is carried its name follows the pointer and the viewport under it is outlined.

Not yet met: no test, recorded check or measurement shows it.

## VN: highlighting veins (13 November 2026)

### VN-01

The Tools tab has "Highlight veins" under "Part of Volsa", after labelling, with a line under its button that says it highlights thin dark tubes, mostly veins on an SWI or T2* scan, that it is a filter and not a trained model, that some are not veins and not every vein is found, and that it shows on top of any labels open; search finds it.

Not yet met: no test, recorded check or measurement shows it.

### VN-02

It runs only on a series whose volume is built and while no labels are being read or made; otherwise the line under the button says why.

Not yet met: no test, recorded check or measurement shows it.

### VN-03

The filter keeps thin dark tubes inside the head and not dark sheets, dark balls or the air round the head; a scan of one slice, one with nothing bright, and one with no tube are refused in a sentence; it stops when asked.

Not yet met: no test, recorded check or measurement shows it.

### VN-04

The result says who made it ("Dark-tube filter (no trained model)", on the processor, the day) and, when the series is not named as SWI or T2* in the series list, that what is highlighted may not be veins at all.

Not yet met: no test, recorded check or measurement shows it.

### VN-05

With labels open on the study, the tubes found are put onto them as one more part on their grid (a voxel of theirs is in a tube when any of 27 points spread through it falls in one), drawn over any part it had, and every part is counted again; the labels say in their notes that the part was added by a filter.

Not yet met: no test, recorded check or measurement shows it.

### VN-06

In the 3D view the veins are drawn through the other parts, as if they were glass: as strong as their strength where nothing is in front of them, and fainter where other parts are.

Not yet met: no test, recorded check or measurement shows it.

### VN-07

Labels open on a study, the veins found among them, are drawn over the slices of the Slices layout as over the planes, by the slice shader from the labels the graphics device already holds (nothing is copied or drawn on the processor): a line a screen pixel wide round each part, the inside tinted when they are filled, nothing when they are off, white round the part selected; only on series of the study they were opened on.

Not yet met: no test, recorded check or measurement shows it.

### VN-08

When labels are taken in, whether veins found, a brain labelled, a plugin's result or a label file read, the 3D view turns to its solids look (Parts), so that they are seen at once and not hidden inside the surface of the head; the camera is fitted to them as when the look is chosen.

Not yet met: no test, recorded check or measurement shows it.

### QS-01

While the scene shows a series whose description names it as phase ("PHA" or "phase", in any case, as GE's "FILT_PHA: 3D Ax eSWAN"), the Tools tab has "Susceptibility map" after "Highlight veins", with a button "Make a susceptibility map" and a line under it that says it works out an approximate map of how strongly tissue is drawn into the magnet's field, that veins and iron-rich areas show bright, that filtered phase gives smaller numbers than true, and that it is not a measurement; any other series is offered none; search finds it.

Not yet met: no test, recorded check or measurement shows it.

### QS-02

The map is asked for only of a phase series whose volume is built, whose files give its echo time and field strength, while no map is being made or shown; otherwise nothing is asked and the line under the button, and a notice, say why.

Not yet met: no test, recorded check or measurement shows it.

### QS-03

The map is worked out on a worker from the phase volume kept, on the phase's own grid in parts per billion, 0 outside the head found from the phase; phase is read as radians, thousandths of a radian or 12-bit turns; the main field is taken to run head to foot along whichever side of the scan lies so; the map is turned so that its strongest values are positive; what cannot be mapped (too few slices, no echo time or field strength, values that are not phase, no head) is refused in a sentence, and the phase stays shown.

Not yet met: no test, recorded check or measurement shows it.

### QS-04

When it is ready the map is shown in place of the phase in the 2D slices, the planes and the 3D view, each of which says "Susceptibility map (approximate), worked out from this phase"; every view showing it is set to the window centred on 0, 300 ppb wide, and not the phase's; values under the pointer are read in ppb.

Not yet met: no test, recorded check or measurement shows it.

### QS-05

While the map is shown its button reads "Back to the phase", which gives the map up and builds the series' own volume again the usual way, the view kept; opening another series, or another export, gives the map up too, and the state no longer says one is shown.

Not yet met: no test, recorded check or measurement shows it.

## SG: segmentations stored in DICOM (14 November 2026)

### SG-01

A file whose SOP class is Segmentation Storage is listed among the export's documents as "Segmentation", titled by its content label or else its series description, and never as a scan series, though it holds pixels.

Not yet met: no test, recorded check or measurement shows it.

### SG-02

Opened, the segmentation says it marks parts of a scan and offers "Open as labels".

Not yet met: no test, recorded check or measurement shows it.

### SG-03

BINARY masks (one bit a pixel, frames running on bit after bit, not starting on a whole byte) and FRACTIONAL masks (one byte a pixel, in the segment at half the maximum fractional value or more) are put into one grid, each frame's mask into the slice it lies on with its segment number; where segments overlap the larger number is kept.

Not yet met: no test, recorded check or measurement shows it.

### SG-04

The grid is placed from the frames' orientation, pixel spacing and positions: oblique frames, frames stored out of order, and whole slices with no frame are placed where the file says; frames between steps (unevenly spaced), frames off one grid, and a grid over 256 Mi voxels are refused in a sentence.

Not yet met: no test, recorded check or measurement shows it.

### SG-05

Compressed masks, masks cut short, damaged or truncated files and files that are not segmentations are refused in a sentence with no path, without stopping Volsa.

Not yet met: no test, recorded check or measurement shows it.

### SG-06

Read on a worker, each segment that marks a voxel is one part, named by its segment label (or "Segment N") and coloured by its recommended CIELab colour turned into sRGB (or the colour a label of its number has); the labels are drawn like any labels and are not saved as Volsa's own.

Not yet met: no test, recorded check or measurement shows it.

## UT-A: tidier tabs (15 November 2026)

### UT-A-01

The View, Measure and Labels tabs each have one fold, "More", drawn the same way in each, closed until it is opened; a click on its heading opens or closes it, and each tab's fold stays as it was left.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-02

In the View tab the W and L number boxes, "Smooth the planes" and "Link the views" are under More and not drawn while it is closed.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-03

The playback speed has no number box: the Speed slider says its speed, whole or to a half, in slices a second ("Speed 10 /s"), and is called "Playback speed" for a screen reader.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-04

In the Measure tab the Angle and Region tools and "Save as JSON…" are under More; Move, Ruler, Marker, Undo, Redo, the list, "Save as CSV…" and "Clear all" stay in sight.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-05

In the Labels tab "Save as…" (labels Volsa made, as a file), "Names…" and the On planes choice (Off, Outline, Filled) are under More; "Save as CSV…", "Show all" and "Close" stay in sight.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-06

In the Tools tab the plugins added and "Add a plugin…" are in a fold "Added by you", closed until it is opened, and open to begin with once a plugin has been added or is being added.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-07

Search finds every action moved into a fold; the line under its result says where it lives with the fold ("In the Measure tab, under More"), and choosing it runs it and opens that fold, so that what it did is in sight in its tab.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-08

The help names what is under More as the window draws it, and says it is under More.

Not yet met: no test, recorded check or measurement shows it.

## UT-B: the slice's own menu (15 November 2026)

### UT-B-01

A right-click on a slice, without dragging, opens a menu that offers, in this order: Fit, Mirror across, Mirror down, Turn, Reset view, Auto brightness, Save this slice as a picture…, Show tags.

Not yet met: no test, recorded check or measurement shows it.

### UT-B-02

Dragging with the right button still sets the window and opens no menu.

Not yet met: no test, recorded check or measurement shows it.

### UT-B-03

Reset view puts the picture back as it was first shown: fitted (no zoom, no pan), not mirrored, not turned, with the Auto window, in grey (CM-10); the slice shown is kept.

Not yet met: no test, recorded check or measurement shows it.

### UT-B-04

Save this slice as a picture… asks where to save, offering the name `volsa-slice.png`, and writes the whole slice as it is shown: each pixel grey through the window (black at its low end and below, white at its high end and above), or in the map the scan is shown in, with its legend beneath (CM-09), or in its own colours for a slice stored in colour, mirrored and turned the way it is shown, one pixel of the file to each pixel of the slice.

Not yet met: no test, recorded check or measurement shows it.

### UT-B-05

The saved picture holds nothing but pixels: no words over it and no text, time or other chunk in the file (only IHDR, IDAT and IEND), whether the patient's details are shown or not.

Not yet met: no test, recorded check or measurement shows it.

## UT-C: settings, keys and the rail (15 November 2026)

### UT-C-01

A Settings window opens from "Settings…" in the top bar's `⋯` menu and by Ctrl+, , over the pictures as About does, and closes with Esc.

Not yet met: no test, recorded check or measurement shows it.

### UT-C-02

The top bar's theme button shows the theme in use and opens a menu of System, Light and Dark with that one marked; each asks for its own theme.

Not yet met: no test, recorded check or measurement shows it.

### UT-C-03

The `⋯` menu holds Settings…, Full screen, Where the log is and About, in that order, and nothing else: not the interface size, which is in Settings, and not "Show help", which the `?` beside it does.

Not yet met: no test, recorded check or measurement shows it.

### UT-C-04

Ctrl+1 to Ctrl+5 show the tabs View, Measure, 3D, Labels and Tools, and M still shows Measure; S shows the slices, T the three planes and D the 3D view alone, while the scan has a 3D view; none of these keys was used before, the digits alone still set the viewports and Ctrl+0 is still the usual size.

Not yet met: no test, recorded check or measurement shows it.

### UT-C-05

While a scan is listed and more than one view of slices is shown, the rail says above its scans, quietly and on as many lines as it needs, "Drag a scan onto a view to show it there."; with one view, the 3D view alone, or nothing to drag, it says nothing of dragging.

Not yet met: no test, recorded check or measurement shows it.

### UT-C-06

A scan card's menu holds only "Show the file's tags"; showing the scan in the selected view is the card's own click.

Not yet met: no test, recorded check or measurement shows it.

### UT-A-09

The tabs use the panel's width: sliders run as wide as the panel leaves beside their words; rows of buttons (brightness settings, picture, 3D looks and sides, measuring tools, undo and redo) share the width evenly, as many to a line as fit their widest words and balanced between lines (six as three and three); single switches and Play span the panel.

Not yet met: no test, recorded check or measurement shows it.

## ST: the stopwatch (design: 2026-12-02-volsa-stage-design.md, part 1)

### ST-01

Every frame of the window's thread is timed by phase: taking in the workers' reports and reducing them; upkeep (remembering the window, playback, the small pictures, a file's tags); the bars and the rail; the pictures (slices, planes and 3D); what was handed to the graphics card for them (slabs of a volume, labels, a slice, a curve); the tab panel; the notices, floating windows, keys and search; applying the frame's actions; and painting, which is what the frame took outside Volsa's own code, without the wait for the screen.

Not yet met: no test, recorded check or measurement shows it.

### ST-02

The last 512 frames are kept, oldest first, in room made once: recording a frame, and summing the frames up, allocate nothing.

Not yet met: no test, recorded check or measurement shows it.

### ST-03

From the frames kept: the usual frame (the median), the 99th in a hundred, the worst, how many took longer than 16.7 ms and than 33 ms, and for the worst frame the phase that took longest.

Not yet met: no test, recorded check or measurement shows it.

### ST-04

A pass the interface draws again before showing it is part of the same frame; a frame begun and never drawn (a window out of sight) is kept as far as it got and is not given another frame's painting.

Not yet met: no test, recorded check or measurement shows it.

### ST-05

Timing asks for no frame: a window at rest stays at rest, with the speed line shown or not.

Not yet met: no test, recorded check or measurement shows it.

### ST-06

The speed line is one action, "Show or hide how long frames take", found in the search by "speed", "slow" and "frame" among other words, on no key.

Not yet met: no test, recorded check or measurement shows it.

### ST-07

Started with `VOLSA_REHEARSE` set to the path of a file and a study on its command line, Volsa plays a fixed script once the scan it opens is on the screen and its volume on the graphics card: to the first slice and on a slice a frame to the last; the window changed in 120 small steps, back to where it was; the pointer across a slice; the 3D view alone, turned in 120 steps and left to come to rest; the three planes, the pointer across each and the position dragged across each; the slices again; and another series of the export shown, then the first again.

Not yet met: no test, recorded check or measurement shows it.

### ST-08

Each stage is summed up apart, the frames before the script as a stage of their own: how many frames, how long it lasted by the clock, the median, the 99th in a hundred, the worst, how many over 16.7 ms and over 33 ms, and the worst frame's longest phase; with them, the time from the window being made to the first slice shown and to the volume on the card.

Not yet met: no test, recorded check or measurement shows it.

### ST-09

The file a rehearsal writes holds times, counts, the names of its stages and of the phases, the scan's dimensions and the graphics adapter's name, and nothing else: no path, no file's name and no tag of the scan.

Not yet met: no test, recorded check or measurement shows it.

### ST-10

A rehearsal, like a picture of the window, reads and writes none of what Volsa keeps between runs (preferences, places, annotations, the log).

Not yet met: no test, recorded check or measurement shows it.

### ST-11

For the made-up CT of 512 x 512 x 600 on a discrete card: a step through slices, a window change and a pointer move each take under 8 ms on the window's thread at the 99th frame in a hundred, and no frame takes over 33 ms anywhere in the rehearsal once the scan is on the card.

Not yet met: no test, recorded check or measurement shows it.

## NV: the window never waits (design: 2026-12-02-volsa-stage-design.md, part 2)

### NV-01

The value under the pointer on a plane view is that of the voxel the point lies in, read where it lies: of a volume put away on disk one number is read, and no slab is brought back into memory.

Not yet met: no test, recorded check or measurement shows it.

### NV-02

A click on the scan in the 3D view is answered by a worker, which follows the line of sight reading each value where it lies.

Not yet met: no test, recorded check or measurement shows it.

### NV-03

Clicks in the 3D view are answered in the order they were made, and the tool in hand acts on each answer once: navigating, the position moves there, and the second click of a double-click also puts it in the middle; the marker places a marker; the ruler takes two answers, one for each end, and a click that met nothing leaves it open and says so.

Not yet met: no test, recorded check or measurement shows it.

### NV-04

An answer to a click made on a series the 3D view no longer shows, or with a tool no longer in hand, places nothing and is let go.

Not yet met: no test, recorded check or measurement shows it.

### NV-05

A volume whose slices the viewports do not draw from the graphics card (one volume of several, or a series in colour) is not put away on disk when the card holds it: its slices would be read from disk on the window's thread at every step.

Not yet met: no test, recorded check or measurement shows it.

### NV-06

The Auto, Soft and Hard windows of a slice are worked out from one count of its values, and are the windows each preset's own count gave, to the bit, for unsigned, signed, rescaled and 32-bit values, for values far outside the rest, and for a slice with nothing to count.

Not yet met: no test, recorded check or measurement shows it.

### NV-07

The windows of the slices of the volume kept are remembered by slice: stepping back to a slice already seen says the same windows and works nothing out.

Not yet met: no test, recorded check or measurement shows it.

### NV-08

Windows asked for a slice that a newer step has overtaken, and that no viewport shows any more, are not worked out.

Not yet met: no test, recorded check or measurement shows it.

### NV-09

While an export is indexed, its progress is said at once for the first file, then about ten times a second at most (and no sooner than four times as long as the last report took to make), and once at the end; each report is handed over whole and none is copied for the window.

Not yet met: no test, recorded check or measurement shows it.

### NV-10

While the volume of a series is being built, a slice already decoded into it is shown from it: a worker copies it out, and it is held and announced as a decoded slice is, with its own windows.

Not yet met: no test, recorded check or measurement shows it.

### NV-11

A volume the graphics card turns down is not made smaller on the window's thread.

Not yet met: no test, recorded check or measurement shows it.

## NW: the window's thread hands data to the card without doing the heavy work (2 December 2026)

### NW-01

While a volume is handed to the card the window's thread reads no slab of it, in memory or put away on disk, converts no value and does not look for the smallest and largest: a thread of the hand-over's own makes each slab ready as the texels the texture stores, one slab ahead, and never touches the card.

Not yet met: no test, recorded check or measurement shows it.

### NW-02

In one frame the window's thread hands the card at most 16 MiB of a volume, in whole slices, and one slice at least however large; labels new to the card are handed over under the same figure and in the frames a volume leaves free, so that one frame hands over one frame's bytes.

Not yet met: no test, recorded check or measurement shows it.

### NW-03

What the card holds after such a hand-over is, to the bit, what it held when the window's thread made the texels itself: for volumes held as unsigned, signed and 32-bit numbers, in one texture or several, whatever the bytes a step, in slabs kept in memory or put away.

Not yet met: no test, recorded check or measurement shows it.

### NW-04

A label set is handed to the card a little each frame and nothing draws from it, on a plane, a slice or in 3D, before its last slice is there; the blocks that hold no part are found from the whole set.

Not yet met: no test, recorded check or measurement shows it.

### NW-05

The preview of a long series is made ready for the card by the worker that makes it: its values as the card holds them, and the largest in each block.

Not yet met: no test, recorded check or measurement shows it.

### NW-06

The window's thread never waits for the card to time a picture: one to be timed is handed over, and its time is taken in at a later frame, from the card's own stamps of the start and end of the pass where it gives them, otherwise by the clock from the handing over, with the card idle, to its saying it is done.

Not yet met: no test, recorded check or measurement shows it.

### NW-07

What the first scan needs built on the card is built before it is opened and not at its first use: what finds the largest value in each block of a volume, what makes the curve for smooth planes and what finds the blocks of labels that hold no part, a piece a frame from the window's second frame on, the first frame being drawn as soon as before; the preview is drawn with the volume's own compiled shader.

Not yet met: no test, recorded check or measurement shows it.

### NW-08

A saved picture's file, of the 3D view or of a slice, is made and written by a worker, which says how it went; the window says "Saving…" meanwhile.

Not yet met: no test, recorded check or measurement shows it.

## CM: colour and invert (2 December 2026; design: 2026-12-02-volsa-stage-design.md)

### CM-01

The graphics card holds one colour table for the window's device: a texture of 256 colours to a row and a row to each map, made once and shared.

Not yet met: no test, recorded check or measurement shows it.

### CM-02

Grey is how every scan is first shown, and a picture in grey is the picture Volsa drew before it had colour, to the last bit: the shaders write a value's share of the window as its grey, as they always did, and read no table for it.

Not yet met: no test, recorded check or measurement shows it.

### CM-03

Besides grey there are four maps, each worked out from a few stated numbers and taken from no published table: Warm (black, through red and yellow, to white), Dusk (dark violet, through pink and orange, to pale yellow), Sea (dark purple, through blue and green, to light yellow) and Blue to red (blue, through a pale grey at the middle of the window, to red).

Not yet met: no test, recorded check or measurement shows it.

### CM-04

Invert reads a map the other way round: the low end of the window in the colour of the high end.

Not yet met: no test, recorded check or measurement shows it.

### CM-05

One convention everywhere: the colours are the scan's, not a view's.

Not yet met: no test, recorded check or measurement shows it.

### CM-06

The View tab has, under Brightness, a part headed Colour: a button for each map, the one in use drawn pressed, and the switch "Invert the colours".

Not yet met: no test, recorded check or measurement shows it.

### CM-07

A picture stored in colour is drawn in its own colours and is offered no map: its buttons and Invert are greyed and say "This picture is stored in its own colours, so no colour map fits it.", the key does nothing, the state takes no colour for it, and none kept for it is taken up.

Not yet met: no test, recorded check or measurement shows it.

### CM-08

Every picture shown in anything but plain grey carries a legend in its bottom right corner: the map as a bar from the colour of the window's low end to that of its high end, drawn on the card from the table itself; the values at the two ends, which are the ends of the window written as the window's own numbers are, in the scan's unit; and the map's name, with ", inverted" when it is.

Not yet met: no test, recorded check or measurement shows it.

### CM-09

A slice saved as a picture is in the colours it is shown in, and in anything but plain grey has a band of pixels beneath it: the map's bar with a line round it, under its ends the same two values the legend shows, and beneath them the map's name with "inverted" when it is, in capitals 5 pixels by 7 drawn for the purpose (a character with no letter is a box).

Not yet met: no test, recorded check or measurement shows it.

### CM-10

A scan's colours are kept with the place it was left at (LO-01) and taken up when it is opened again: the map as a number that a map keeps for ever, and whether it was inverted.

Not yet met: no test, recorded check or measurement shows it.

### CM-11

What is drawn over a picture keeps its own colours and can be read on every map: the lines round labelled parts, and the veins, are drawn in the parts' colours over the map, and a filled part is tinted from the colour beneath as it is in grey; words over a picture have dark copies all round them, and the scale bars, the legend's bar and the lines of measurements a dark line beneath, so that they show where a map, or Invert, makes the picture light.

Not yet met: no test, recorded check or measurement shows it.

## LT: lit 3D (design: 2026-12-02-volsa-lit-3d-design.md)

### LT-01

In even light the Surface look is the picture it was before there was a choice of light, to the pixel: from each side, turned, at coarse steps, with empty blocks stepped over, cut open and with the slice drawn in it, on a graphics card and on software graphics.

Not yet met: no test, recorded check or measurement shows it.

### LT-02

The light changes nothing but the Surface look: the see-through and brightest-value looks are as they were whatever the light, the Parts look keeps its own lighting, and a point picked in the 3D view is the same in either light.

Not yet met: no test, recorded check or measurement shows it.

### LT-03

A lit surface is lit from the upper left of the picture, a little in front: the side towards the light is brighter than the side away.

Not yet met: no test, recorded check or measurement shows it.

### LT-04

What stands between a surface and the light throws a shadow on it: a ball held before a wall darkens the wall behind it, as the light goes, and no pixel elsewhere.

Not yet met: no test, recorded check or measurement shows it.

### LT-05

Hollows are darker: the floor of a pit is darker than open surface of the same value facing the same way, where the side light reaches both, and is not black; with no pit the two are alike.

Not yet met: no test, recorded check or measurement shows it.

### LT-06

A still, lit view is drawn 48 times, each picture counted into an average on the card, and then no more: after the 48th nothing asks the window to draw again, and no picture of the scene is drawn while nothing changes.

Not yet met: no test, recorded check or measurement shows it.

### LT-07

Any change starts the pictures again from the first: the view, the window, a cut, the look or the light, the size the scene is laid out at, the size of its picture, and another volume or picture on the card.

Not yet met: no test, recorded check or measurement shows it.

### LT-08

The picture after 48 differs from the picture after 24 by less than three quarters of a grey level of 255 on the whole and by no more than sixteen at any pixel, while one picture alone is speckled where the average is smooth.

Not yet met: no test, recorded check or measurement shows it.

### LT-09

A lit picture takes no memory on the card but the one average, eight bytes for each pixel of the picture, which a picture of another size replaces and even light gives back.

Not yet met: no test, recorded check or measurement shows it.

### LT-10

The pacing's choices are unchanged for the same times: a scene that is not lit is drawn, moving and still, exactly as finely as before.

Not yet met: no test, recorded check or measurement shows it.

### LT-11

The 3D tab has Light, with Lit and Even, each an action of the list; the one in use is not asked for again; L switches between them.

Not yet met: no test, recorded check or measurement shows it.

### LT-12

The choice of light is the person's: lit as Volsa first starts, kept between runs in the preferences as `lit` or `even`, and kept when another scan or another folder is opened.

Not yet met: no test, recorded check or measurement shows it.

### LT-13

A lit picture says "Lit from the upper left in one pale tone: shadows are drawn, not measured." in its corner: on the screen, among the scene's words, and in a saved picture and each picture of a saved turntable, written into its top left corner with a dark copy behind.

Not yet met: no test, recorded check or measurement shows it.

### LT-14

A lit picture that is saved is the sharpened one, the average of all 48, and not one speckled picture; each picture of a lit turntable is the average of 16.

Not yet met: no test, recorded check or measurement shows it.

### LT-15

A lit surface is drawn mostly in one pale tone, as a cast of it would be, and not in the grey the window makes of its own values, so that the light shows its shape where the scan is dark: a surface that even light draws dim is pale where the side light falls on it squarely, and the side away from the light is still the darker.

Not yet met: no test, recorded check or measurement shows it.

## BL: open in a blink (design: 2026-12-02-volsa-open-in-a-blink-design.md)

### BL-01

The finished index does not depend on the order the files were read in: a series is described from the first of its files by name and lists its files as reading in name order would, whichever arrived first.

Not yet met: no test, recorded check or measurement shows it.

### BL-02

A report of progress names a series as read first only when the stretch of files it was sought in has been read whole, and only when that stretch is whole folders or holds the files of that one series and nothing else.

Not yet met: no test, recorded check or measurement shows it.

### BL-03

The files read to find the series to read first are bounded however large the export: 64 scouts at most (the first file of each folder, of the largest folders if there are more, and the rest spread evenly through folders of more than 512 files) and 24 more for each end of the stretch.

Not yet met: no test, recorded check or measurement shows it.

### BL-04

Every file is read once: a scout's header is kept and not read again, whether it lies in the stretch read first or not.

Not yet met: no test, recorded check or measurement shows it.

### BL-05

A source that cannot say its names, and an export of fewer than 64 files, are read in turn in name order as before, say their progress as before and name no series as read first.

Not yet met: no test, recorded check or measurement shows it.

### BL-06

A file that cannot be read ends the reading with its error, as before, whichever part of the reading meets it.

Not yet met: no test, recorded check or measurement shows it.

### BL-07

The series read first can be decoded while the rest of the export is still being read: its files and no others, by their names, through a reader of its own.

Not yet met: no test, recorded check or measurement shows it.

### BL-08

A series read first is shown in the first viewport at once, at its middle slice, as the end of reading shows a series: only if that viewport is free, the series is the one that would be opened from what has been read so far, and an export is being read.

Not yet met: no test, recorded check or measurement shows it.

### BL-09

Anything the person does to what is shown makes the early pick theirs: choosing a series, moving through slices, the view or the window of a viewport, the layout, pressing in a viewport, turning or cutting the 3D view, moving a plane, measuring, opening labels or a document, or starting work on the series.

Not yet met: no test, recorded check or measurement shows it.

### BL-10

When the export has been read through, an untouched early pick gives way to a more detailed series, or to the series shown last time when what is kept has been read, once; a touched one stays as the person has it and is never written as Volsa's own choice.

Not yet met: no test, recorded check or measurement shows it.

### BL-11

Opening another export while the first is being read shows nothing of the first: the state is emptied, what a worker still says of the first (its index so far, that it is finished, that it failed, the series read first or let go of) is told by its number and changes nothing, and a worker gives nothing of an export that is no longer being read to be decoded.

Not yet met: no test, recorded check or measurement shows it.

### BL-12

A series read first that a later report lists differently held more than was read: the workers let go of every slice and volume made of it at once, as if the export were opened afresh, and read no more of it until the reading ends; no viewport shows it from then, and the end of reading opens the most detailed series as it always did.

Not yet met: no test, recorded check or measurement shows it.

### BL-13

From the moment something to open is chosen or dropped until the first of it has been read, the middle of the window says "Opening your scans.

Not yet met: no test, recorded check or measurement shows it.

### BL-14

On the made-up disc of forty series in 8,000 files, laid out as a folder for each series, as one flat folder and as a compressed zip, the series shown early is the most detailed one and is the series shown when the disc has been read through.

Not yet met: no test, recorded check or measurement shows it.

### BL-15

Labels named when Volsa is started are opened on the series shown when the export has been read through, not on a series shown early.

Not yet met: no test, recorded check or measurement shows it.

## WP-F: the fit, for the wipe between two dates (design: 2026-12-03-volsa-wipe-design.md, part 3)

### WP-F1

The fit finds the turn and move a made-up pair was made with, within 1 mm at the worst corner of the first scan and within 1 degree: the same head on two dates, 256 x 256 x 200 voxels of 1 mm, the second turned a few degrees about each axis and moved 1 to 2 cm, with a bead more and noise and shading of its own.

Not yet met: no test, recorded check or measurement shows it.

### WP-F2

The same holds for a pair whose second scan's brightness is turned upside down, for thick slices (0.9 x 0.9 x 3 mm) against 1 mm cubes, and for two kinds of scan little alike.

Not yet met: no test, recorded check or measurement shows it.

### WP-F3

Two scans already lined up are said to be: when they match and the best fit moves no corner of the first scan more than 4 mm for less than 0.02 in likeness, the outcome is `AsScanned`, nothing is moved (`to_use` gives no turn and no move) and `already_lined_up` says so.

Not yet met: no test, recorded check or measurement shows it.

### WP-F4

A fit is used only when it is clearly better: the second covers a tenth or more of the first (of its mask), the likeness (entropy correlation coefficient) is 0.08 or more, the fit stands out by 0.14 or more from fits 8 mm or 8 mm of turn away, and a fit that moves the scans gains 0.02 or more on them as scanned.

Not yet met: no test, recorded check or measurement shows it.

### WP-F5

The search starts from several places and turns on the coarsest copies (as scanned, the middles together and the centres of brightness together, each with no turn and with 15 degrees either way about each axis), climbs each a little, climbs the best three to the end, climbs each of those on every size between the coarsest and the finest, and refines the one most alike on the last of them: a head turned 20 degrees about one axis and 12 about another is found within the budget.

Not yet met: no test, recorded check or measurement shows it.

### WP-F6

A mask on the first scan says how much each voxel counts, from 0 to 1, so that a fit can be made on the head alone; without one every voxel counts.

Not yet met: no test, recorded check or measurement shows it.

### WP-F7

The same pair always gives the same fit: no random numbers, the pieces of each sum added in a fixed order, whatever the number of threads; a held volume gives the fit its values give.

Not yet met: no test, recorded check or measurement shows it.

### WP-F8

The fit is bounded and can be given up: a fixed most of likenesses at each size and a fixed number of starts; asked to give up, it ends within 50 ms, and once told it stops at the next asking.

Not yet met: no test, recorded check or measurement shows it.

### WP-F9

A fit says how far it can be trusted: sure, and kept rare (standing out by 0.3 or more, alike by 0.25 or more, covering half or more of the first scan), fair (used, but less than that), or none (not to be used); and how much it gained, and how much of the first scan it covers.

Not yet met: no test, recorded check or measurement shows it.

### WP-F10

The search keeps to where the scans overlap: what it climbs is the likeness lowered in proportion where the second covers less than half of what it covers from the best start, and it looks at nothing turned more than 30 degrees, or moved more than half the shorter scan's longest side, from every start.

Not yet met: no test, recorded check or measurement shows it.

### WP-F11

A brightness that slopes across each scan is evened out before the scans are compared: the mean difference of the logarithm of brightness between neighbouring voxels of the head within one tissue (differing by less than a tenth), along each axis, is divided out of each scan's copies, unless steeper than half the brightness in 100 mm.

Not yet met: no test, recorded check or measurement shows it.

### WP-F12

Only the head counts: the head is found in each scan's finest copy (the brightness that parts its histogram best, the class its border is mostly not of, a band of 4 mm of air round it, holes filled, the largest piece kept) and only the first scan's head, within the mask where there is one, counts.

Not yet met: no test, recorded check or measurement shows it.

### WP-F13

Two scans of different voxel sizes are compared as the coarser sees the head: along each axis, each copy is averaged over the length of the other's voxel there, in part at the ends, where that is a quarter longer than its own or more.

Not yet met: no test, recorded check or measurement shows it.

### WP-F14

Every pair of six looks of the made-up head (T1-, T2-, FLAIR-, PD- and diffusion-like, and pure noise standing for a phase map) on two visits, in four layouts of axial, coronal and sagittal stacks, thin and thick, with and without a slope of brightness, ends within 1 mm of the truth or refused; no fit used is wrong by more than 2 mm; the noise look is always refused.

Not yet met: no test, recorded check or measurement shows it.

### WP-F15

The thresholds hold on scans as unclean as real heads, and on made-up fits near the thresholds: made-up pairs with tissue texture, a visit's blotches of brightness, softer edges and eight times the noise, whose true fits are 0.22 to 0.25 alike, are used and the head against unrelated shapes refused; fourteen made-up fits near the thresholds (likeness before and after, standout) are judged right or wrong as they are marked, and none of the right ones is sure.

Not yet met: no test, recorded check or measurement shows it.

### WP-F16

Two places that fit nearly as well are not chosen between: where another of the fits climbed to the finest copies, more than 16 mm from the one chosen (in the move and the turn at the corners), is 0.8 as alike or more, the fit is not used (`Failed`, no peak) and the scans are shown as scanned.

Not yet met: no test, recorded check or measurement shows it.

## WP: the wipe between two dates (design: 2026-12-03-volsa-wipe-design.md, parts 1, 2 and 4)

### WP-01

The Frame of Reference of each series is kept only as a 64-bit digest; the identifier itself is never kept, logged or shown.

Not yet met: no test, recorded check or measurement shows it.

### WP-02

Adding an export changes nothing shown: the views, the 3D view and the export's number stay as they were; its scans join the list while it is read, under their dates, and the export is listed as one export holding both would be.

Not yet met: no test, recorded check or measurement shows it.

### WP-03

A file of an added export is named with a prefix that begins with a character no file can be named with and says which export it is; the names of the first export do not change, and no two names collide; both exports' files are read from the one source.

Not yet met: no test, recorded check or measurement shows it.

### WP-04

Nothing is added while an export is being opened or added; what a worker says of an add once another export has been opened changes nothing, and nothing of it is joined.

Not yet met: no test, recorded check or measurement shows it.

### WP-05

Left of the line the picture is the scan shown and right of it the scan compared, each to the pixel as it is drawn alone, wherever the line is; a scan compared with itself is the one picture; a scan placed elsewhere is read through the lining up at the same point of the patient.

Not yet met: no test, recorded check or measurement shows it.

### WP-06

The card's ledger never answers that more fits than the card has; the scan compared gives way before the scan shown, for the scan shown or the labels, and the scan shown never gives way.

Not yet met: no test, recorded check or measurement shows it.

### WP-07

The scan compared is built on the workers beside the scan shown, which is never given up; it is counted in the memory budget with it; it is halved until it fits one texture and the ledger's room, and one that no halving fits is refused with a sentence.

Not yet met: no test, recorded check or measurement shows it.

### WP-08

Stopping the comparison, or showing another scan in its view, ends it and lets the scan compared go, on the processor and on the card; one let go of before it is built is not kept.

Not yet met: no test, recorded check or measurement shows it.

### WP-09

The scan compared is handed to the card in paced pieces of whole slices, never more than a frame's bytes, and only in frames the scan shown and the labels leave free.

Not yet met: no test, recorded check or measurement shows it.

### WP-10

The line is dragged by its grip and follows the pointer; a drag away from it is not its; Alt with an arrow moves it; the flick shows all of the scan shown, all of the scan compared, then half and half; it stays within the view.

Not yet met: no test, recorded check or measurement shows it.

### WP-11

Each scan has its own window and its own colours; what is changed applies to the side last pointed at.

Not yet met: no test, recorded check or measurement shows it.

### WP-12

Each top corner names its scan and its date; the left says how the two were lined up, and that the files name two people where they do; the right says while the scan compared is read, at half detail, or why it cannot be compared.

Not yet met: no test, recorded check or measurement shows it.

### WP-13

Comparing is greyed with a reason where the scan shown cannot be drawn whole from the card (a picture in colour, one volume of several, a scan held halved, another view chosen), where there is no other scan, and while an export is still being read; greyed, it does nothing.

Not yet met: no test, recorded check or measurement shows it.

### WP-14

Two scans of different sittings are lined up on a worker once the scan compared is ready, said with how far it has got, a twentieth at a time; the fit is given up when the comparison stops; the made-up pair is lined up within 1 mm and 1 degree, within 3 s.

Not yet met: no test, recorded check or measurement shows it.

### WP-15

A fit is found once for each pair of dates (each a Frame of Reference) and used for every scan of the two dates, whatever its kind: diffusion, ADC, perfusion, phase, any plane.

Not yet met: no test, recorded check or measurement shows it.

### WP-16

A fit that finds nothing to put right (it moves nothing, or does not better the scans as scanned) says "Already lined up as scanned", never that it could not line them up.

Not yet met: no test, recorded check or measurement shows it.

### WP-17

Nothing the window says of two scans compared speaks of a difference in the body: no "change", "grown", "new", "progress", "worse", "better" or the like.

Not yet met: no test, recorded check or measurement shows it.

### WP-18

No value of the scan compared is read as the scan shown's: right of the line the value under the pointer is the scan compared's, read in its own place through the lining up and its own placement, in its own unit, and says so; left of it, the scan shown's.

Not yet met: no test, recorded check or measurement shows it.

### WP-19

Where two dates have more than one pair of anatomical scans, two pairs are lined up and compared: if their fits agree (no corner of a 180 mm box about the first scan's middle moves 4 mm or more between them) the better is used and nothing more is said; if they disagree, the one that stands out more is used and the view says it is a fair match.

Not yet met: no test, recorded check or measurement shows it.

## WP-H: lining up by hand, fine-tuning and locking (design: 2026-12-03-volsa-hand-lineup-design.md)

### WP-H1

A fit hands back up to three places it found, the one chosen first and the others by likeness on the finest copies, best first; a place within 16 mm of a better one, or covering less than a tenth, is left out.

Not yet met: no test, recorded check or measurement shows it.

### WP-H2

Where Volsa's checks refuse its line-up and it has a guess, the view shows the best guess saying "Volsa's best guess, not confirmed: check it", written in amber, with "Guess 2 of 3" where there are several; Next guess steps through them, round again; the Line up switch shows the two as scanned in one action, and a guess is not fitted again.

Not yet met: no test, recorded check or measurement shows it.

### WP-H3

A left drag in a view lined up by hand moves the scan compared as far, in the patient, as the pointer moved on the screen at the view's own scale, in the view's plane, at any zoom and whatever the view's mirroring, quarter turns or convention.

Not yet met: no test, recorded check or measurement shows it.

### WP-H4

Shift with a left drag turns the scan compared about the axis out of the screen and the patient point under where the drag began, anticlockwise as seen for a pointer going anticlockwise; the turn waits until the pointer, the pointer before it and the way between them are 8 points or more from where the drag began.

Not yet met: no test, recorded check or measurement shows it.

### WP-H5

In the view lined up by hand, the arrows move the scan 1 mm in the view's plane (5 mm with Shift; Alt with an arrow stays the line's), Enter locks, Ctrl+Z takes back and Esc cancels; Q and E turn it 1 degree (5 with Shift) about the middle of the slice shown, however the view is zoomed and moved, A and Z move it 1 mm through the slices (5 with Shift).

Not yet met: no test, recorded check or measurement shows it.

### WP-H6

Lining up by hand begins from what is shown (Volsa's line-up, the guess shown, or the two as scanned) and turns the switch on; Cancel puts the placement and the switch back exactly; Undo steps back one drag or key at a time, the last 100 kept; a step asks nothing of the workers.

Not yet met: no test, recorded check or measurement shows it.

### WP-H7

A lock is for the two dates: every scan of one is placed by it against every scan of the other, in every view comparing them, and either way round (turned back); nothing moves it, and a late fit of Volsa's leaves it shown; Unlock adjusts from it, and Cancel then leaves it locked as it was.

Not yet met: no test, recorded check or measurement shows it.

### WP-H8

The hand line-up wins over Volsa's while it exists; Forget gives Volsa's own back (asking for it where none is kept) and forgets the lock here and on this computer.

Not yet met: no test, recorded check or measurement shows it.

### WP-H9

A lock of two dates with Frames of Reference is kept on this computer in `places.json`, under the two 64-bit digests (never the identifiers), as six numbers and who lined it up; read back with an export's places, it shows the two locked as they were; at most 500 are kept, the oldest dropped first; a lock that does not read as one (a number that is not one, a turn past half a turn, a move past 1000 mm, an unknown who, a key that is not two digests) is left out and the file's places kept.

Not yet met: no test, recorded check or measurement shows it.

### WP-H10

Fine-tune searches from the person's placement alone, within 10 degrees about each axis and 15 mm, coarse to fine; it is confirmed only when it passes the fit's floors of cover, likeness and standout, stays within its bounds, and is at least as alike as the person's placement on the finest copies; a placement right already is confirmed, not refused; shapes that are not a head are not confirmed from any start.

Not yet met: no test, recorded check or measurement shows it.

### WP-H11

Fine-tune runs on a worker on the same anatomical pairs as Volsa's line-up, from the person's placement, two pairs agreeing within 4 mm or the match is fair; a confirmed one moves the scan and says "Lined up by hand, fine-tuned by Volsa"; a refused one leaves the person's placement and says "Volsa could not confirm this: lined up by hand"; while it runs nothing is stepped, taken back or fine-tuned again; its answer after Cancel, after the comparison stopped, for other dates, or for a go begun since from another placement changes nothing; dates with no anatomical pair cannot be fine-tuned and say why.

Not yet met: no test, recorded check or measurement shows it.

### WP-H12

The view always says who lined the two up: "Lining up by hand: drag to move, Shift+drag to turn" while adjusting; locked, "Lined up by hand", "Lined up by hand, fine-tuned by Volsa" (with the fair note), "Volsa's best guess, locked by you" or "Lined up by Volsa, locked by you"; with the switch off, as scanned.

Not yet met: no test, recorded check or measurement shows it.

### WP-H13

Nothing of lining up by hand runs on the window's thread beyond the six numbers: a drag or a key changes the placement in the reducer, which reaches the card through the uniform the plane shader reads; nothing is resampled on the processor.

Not yet met: no test, recorded check or measurement shows it.

### WP-H14

Every button and key is an entry of the list of actions, greyed with a reason ending in a full stop when it cannot be used, found by its words ("line up", "align", "adjust", "by hand", "move"); the View tab offers what fits what the view is doing; the compared scan's card menu offers Line up by hand, or Unlock once locked; the Line up switch is greyed while lining up by hand.

Not yet met: no test, recorded check or measurement shows it.

### WP-H15

While lining up by hand, the tool in hand draws nothing and the left drag is the line-up's; a drag on the line's grip still moves the line; right and middle drags and the wheel do what they did; nothing is dragged while Volsa fine-tunes; a locked line-up shows a padlock that unlocks it.

Not yet met: no test, recorded check or measurement shows it.

## Not yet met

- UI-01
- UI-02
- UI-03
- UI-04
- UI-05
- UI-06
- UI-07
- UI-08
- UI-09
- UI-10
- UI-11
- UI-12
- UI-13
- UI-14
- UI-15
- UI-16
- UI-17
- UI-18
- UI-19
- UI-20
- UI-21
- UI-22
- UI-23
- UI-24
- UI-25
- UI-26
- UI-27
- UI-28
- UI-29
- UI-30
- UI-31
- UI-32
- UI-33
- UI-34
- UI-35
- UI-36
- UI-37
- UI-38
- UI-39
- UI-40
- UI-41
- LS-01
- LS-02
- LS-03
- LS-04
- LS-05
- LS-06
- LS-07
- LS-08
- LS-09
- LS-10
- LS-11
- LS-12
- LS-13
- LS-14
- LS-15
- LS-16
- LS-17
- LS-18
- LS-19
- LS-20
- LS-21
- KF-01
- KF-02
- KF-03
- KF-04
- KF-05
- SF-01
- SF-02
- SF-03
- SF-04
- SF-05
- SW-01
- SW-02
- SW-03
- SW-04
- SW-05
- SW-06
- SW-07
- PL-01
- PL-02
- PL-03
- PL-04
- PL-05
- PL-06
- PL-07
- PL-08
- PL-09
- PL-10
- PL-11
- PL-12
- PL-13
- PL-14
- PL-15
- PL-16
- PL-17
- PL-18
- PL-19
- PL-20
- PL-21
- PL-22
- PL-23
- PL-24
- PL-25
- EX-01
- EX-02
- EX-03
- EX-04
- EX-05
- EX-06
- LO-01
- LO-02
- LO-03
- LO-04
- LO-05
- LO-06
- LO-07
- LO-08
- LO-09
- SL-01
- SL-02
- SL-03
- VN-01
- VN-02
- VN-03
- VN-04
- VN-05
- VN-06
- VN-07
- VN-08
- QS-01
- QS-02
- QS-03
- QS-04
- QS-05
- SG-01
- SG-02
- SG-03
- SG-04
- SG-05
- SG-06
- UT-A-01
- UT-A-02
- UT-A-03
- UT-A-04
- UT-A-05
- UT-A-06
- UT-A-07
- UT-A-08
- UT-B-01
- UT-B-02
- UT-B-03
- UT-B-04
- UT-B-05
- UT-C-01
- UT-C-02
- UT-C-03
- UT-C-04
- UT-C-05
- UT-C-06
- UT-A-09
- ST-01
- ST-02
- ST-03
- ST-04
- ST-05
- ST-06
- ST-07
- ST-08
- ST-09
- ST-10
- ST-11
- NV-01
- NV-02
- NV-03
- NV-04
- NV-05
- NV-06
- NV-07
- NV-08
- NV-09
- NV-10
- NV-11
- NW-01
- NW-02
- NW-03
- NW-04
- NW-05
- NW-06
- NW-07
- NW-08
- CM-01
- CM-02
- CM-03
- CM-04
- CM-05
- CM-06
- CM-07
- CM-08
- CM-09
- CM-10
- CM-11
- LT-01
- LT-02
- LT-03
- LT-04
- LT-05
- LT-06
- LT-07
- LT-08
- LT-09
- LT-10
- LT-11
- LT-12
- LT-13
- LT-14
- LT-15
- BL-01
- BL-02
- BL-03
- BL-04
- BL-05
- BL-06
- BL-07
- BL-08
- BL-09
- BL-10
- BL-11
- BL-12
- BL-13
- BL-14
- BL-15
- WP-F1
- WP-F2
- WP-F3
- WP-F4
- WP-F5
- WP-F6
- WP-F7
- WP-F8
- WP-F9
- WP-F10
- WP-F11
- WP-F12
- WP-F13
- WP-F14
- WP-F15
- WP-F16
- WP-01
- WP-02
- WP-03
- WP-04
- WP-05
- WP-06
- WP-07
- WP-08
- WP-09
- WP-10
- WP-11
- WP-12
- WP-13
- WP-14
- WP-15
- WP-16
- WP-17
- WP-18
- WP-19
- WP-H1
- WP-H2
- WP-H3
- WP-H4
- WP-H5
- WP-H6
- WP-H7
- WP-H8
- WP-H9
- WP-H10
- WP-H11
- WP-H12
- WP-H13
- WP-H14
- WP-H15
