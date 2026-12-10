# Usability file

How Volsa is made easy and safe to use, and the evidence. Kept in the spirit of IEC 62366-1.
Started with the redesign of the window (design:
`docs/superpowers/specs/2026-10-30-voxa-ui-redesign-design.md`).

Never record anything from a participant's scan here: no names, dates, descriptions,
pictures or counts. Write what the person did and said about Volsa, not about their body.

## 1. Use specification

- **Intended use**: see `docs/intended-use.md`. Looking at scans on your own computer: your
  own, and scans for learning, teaching and research. Never diagnosis.
- **Users**: (1) people viewing their own scans, most with no medical or technical
  training, often anxious about what a scan shows; (2) students; (3) researchers.
- **Where**: a Windows computer at home, in a library or an office; a laptop screen as small
  as 1366×768, often with the interface scaled; a mouse, a touchpad, or the keyboard alone;
  sometimes a screen reader.
- **What they bring**: an export from a hospital (a CD's folder, a zip, a DICOMDIR), which
  may hold several studies, scanned paperwork and reports beside the scans.
- **Where they read about Volsa**: the window itself (help topics, hints, the search), first.
  Then the user guide on GitHub Pages, an mdBook built from `book/` and checked with the code;
  the README, which is a short front page that points to the guide; and, offline, the README.txt
  and INTENDED-USE.txt in the zip. Each says what Volsa is for in the words of
  `docs/intended-use.md` or points to it, and none suggests a finding (UI-41).

## 2. Parts of the window that bear on safety

- Orientation: the letters at each edge, and the radiological or neurological convention.
- Scale: the scale bar, and where measurements get their millimetres from.
- Values: the window, the value under the pointer and its unit; the colours a scan is shown in,
  with the bar that says which value each stands for.
- Labels: who made them and the model's own check.
- Which scan and whose: the scan's name and description; patient details when shown.
- Light: whether the 3D view's Surface look is lit from the side, whose shadows are drawn and
  are not in the scan.
- The disclaimer.

The risk register (`risk-register.md`) holds what could go wrong with each: orientation in
R-UI-13 and R-UI-09, scale in R-UI-03, values in R-UI-02 and R-CM-01 to R-CM-07, labels in
R-UI-08, R-UI-12 and R-UI-14, which scan and whose in R-UI-01 and R-UI-05, light in R-LT-01
and R-LT-02, and the disclaimer in R-UI-15.

## 3. Problems seen in 0.6.0

From captures of 0.6.0 with made-up studies (2026-10-27, 2026-10-28 and 2026-10-30):

- U-01. About forty controls in three rows across the top, not grouped by task.
- U-02. Scanned paperwork listed, and opened, before the scans.
- U-03. The measurements window opens over the list of series.
- U-04. Warnings such as "! several planes" sit in the list of series.
- U-05. The list of labelled parts is long, with no overview.
- U-06. Opens on the 3D view; the slices are in a narrow column.
- U-07. Measurement labels in 3D drawn over one another.
- U-08. In an 800×600 window the bar wraps onto four lines.
- U-09. Measuring only on the planes and in 3D, not on the slices a newcomer sees first.

## 4. Use scenarios to test

- S-01. Open an export and find the brain scan. *(success test, part 1)*
- S-02. Measure a length on it. *(success test, part 2)*
- S-03. Make the picture brighter or darker.
- S-04. Find the report among the other files and read it.
- S-05. Tell the patient's left from their right.
- S-06. Label a brain scan with Volsa, and say who made the labels.
- S-07. Do S-01 and S-02 with the keyboard alone.
- S-08. Line up a pair Volsa refused, by hand, in under a minute, never having done it.
- S-09. Say who lined the two dates up.

## 5. Test script

For each participant, on their own computer, with Volsa's zip and either their own export or
a made-up study handed to them as a folder (written beforehand with
`cargo run -p volsa-app --example write_phantom`). That study is a ball: it has **no brain scan**
(D-08), and `write_phantom head` needs a model folder this work does not have. So with the made-up
study, step 3 asks for the finer of the ball's scans, as it is named in the rail ("ball, fine");
it is a weaker test of finding "the brain scan" among others, since the scans differ in their
descriptions only. For the test as designed, the study handed over must hold a brain scan beside
others (a mode of `write_phantom` that writes one is not made yet); until it is, the formative
sessions use participants' own exports.

1. Say: "This is a viewer for scans. Please think aloud. I can't help, but there are no
   wrong answers: if something is hard, that is Volsa's fault."
2. Ask them to open the export (S-01). Start a timer when Volsa's window first shows.
3. "Find the scan of the brain." (With the made-up ball: "Find the scan called ball, fine.")
   Note the time, and every place they looked first.
4. "Measure something on it: anything you like." Note the time, and how they found the tool.
5. Then S-03 to S-06 as time allows; S-07 for a keyboard user.
6. Ask: what was hardest; what they expected to find and did not; what they thought any
   number or label meant.
7. Record below: the date, the participant as "P1", "P2" (kind only: own scan, student,
   researcher), the version, each task's time and outcome (done unaided, done with a hint,
   not done), and what they did and said. Nothing from their scan.

**Pass**: the success test (S-01 and S-02) done unaided within a minute.

## 6. Results

### Formative: 0.6.0 preview (*owner*, 2026-10-30)

Three to five people, during the redesign. None recorded yet.

### Recorded check: the window's own work per frame (2026-10-31)

Shows UI-37.

Spec 7.17 holds the cost of drawing the window's bars, rail and panel to what 0.6.0's bars and
list of series cost, and says it stays within that with a made-up study of 500 series.

- **What was timed.** One frame of the window laid out headless, with no screen and no
  pictures, at 1400 by 900 points, for a made-up study of 500 series of one slice each
  (`crates/volsa-app/examples/measure_window.rs`: 10 frames to warm up, then 200 timed, each
  with the drawing turned into triangles). The redesign's frame is the top bar, the bottom
  line, the rail and the tab panel on its View tab; 0.6.0's is its toolbar and status line and
  its list of series. Both are the library's own code laid out by a `BareWindow`, the
  redesign's in `crates/volsa-app/src/ui/bare.rs`, 0.6.0's a temporary copy of the same
  interface over its `bars::show` and `browser::show`, which was never committed and is not
  kept, so the 0.6.0 figures cannot be run again from this repository (0.6.0 has no
  `BareWindow`; the example's own header says so).
- **How.** Release builds. 0.6.0 is commit `ddc5686`, the commit this branch started from, in a
  temporary worktree (removed afterwards), not the `release` branch, which has moved. Nothing
  else heavy was running, as far as was checked; a first pair of runs, made while other work was
  running, was discarded. The two programs were run alternately, five runs each, the 0.6.0 one
  first of each pair.
- **Result.** Median frame time, five runs each:

| | Run 1 | Run 2 | Run 3 | Run 4 | Run 5 |
|---|---|---|---|---|---|
| 0.6.0 (bars and list of series) | 1.184 ms | 1.178 ms | 1.144 ms | 1.158 ms | 1.188 ms |
| Redesign (bars, rail and panel) | 0.202 ms | 0.211 ms | 0.231 ms | 0.199 ms | 0.202 ms |

  The redesign's frame took about a sixth of the time of 0.6.0's with the same 500 series:
  the rail draws only the cards in sight, where 0.6.0's list drew all 500. UI-37 is met.
- **What it does not show.** The pictures, the graphics device and the time to paint are not
  in it. A computer with a slower processor will show larger numbers for both; only the two
  beside each other mean anything.

### Dry run by the builder, not a participant (2026-10-31)

**What this is, and is not.** It is the builder walking the success test (S-01, S-02, and S-07 by
keyboard) as a first-time user would, to find what would trip someone before the formative
sessions. The builder is a program that cannot use a mouse on the real window and knows what every
control does. So this is **not** a test with a person: it gives no time for the task as if a person
had done it, and it **does not claim that the success test is passed**. That waits for the
formative sessions with people (section 5) and the summative one.

**How.** Two ways, step by step. Pictures of the real window were taken with Volsa's capture words
(`VOLSA_CAPTURE`, `VOLSA_CAPTURE_SHOW`: what is shown is chosen by the words, not by a click) at
1400×900, and Volsa's own headless interface tests, which press the same buttons and keys the
window offers, were run for what lies between the pictures. On two made-up studies, neither
anyone's scan:

- the phantom written by `write_phantom`: three scans of a ball ("ball, coarse", "ball, fine",
  "ball, two echoes") and two other files. It has **no brain scan**, so step 3 of the test script
  ("Find the scan of the brain") cannot be run on it as written, although the script allows a
  made-up study from `write_phantom` to be handed to a participant (D-08);
- a made-up export with brain-like descriptions, written for this dry run by a throwaway program
  that is not kept in the repository: two brain series described in the scanner abbreviations
  common to many makes (a sagittal 3D T1 and an axial T2 FLAIR, each with the body part BRAIN), a
  sagittal T2 of the neck (body part CSPINE) and one report, in one study. None of it comes from
  a real person's scan.

**S-01. Open an export and find the brain scan.**

| Step | What is on the screen, and what a person does | Shown by |
|---|---|---|
| 1 | The window with nothing open: **Open** at the top left; at the right of the top bar the search box, **?**, the theme and **⋯**; the rail headed **Scans** saying, in small grey type, "Open a scan export to begin: a folder, a zip file or a DICOMDIR."; the middle black and saying "No series is shown here"; the panel at the right on **View**, with the brightness boxes W 1.0 and L 0.0 and the other View controls. | capture of the empty window; `ui::rail::tests::with_nothing_open_the_rail_asks_for_an_export` |
| 2 | Click **Open**, then **Folder…** (or **Zip file or DICOMDIR…**), then choose in the system's dialog: three actions. Dropping the export on the window also opens it. | `ui::top::tests::the_open_menu_offers_a_folder_and_a_zip_file_or_dicomdir`. **Not run:** the system's dialog, and dropping a file; the pictures were opened from the command line. |
| 3 | The window opens on **Slices** with one viewport, on the scan Volsa judges best. On the made-up brain export that is the first card, "Brain, 3D T1, a…", selected and shown at once on slice 13 of 24, with the study's name and date in the top bar; the other scans are the cards under it ("Brain, T2 FLAIR…", "Cspine, T2, axial"), and **Other files**, closed, holds the report. On the phantom it opens on "ball, fine". No further click is needed to see the brain scan here. | captures of both studies at 1400×900; `reducer::pictures_tests::an_export_opens_on_slices_with_the_remembered_viewports`, `ui::rail::tests::scans_come_before_other_files_which_start_closed` |
| 4 | Were the scan shown not the one wanted: one click on another card shows it in the active viewport. | `ui::rail::tests::clicking_a_card_shows_that_series_in_the_active_viewport`, `ui::rail::card_tests::a_card_shows_the_plain_name_and_the_description_beneath` |

**S-02. Measure a length on it.**

| Step | What is on the screen, and what a person does | Shown by |
|---|---|---|
| 1 | Find the tool: the panel's tabs read **View, Measure, 3D, Labels, Tools**. One click on **Measure**, or **M**, or the search box (Ctrl+K, then "ruler", "length" or "distance", then Enter). "size" was found in the dry run to offer "Draw the interface at its usual size" before the ruler (D-09, below). | `ui::tabs::measure::tests::m_opens_the_measure_tab_and_unfolds_the_panel`, `ui::search::tests::every_command_is_found_by_its_name_and_each_of_its_words`, `ui::commands::tests::ctrl_k_and_a_slash_open_the_search_and_nothing_else_does` |
| 2 | The Measure tab with nothing measured: **Tools** (Move, Ruler, Angle, Region, Marker), Undo and Redo, "On this series", "Nothing has been measured on this series yet.", and Save as CSV…, Save as JSON… and Clear all greyed. Move is the tool in hand. | capture of the tab on the made-up brain export; `ui::tabs::measure::tests::clicking_down_the_tab_finds_everything_it_offers` |
| 3 | One click on **Ruler**; its button turns blue. The sentence that says how to draw ("Press at one end and let go at the other") was in its hover text only (D-04); since the final review the tab says it under the tools while a tool is in hand, with "Esc puts it down." | `ui::tabs::measure::tests::the_tab_draws_its_buttons_from_the_list` |
| 4 | Press at one end of the length on the slice, drag, let go at the other end. It works on the slice at once, without waiting for a 3D volume. | `ui::viewport::tools_tests::a_ruler_is_drawn_on_a_slice_from_where_it_is_pressed_to_where_it_is_let_go`, `reducer::annotations_tests::a_ruler_can_be_drawn_on_a_slice_before_the_volume_is_ready`. **Not run:** a real mouse. |
| 5 | The result: "Ruler 1: 38.4 mm" is written beside the line on the picture, and the tab lists "Ruler 1", "38.4 mm" and "Its ends can be placed to about one voxel: ± 0.6 mm along this line." | capture of the phantom's slice with the capture word `measured`, which makes one of each kind of measurement (the ruler there was not drawn by a pointer) |

From an open window the measuring takes two clicks and one drag. Counted from nothing open, with
the brain scan the one Volsa opens on, the three actions of S-01 step 2 come first.

**S-07. The same by keyboard alone.**

- Tab goes through the top bar, the rail, the pictures and the panel in that order; the arrow keys
  walk the cards of the rail and Enter opens one
  (`ui::access_tests::rail_keys::tab_goes_through_the_top_bar_the_rail_the_pictures_and_the_panel_in_that_order`,
  `ui::access_tests::rail_keys::the_rail_is_walked_with_the_arrow_keys` and
  `ui::access_tests::rail_keys::enter_opens_the_card_that_has_the_keyboard`). Search opens with
  Ctrl+K or `/`, the arrows move among the results and Enter runs one
  (`ui::search::keys_tests::arrows_move_and_enter_runs_what_is_chosen`). **M** shows the Measure
  tab. So S-01, and choosing the Ruler, can be done from the keyboard, as far as the tests reach (the system's folder dialog was not run by keyboard).
- **Placing the ruler could not, when the dry run was made.** No key placed or moved the end of a
  measurement: the keys the pictures take stepped the slices and changed brightness, orientation,
  fit and layout (searched for in the window's code, not tried). So S-02 could not be done by
  keyboard alone, and S-07 as written could not pass for S-02 whatever the participant did (D-07).
- **Since then (Task 22, 2026-11-01), on the slices it can be tried.** With the Ruler in hand
  (search "ruler", the Measure tab, or **M**) and the keyboard on a viewport (Tab), a small cross
  in the accent colour marks a point at the middle of the slice; the arrows move it a pixel (ten
  with Shift), Enter begins the ruler at it and Enter again ends it; the Angle takes three Enters,
  the Region two and the Marker one; Esc gives up what was begun and a second Esc leaves the point (and, as Esc always did, puts the tool down); a press of the mouse on the viewport gives the arrows back to the slices until the next Tab into it.
  What the tests show, in a headless window with key events and no person: the ruler, angle,
  region and marker those keys make are the ones the mouse makes for the same pixels, in the list
  and undone by Undo; the point cannot leave the slice; Up and Down move the point and not the
  slice while a tool is in hand (and step the slices with Navigate in hand), Page Up and Page Down
  still change the slice and give up a half-made ruler; no key acts while the search box or a
  name field has the keyboard; the viewport's value for a screen reader says the tool and the
  draft's measure (`ui::viewport::by_keys_tests` and `ui::viewport::by_keys_window_tests`, listed under UI-22 and UI-33). What they do
  not show: that a person finds the keys (the help's measuring topic and the hint of Up and Down
  say them), or that the cross is easy to see on a real scan, or what a screen reader says.
  **S-07 has not been done by a person and no pass is claimed.** The planes and the 3D view still
  take the mouse alone, so a participant who measures there cannot finish S-02 by keyboard.
- **Not run:** the system's folder dialog by keyboard, and a screen reader. The names it would read
  are tested (UI-33), not listened to.

**What would trip a first-time user.** Each is for the formative sessions to confirm or drop.

- D-01. The empty window says its one instruction in small grey type in the rail. The large black
  middle says only "No series is shown here", and the View tab shows what look like live controls
  (W 1.0, L 0.0, Auto) for nothing.
- D-02. At 800×600 and smaller the rail is folded to a strip of one list icon and a **»**. A person
  looking for "the brain scan" sees the open scan and no cards, and may not take the strip for the
  list of scans.
- D-03. In a 1400-wide window a card's plain name is cut with an ellipsis ("Brain, 3D T1, a…",
  "Brain, T2 FLAIR…"); the whole is in its hover text. What tells two brain scans apart is the cut
  part. A body part the scanner wrote in one word shows as it was written, with a capital first
  letter: "Cspine, T2, axial" reads like a typing mistake.
- D-04. After **Ruler** is chosen nothing on the screen says how to use it, and the pointer does
  not change (searched for in the window's code: no cursor is set for the tools). A ruler let go
  within a millimetre of where it was pressed is taken for a click and adds nothing (in the
  planes' drawing code, which the slices share, read and not tried), so two clicks, a natural way
  to try, may give no ruler and no word.
- D-05. The "2 files skipped" notice shows on the first screen of the phantom, which holds its
  made-up labels in the study's folder. It is information, but "skipped" can read as scans lost.
  Its list names the files.
- D-06. With a report or a PDF open, the View tab beside it still offers brightness, orientation,
  playing through slices and picture controls, none of which acts on a document. A date inside a
  report shows as the file writes it ("Written on: 20200102"), under a header that says
  "2 January 2020".
- D-07. S-07 could not be completed (above). Since Task 22 keys place a measurement on the
  slices, shown by headless tests only; it is still open until a person tries it, and the planes
  and 3D have no such keys.
- D-08. The script's step 3 needs a study with a brain scan among other scans, and `write_phantom`
  writes none. The made-up export used here is not in the repository.
- D-09. Someone who types "size" into the search to measure a size is offered "Draw the interface
  at its usual size" first, and Enter resets the interface's size. (Found by reading the ranking.)

**After the dry run.** The final review of the branch fixed what it could of these, test first:
D-01 (the empty window says how to begin in its middle, with the buttons that open something);
D-02 (the folded rail says "Scans" under its icon); D-03 (a body part written as one code, such
as "Cspine", is spelled out; the plain names stay cut in a narrow rail and whole in the hover
text); D-04 (a tool in hand says how to draw; a ruler let go within a millimetre of where it was
pressed was not looked at again); D-05 (the notice reads "2 files are not scans or documents Volsa lists"); D-06 (a date in
a report is said in words; beside a report or with nothing open the controls of the pictures are
greyed with their reason, and the View tab shows one line in place of the window and level fields); D-09 (a word an action is searched by, spelt out, ranks with a word
of its name, so "size" offers the measuring tools first). D-07 (no key placed a measurement) had keys added afterwards on the slices, which
have been run by tests alone, and D-08 (no brain scan to hand in `write_phantom`) is open; the
script of section 5 says how to run it meanwhile. None of this has been seen with a person.

### R45: the smallest window with the interface at 200%

At 640×480 with the interface size at 200% (so that the window is 320 points of the interface
across), taken with `VOLSA_CAPTURE_SIZE=320x240` and `VOLSA_CAPTURE_ZOOM=2` on a display at 200%, the
dry run saw the folded panel's strip of tab icons cut off at the bottom (the first three whole, the
fourth cut by the bottom line, the fifth not seen), the strip's edge crossing the bottom line
between "diagnostic" and "use.", and the search box showing only "F…".

**What is true now.** The final review's fix sizes the five icons to the height there is, down to
20 points, so that none runs past the bottom line
(`crates/volsa-app/src/ui/panel/tests.rs::the_icons_of_a_folded_panel_fit_in_a_window_as_short_as_the_smallest_at_twice_the_size`).
A capture of that window with the phantom, taken after the fix and looked at, shows the five icons
whole, the disclaimer whole with no line across it, and the search box showing "Fi…" and its
shortcut. What is still not right there is the measurement labels: with the four measurements of the
phantom on the slice, the region's words cover the scale bar's "20 mm" and touch the angle's
(requirements UI-25, acceptance record, known limitations).

### Recorded check: the words large scans put on screen (2026-11-01)

The large-scans work (requirements LS-01 to LS-20) put four new sentences on screen, all of
them about memory and loading, none about the scan's content:

- "Preview: loading full detail (n of m slices)", written over the 3D view while a series of
  more than 256 slices is decoded (`crates/volsa-app/src/ui/scene/captions.rs`).
- "Putting the 3D view on the graphics device", in the 3D view while a volume is handed over a
  slab a frame.
- "Smooth planes need more memory than this series leaves.", a warning when smooth planes are
  asked for a series the card holds in more than one texture.
- "Not enough memory to show this series in 3D: it needs n GB, and Windows can promise Volsa m
  GB. Close other programs and open it again.", a warning in place of running out.

The two fixed sentences are among the texts of the wording test
(`crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`); the two with
figures in them were read by the builder of the merge, and say nothing of a finding. 0.6.0's
"Shown at half resolution to fit this graphics device" stays for a card that refuses a volume.
Captures of the made-up CT's preview and of its full detail were looked at during the
large-scans work (`docs/measurements/2026-10-30-large-scans.md`); neither has been seen with a
person.

### Recorded check: what the stopwatch puts on screen (2026-12-02)

Shows ST-06.

The stopwatch (requirements ST-01 to ST-11) times every frame and puts nothing on screen until
it is asked to. What a person can then see:

- **The speed line.** Found in the search by "speed", "slow" or "frame" as "Show or hide how
  long frames take"; the line under its name says it is in the line along the bottom. Choosing
  it writes one small, quiet line above the disclaimer, such as "Frame 1.2 ms, worst 17 ms
  (painting)": the usual frame, the worst of the last 512 and the part of the window the worst
  spent longest in. Choosing it again takes the line away. It is off whenever Volsa starts.
  The words in brackets are Volsa's own names for the parts of a frame (reports, upkeep, bars
  and rail, pictures, uploads, panel, notices and keys, actions, painting); none is explained
  on screen, and the line is meant to be quoted in a report of slowness, not understood. The
  line is written again only when a frame is drawn for some other reason, so on a window at
  rest it stands still, and what it says is of the frames drawn last.
- **A rehearsal.** A window started with `VOLSA_REHEARSE` set opens the study, then acts by
  itself for some seconds (slices, brightness, the 3D view, the planes, another scan and back)
  and closes. Nothing on screen says that it is a rehearsal or that it will close. It is
  started only by setting a variable before Volsa starts, which is a developer's tool, not
  something reached from the window.

The action's name, label and hint are among the texts of the wording test
(`crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`); where the line is written and that it asks for no
frame is `crates/volsa-app/src/ui/bars/tests.rs::the_speed_line_is_written_only_while_it_is_switched_on_and_asks_for_no_frame`.
The builder looked at two pictures of the window with the line on, in the dark theme and in the
light, 1100 by 700 points, of the made-up ball (`VOLSA_CAPTURE_SHOW=speed`, which this work
added for the purpose): the line is small and quiet, above the disclaimer, and the notice area
stays where it was, beside the disclaimer. Neither the line nor a rehearsal has been seen with
a person, and neither has been watched on a screen: the computer's screen was locked when the
pictures were taken and the rehearsal run (see `docs/measurements/2026-12-02-in-the-window.md`).
Still to check by hand: the line in the smallest window and at 200%, and beside a long notice.

### Recorded check: colour and invert (2026-12-02)

Shows CM-05 and CM-11.

What a person sees of the colour work (requirements CM-01 to CM-11):

- In the **View** tab, under Brightness, a part headed **Colour**: the buttons **Grey**,
  **Warm**, **Dusk**, **Sea** and **Blue to red**, the one in use drawn pressed, and the switch
  **Invert the colours** (key I). Each says, when pointed at, the colours it runs through and
  "A way of looking at the same values: the bar in the picture says which value each colour
  stands for." For a picture stored in colour they are greyed and say "This picture is stored
  in its own colours, so no colour map fits it."
- On every slice and plane not in plain grey, in the bottom right corner: the map's name, with
  ", inverted" when it is, and beneath it the value at the low end of the window, the bar, and
  the value at the high end with the scan's unit. A scan in plain grey looks as it always has.
- A slice saved as a picture in colour has the bar, the two values and the map's name in a
  band beneath it, in the file's own pixels.
- The 3D view, the slice drawn inside it and the small pictures in the rail stay grey.
- In the help, a topic "Colour and invert".

The fixed sentences are among the texts of the wording test
(`crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`), as every
action's name, hint and reason is.

Pictures of the window were taken with `VOLSA_CAPTURE` on the made-up study
(`write_phantom`), with its made-up labels open and one of each kind of measurement made, and
looked at by the builder, not a participant:

| Asked for | Looked at |
|---|---|
| `tab-view,warm` | The Colour part of the tab with Warm pressed; the legend "Warm", 20.1 to 611, above "W 591 L 316"; the edge letters, the scale bar and the position's mark over the map. |
| `planes,dusk,measured` | The three planes in Dusk, each with its legend above its scale bar; the ruler, angle, region and marker with their words; the 3D view grey beside them. |
| `bluered,measured` with labels | A slice in Blue to red with the labels' outlines in their own colours and the measurements over it. |
| `inverted,measured` with labels | A slice in grey, inverted: the ground white. The corner words, the edge letters and the scale bar were white on white with a thin shadow and hard to read; the legend's bar had no edge at its light end. |
| `planes,sea,inverted,measured,filled` with labels | The planes in Sea, inverted: the ground pale yellow, the same fault, and the measurements' blue lines faint where the map is blue. |

The fault seen in the last two was mended in the same work (CM-11): words over a picture are
written over dark copies all round them, and scale bars, the legend's bar and measurements
have a dark line beneath. The two pictures were taken again and the words, letters, bars and
measurements could be read on the white and on the pale yellow ground. Still faint on a light
ground, and left as they were: the thin lines of the planes' cross and the mark of the
position (R-CM-07). None of this has been seen with a person.

### Recorded check: lit 3D, by the builder (2026-12-02)

The lit Surface look (requirements LT-01 to LT-14) changes the first thing a person sees in
the 3D view, and draws something that is not in the scan: shadows.

- **What is on screen.** Under **Look** in the 3D tab is **Light**, with **Lit** and **Even**,
  the one in use marked; **L** switches between them, and the key is in the help's list. In the
  looks the light leaves alone the two buttons are greyed and say "Only the Surface look is lit
  this way: the other looks are drawn as they always were." A lit picture has one more line
  among the words at its top left: "Lit from the upper left in one pale tone: shadows are drawn, not measured."
  The same line is written into a saved picture and each picture of a saved turntable. The
  sentence is among the texts of the wording test
  (`crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`), and the help's
  topic on brightness and contrast now ends by saying that the Surface look is lit and how to
  take the shadows away.
- **What was looked at.** Pictures of the real window, taken with `VOLSA_CAPTURE` on the made-up
  CT of 512 x 512 x 600 (`write_phantom ct`), from the front and turned, lit and even at the
  same view, on the discrete card and, lit from the front, on the integrated one. They are not
  kept in the repository. From the front the lit picture shows at once that the body stands
  before the table: the head and the trunk throw a soft-edged shadow on the table to their
  right, the head darkens the shoulder beneath it, and the joins between the parts of the body
  are darker. The even picture of the same view shows none of that and is covered in the fine
  pattern each line of sight's start leaves; the lit one, once sharpened, is smooth. Turned,
  the lit picture reads as a solid more plainly than the even one, with less to show for its
  shadows, which fall behind the body from there. No speckle was seen on the open table and
  no stripes in a shadow's edge. What does show, lit, is every step between one voxel and the
  next on the made-up body, which has hard edges and slices 2.1 mm apart: fine dark lines down
  the trunk and rings on the head, where even light shows broad bands. On the integrated card
  the lit picture is a little softer, being sharpened at a smaller size.
- **What it does not show.** No person other than the builder has seen it. Whether a
  first-timer notices the light at all, reads the line in the corner, and finds **Even** or
  **L** when a shadow puzzles them is not known, nor whether the steps of a real scan's voxels
  show as the made-up body's do. Both are for the next formative session: the script gains
  "say what the dark patch beside the head is" and "show the same picture with no shadows".

### Recorded check: open in a blink, by the builder (2026-12-02)

Opening an export (requirements BL-01 to BL-15) now shows its most detailed scan before the
export has been read through. It changes the first seconds a person has with Volsa.

- **What is on screen.** From the frame a folder, a zip or a `DICOMDIR` is chosen or dropped,
  the middle of the window says "Opening your scans. The most detailed one is shown as soon as it has been found, while the rest are read."
  in place of how to begin, with no button under it and no name of a folder or a file. When
  the first of the export has been read the picture stands at its middle slice, and the rail
  lists every scan a scout met, each of those with one image until the rest of it is read.
  Nothing new says that reading is still going on: the list growing is the only sign. The
  sentence is among the texts of the wording test
  (`crates/volsa-app/src/ui/help/wording_tests.rs::no_text_suggests_a_finding`).
- **What was looked at.** The state and the workers, without a window: the tests of BL-07 to
  BL-14, and `measure_open` on the made-up disc of forty series in 8,000 files
  (`write_phantom disc`), where the first picture was the most detailed scan in every run, in
  all three layouts, and was still the one shown at the end
  (`docs/measurements/2026-12-02-open-in-a-blink.md`). What the middle draws while an export
  is opened was laid out and read back by a test (BL-13), not looked at in the real window.
  The real window opened the disc in six rehearsals, to time its frames; nobody watched it.
- **What it does not show.** Nobody has watched the real window open a disc this way, the
  builder included: the rehearsals were timed, not seen. Whether a first-timer sees the picture before they look for a button;
  whether the sentence is read at all in the moment it shows; whether scans listed with one
  image while the rest is read are taken for scans of one image; and whether a picture that
  gives way once to another, for a person who only looked, is noticed or minded: none is
  known. All are for the next formative session, whose script gains "drop the disc on the
  window and say what you see first" and, with something kept from a run before, "say what
  happened to the picture".

### Recorded check: the real window with the system's own pointer and keys (2026-12-02)

Asked for by the owner as a test "with a real mouse". Not a formative session: nobody new to
Volsa took part. The assistant that built the work drove the real window (the release build
of the branch, on the made-up disc of forty series) through the operating system's pointer,
wheel and keys, and looked at pictures of the screen after each step. Nobody else watched.

- **What was done and answered as it should.** The Folder button on the empty window opened
  the dialog for choosing a folder. With the disc open: the wheel stepped through the slices
  and the value under the pointer was said; a scan dragged from the list onto a second view
  was shown there, and the two views then stepped together; the Brightness slider was
  dragged; the buttons for one and two views and for the slices beside the 3D view, a scan
  in the list and the fold of the list were pressed; Warm, Sea and Grey were chosen and I
  inverted them, with the colours' bar drawn in the picture; the 3D view was turned by
  dragging and L switched it between Lit and Even, the words in its corner going and coming;
  Ctrl+K, "speed" and Enter put the speed line along the bottom. Closed and started again,
  Volsa came back to the scan, the slice, the colours and the arrangement it was left with.
- **Found: a second view pulls the first back.** With the first view moved off its middle
  slice, dragging another scan onto the second view showed that scan at its own middle
  slice and moved the first view back to match it, since linked views keep one position. A
  person comparing two scans loses the slice they had found. Not changed here.
- **Found, and not explained: presses the program never saw.** A press and release with no
  movement between them, sent by the tool that drove the pointer, did not reach Volsa when
  it was made on the right-hand third of the screen: on the side panel, the help button and
  the right of the pictures alike. A temporary print in the window showed that no press
  arrived at all, so nothing in Volsa refused it. The same press followed by one point of
  movement arrived, and every control tried there then answered. Presses on the left two
  thirds arrived either way. Whether a person's own click is ever lost there is not known,
  and is the first thing to try by hand.
- **Found, and not explained: a slow frame said by the speed line.** With the slices beside
  the 3D view the speed line said a worst frame of 105 to 148 ms, its longest part
  "actions", after a colour was chosen and after the line itself was switched on. Applying
  each action was timed by a temporary print at under 3 ms, so the time is not in the
  change of state or in handing work to the workers. Whether the frame was that long or the
  stopwatch charged it wrongly is not known.
- **What was not done.** Dropping a folder or a zip onto the window, and choosing one in the
  dialog: the tool that drove the pointer may not drag from the file manager or type in a
  dialog. Dragging with the right button for the window and with the middle one to move the
  picture: it has only the left. Measuring, the planes, labels and the Tools tab. And all of
  it on a person's own export. A check that could be run again by itself, sending the same
  presses from a script, was not written: it would meet the same lost presses, and would
  fail for them and not for Volsa.

### Recorded check: the wipe between two dates, by the builder (2026-12-03)

Comparing two scans in one slice view (requirements WP-01 to WP-18): a line down the picture,
the scan shown on its left and another, often of another date, on its right; and another
export added beside the one open.

- **What is on screen.** In the Open menu, under the two ways to open, "Add another export
  from a folder" and "...from a zip file or a DICOMDIR", greyed with a reason while scans are
  being read. In the View tab a Compare section: Compare, Flick (W), Line up and Stop
  comparing, each greyed with a reason when it cannot be used. A scan's menu in the list has
  "Compare with the scan shown"; a scan let go over a view with Alt held is compared with the
  one it shows. While comparing, the top left corner says which scan the left is ("Newer
  scan, 10 June 2025", for the made-up pair), its kind, how the two were lined up ("Lined up
  by Volsa: turned and moved, not stretched", "Shown as scanned, not lined up", "As scanned",
  "Already lined up as scanned", "Could not line these dates up: shown as scanned", and when it
  applies "Lined up using a matching scan from each date" and "A fair match: switch Line up off
  and on to check it"), and "The files name two different people" when they do; the top right
  says the same of the right, and "at half detail" or "Reading the scan to compare with". The
  line has a round grip in its middle. Every sentence is in the wording tests, and none speaks
  of a difference in the body (`wording_compare_tests.rs`).
- **What was looked at.** Pictures of the real window (`VOLSA_CAPTURE_SHOW=wipe`, with
  `first`, `second` and `asscanned`) on the made-up pair of `write_phantom pair`, looked at by
  the builder: the line in the middle with the two halves meeting at their edges once lined
  up; all of one; all of the other; and the fit switched off, where the halves visibly do not
  meet. The first pictures showed a fault that no test had found: comparing had begun while the
  older export was still being read, and the scan compared was built from its first 25 slices;
  comparing is now greyed until the reading ends (WP-13, R-WP-08). Three rehearsals dragged the
  line with the pointer and stepped through the slices while comparing, timed, not watched.
- **What was seen and then put right.** The line ran over the letters A and P and the scale
  bar's label; the window numbers were the scan shown's when all of the picture was the scan
  compared; the grip was half outside the picture at an edge. The words are now drawn over the
  line, the numbers are each scan's (both, named by side, while the line is in the picture), and
  the grip stays whole; a picture of the window afterwards showed the first two.
- **Measuring while comparing (10 December 2026).** A ruler drawn right of the line measured
  the scan shown over the picture of the scan compared. Now only the scan left of the line is
  measured: a press right of it begins nothing, a measurement reaching past it is not added,
  and the bottom line says "Only the scan left of the line is measured: nothing was added. To
  measure the other scan, show it on its own." (WP-20). Checked by tests only; the sentence has
  not been seen in a picture of the window.
- **What it does not show.** Nobody has used the wipe but the builder's scripts and pictures.
  Whether a first-timer finds how to compare, drags the line unprompted, reads the words
  about lining up, or understands "Line up" and "Flick", is not known; adding an export was
  not tried in the real window at all, only in tests. These are for the next formative
  session: "compare this scan with the one from the other date", "show only the older one",
  "what did Volsa do to line them up?".

### Recorded check: lining up by hand, by the builder (2026-12-03)

Volsa's best guess, lining up by hand, Fine-tune and Lock (requirements WP-H1 to WP-H15; use
scenarios S-08 and S-09).

- **What is on screen.** Where Volsa's checks refuse its line-up, the top left corner says
  "Volsa's best guess, not confirmed: check it" in amber, and "Guess 2 of 3" where there are
  several. In the View tab's Compare section, after Compare, Flick, Line up and Stop comparing:
  Next guess (a guess of several), and Line up by hand; while lining up by hand, Fine-tune,
  Lock, Cancel and Undo; once locked, Unlock and Forget. The compared scan's card menu offers
  "Line this scan up by hand", or "Unlock this scan to adjust it again". While lining up by
  hand the corner says "Lining up by hand: drag to move, Shift+drag to turn", then "Fine-tuning",
  "Lined up by hand, fine-tuned by Volsa" or "Volsa could not confirm this: lined up by hand";
  locked, who lined it up, with a padlock beside it that unlocks. The keys (Q, E, A, Z, five
  times as far with Shift) are in the help's list of keys, and dragging and Shift+dragging in
  its mouse list. Every sentence is in the wording tests.
- **What was looked at.** The rehearsal (`VOLSA_REHEARSE`) on the made-up pair of
  `write_phantom pair`, three runs, now has a stage that begins lining up by hand, drags the scan
  across the picture, drags again with Shift held, and cancels; its frames were timed, not
  watched (`docs/measurements/2026-12-03-hand-lineup.md`). No picture of the window lining up
  by hand was taken or looked at: the amber guess, the padlock's place and look, and the scan
  following the pointer were checked by tests only.
- **What it does not show.** Nobody has lined a pair up by hand but the builder's tests and
  script. Whether a first-timer finds "Line up by hand", gets a refused pair lined up in under a
  minute (S-08), and reads who lined it up (S-09), is not known; nor whether the padlock is
  seen and understood. These are for the next formative session: "Volsa could not line these
  up: put the right one where it belongs", "who lined these two up?".

### Summative: the redesign

None recorded yet.
