# Architecture

Volsa is a Cargo workspace of small crates that talk only through their public interfaces.

| Crate | Owns | Depends on |
|---|---|---|
| `volsa-core` | Data model (`StudyInfo`, `SeriesInfo`, `Volume`), typed coordinate spaces (`Point<S>`, `Affine<A, B>`), `WindowLevel`, `VolsaError` | nothing in the workspace |
| `volsa-dicom` | Sources (folder, zip, DICOMDIR), header indexing into studies and series, geometry checks, pixel decoding, tag listing | `volsa-core` |
| `volsa-volume` | Assembling a series into a volume; sampling it, lines of sight through it, and reducing it; the planes of a volume through a point; distances, angles and the values in a region; the curve (cubic B-spline) through its values; histograms, percentiles, automatic window/level | `volsa-core` |
| `volsa-labels` | Reading a label volume (single-file NIfTI-1) and the table of names that goes with it, and writing both, with who made a label set; the parts of a label set with their volumes; which part lies at a point, and the first one a line of sight meets; a name's left and right | `volsa-core` |
| `volsa-models` | The networks: finding a model folder and checking every file against its list; running a network through ONNX Runtime, loaded from a folder, on the processor or a graphics card, behind the `Network` trait; the graphics cards, known by identity, what the system lets a program use on each and what no program holds of each; which devices a run fits on and in what order to try them. No image mathematics. Its `cards.rs` is the one module outside `volsa-render` that uses `unsafe` | nothing in the workspace |
| `volsa-segment` | Everything SynthSeg does around its networks: preparing a volume, the steps between the networks and the mirrored run, tidying the answer into a label grid, the table of names with the model's verdict, and the notes a reader should know | `volsa-core`, `volsa-labels`, `volsa-models` |
| `volsa-plugins` | Models a person adds: reading and checking `plugin.json`, the folder's files and the network's structure; the preparation menu (the grid, the box or blocks, the scaling); the helper's messages and the helper itself; measuring what a plugin needs and choosing where it fits; one run, from the plugin's grid to a label set with its notes; whether a scan's modality and contrast are what the plugin accepts | `volsa-core`, `volsa-labels`, `volsa-models`, `volsa-segment` |
| `volsa-render` | The GPU slice pipeline and the view transform; the GPU volume pipeline (a 3D texture and a shader that follows a line of sight through it for every pixel), its camera and scene; the GPU plane pipeline, which draws a flat plane through the same texture; labels on the device, drawn over the planes and as solids | `volsa-core`, `volsa-volume`, `volsa-labels` |
| `volsa-app` | The window, interface, application state, frame cache and background workers | all of the above |
| `xtask` | `cargo xtask check` (every gate), `coverage`, `check-models`, `notices`, `records`, `sbom`, `record` and `dist` | nothing in the workspace |

Dependencies point downward only: core, then dicom, volume, labels and models, then segment and
render, then plugins, then app. `volsa-app` contains no image mathematics; anything that computes on pixels or
coordinates lives below it, where it can be tested without a window.

## Where each feature lives

Every change of state goes one way: the window or a worker sends an `Action`
(`volsa-app/src/action.rs`); `reduce` (`volsa-app/src/reducer.rs`, a module in `reducer/` for
each part) changes `AppState` and gives back `Effect`s (`volsa-app/src/effect.rs`);
`Workers::run` (`volsa-app/src/worker.rs`) hands each to a module in `worker/`, which reports
back with another `Action`. `Session` (`volsa-app/src/session.rs`) joins the three, with or
without a window. The paths below are from `crates/`; a folder holds the module of the same
name beside it. The path through each part is the main one: there are others.

| Feature | Main files and folders | The path through it |
|---|---|---|
| Opening an export, and adding another | `volsa-dicom/src/source/`, `index/`, `nesting/`; `volsa-app/src/opening.rs`, `reducer/opening.rs`, `reducer/adding.rs`, `worker/indexing.rs`, `worker/early/`, `worker/adding.rs` | `OpenPath` → `reducer.rs` → `StartIndex` → `worker/indexing.rs` (and `worker/early.rs` for the series read first) → `IndexProgress`, `Opening(ReadFirst)`, `IndexDone` → `reducer/opening.rs` → `RequestThumbnails`, `RequestFrames`. Adding: `AddPath` → `reducer/adding.rs` → `AddIndex` → `worker/adding.rs` |
| The list of scans and their plain names | `volsa-app/src/ui/rail/`, `ui/browser/`, `naming/`, `people.rs`; `volsa-core/src/kind.rs` | `SelectSeries` → `reducer/viewport.rs` → `RequestFrames`; thumbnails: `RequestThumbnails` → `worker/frames.rs` → `FrameReady` |
| Slice views: viewports, decoding, windowing | `volsa-app/src/ui/viewport/`, `reducer/viewport/`, `worker/frames.rs`, `worker/shown/`, `cache.rs`; `volsa-dicom/src/decode/`; `volsa-volume/src/auto_window/`; `volsa-render/src/slice_pipeline/` | `SelectSeries`, `Scroll`, `SetSlice` → `reducer/viewport.rs` → `RequestFrames` → `worker/frames.rs`, `worker/shown.rs` → `FrameReady` or `FrameFailed` → `reducer.rs`. Window, zoom and pan change the state only |
| 3D: the volume, its upload and the lit picture | `volsa-app/src/ui/scene/`, `ui/pictures/`, `scene.rs`, `reducer/scene.rs`, `worker/volume.rs`, `worker/held/`, `worker/memory.rs`, `volume_store/`, `budget/`, `spill/`; `volsa-volume/src/assemble.rs`; `volsa-render/src/upload/`, `volume_pipeline.rs`, `light/`, `camera/` | `SceneWanted` or `SelectSeries` → `reducer/scene.rs` → `BuildVolume` → `worker/volume.rs` → `PreviewReady`, `VolumeReady` or `VolumeFailed`. The window hands the volume to the card (`ui/pictures/`) and says `SceneUploaded` → `PutAwayOnCard` → `worker/memory.rs` |
| The three planes | `volsa-app/src/planes.rs`, `ui/planes/`, `reducer/planes.rs`, `reducer/link.rs`; `volsa-volume/src/plane/`, `bspline.rs`; `volsa-render/src/plane_pipeline/` | `SetPosition`, `PlaneScroll` → `reducer/planes.rs`, the state only. Smooth planes: `SetSmooth` → `BuildSmooth` → `worker/volume.rs` → `SmoothReady` |
| Measuring: rulers, angles, regions, the value under the pointer | `volsa-app/src/annotations/`, `measuring/`, `measurements.rs`, `reducer/annotations.rs`, `worker/annotations.rs`, `ui/overlay/`; `volsa-volume/src/measure/` | `AnnotationAdd`, `Undo` → `reducer/annotations.rs` → `StoreAnnotations` → `worker/annotations.rs`; `LoadAnnotations` from `reducer/scene.rs` → `AnnotationsLoaded`. The value under the pointer is read by the window, with no action |
| Labelling | `volsa-app/src/labelling.rs`, `choices/`, `kept_labels/`, `reducer/labelling.rs`, `worker/labelling/`, `worker/kept.rs`, `ui/parts/`; `volsa-models/src/`; `volsa-segment/src/` | `Labelling(LabelScan)` → `reducer/labelling.rs` → `LabelScan` → `worker/labelling/` (`run.rs`) → `Labelling(LabellingStage)`, then `LabelsRead` → `TakeLabels`. Looking for the model: `LookForLabelling` → `worker/labelling/look.rs`. See "Labelling a scan" below |
| Labels from a file, and the parts | `volsa-app/src/labels.rs`, `ui/labels/`, `reducer/labels.rs`, `worker/labels.rs`; `volsa-labels/src/`; `volsa-render/src/labels/` | `OpenLabels` → `reducer/labels.rs` → `ReadLabels` → `worker/labels.rs` → `LabelsRead` or `LabelsFailed` |
| Plugins | `volsa-app/src/plugins/`, `ui/plugins/`, `reducer/plugins.rs`, `worker/plugins/`; `volsa-plugins/src/` | `Plugins(Run)` → `reducer/plugins.rs` → `Plugins(Run)` → `worker/plugins/run.rs` → `Plugins(Made)` or `Plugins(Failed)`; adding: `Plugins(Add)` → `worker/plugins/add.rs`. See "Plugins" below and `docs/plugins.md` |
| Comparing two scans, and the wipe | `volsa-app/src/compare.rs`, `compare/`, `reducer/compare.rs`, `worker/second/`, `ui/compared.rs`, `ui/viewport/wipe.rs`; `volsa-render/src/second.rs` | `Compare(Start)` → `reducer/compare.rs` → `BuildSecond` → `worker/second.rs` → `Compare(Ready)`. The line of the wipe changes the state only; `Compare(Stop)` → `DropSecond` |
| Lining up, and lining up by hand | `volsa-app/src/compare/`, `reducer/compare.rs`, `reducer/by_hand.rs`, `worker/fitting/`, `ui/viewport/by_hand/`, `ui/hand.rs`; `volsa-volume/src/fit/` | `Compare(ToggleFit)` → `reducer/compare.rs` → `FitSecond` → `worker/fitting.rs` → `Compare(Fitted)`. By hand: `Compare(Hand(..))` → `reducer/by_hand.rs` → `FineTuneSecond` → `worker/fitting/` → `Compare(Hand(Tuned))`; a lock is kept with `KeepLock` |
| The places kept: where series were left, saved views, settings | `volsa-app/src/places/`, `views.rs`, `prefs/`, `settings.rs`, `kept_file.rs`, `reducer/places.rs`, `reducer/views.rs`, `worker/places/`, `worker/views.rs` | `Places(Keep)` → `reducer/places.rs` → `StorePlaces` → `worker/places.rs`; `LoadPlaces` → `Places(Loaded)`. Saved views: `Views(Save)` → `reducer/views.rs` → `StoreViews` → `worker/views.rs`. See "What is kept on this machine" below |
| Documents (reports, PDF) and segmentation objects | `volsa-app/src/documents/`, `reducer/documents.rs`, `worker/documents/`, `worker/segmentation/`, `ui/document/`; `volsa-dicom/src/document/`, `segmentation/` | `Document(Open)` → `reducer/documents.rs` → `ReadDocument` → `worker/documents.rs` → `Document(Read)`; as labels: `ReadSegmentation` → `worker/segmentation.rs` → `LabelsRead` |
| Susceptibility maps and veins | `volsa-app/src/susceptibility.rs`, `reducer/susceptibility.rs`, `worker/susceptibility/`, `worker/veins.rs`; `volsa-segment/src/susceptibility/`, `veins/` | `Labelling(MakeSusceptibility)` → `reducer/susceptibility.rs` → `MakeSusceptibility` → `worker/susceptibility.rs` → `VolumeReady`; `Labelling(FindVeins)` → `reducer/labels.rs` → `FindVeins` → `worker/veins.rs` → `LabelsRead` |
| A click on the surface in 3D | `volsa-app/src/surface.rs`, `reducer/surface.rs`, `worker/surface.rs`; `volsa-render/src/pick.rs` | `Surface(Ask)` → `reducer/surface.rs` → `FindSurface` → `worker/surface.rs` → `Surface(Found)` |
| Colour | `volsa-app/src/colours.rs`, `reducer/viewport/colour/`, `ui/legend/`; `volsa-render/src/colour/`, `colour_table.rs`, `colour_bar.rs` | `Colour(Map)` → `reducer/viewport/colour.rs`, the state only; kept with `StorePlaces`. See "The colour table" below |
| The tags of a file | `volsa-app/src/ui/tags/`, `worker/tags.rs`; `volsa-dicom/src/tags.rs` | The panel asks the workers itself (`Workers::list_tags`), with no action |
| Help, keys and commands | `volsa-app/src/ui/help/`, `ui/commands/`, `ui/keys.rs`, `ui/about/` | The window alone |
| Pictures of the window, and timing it | `volsa-app/src/ui/capture/`, `ui/rehearse/`, `stopwatch/` | The window alone, sending ordinary actions. See "Taking a picture, and timing the window" below |
| The records, the parts list and the gate | `xtask/src/main.rs`, `xtask/src/records/`, `xtask/src/notices/`, `xtask/src/dist/`; `docs/quality/` | `cargo xtask check` runs every gate; `docs/quality/README.md` says how the records work |

## Data flow

1. A `SeriesSource` yields named byte streams from a folder, a zip (read in place, nothing is
   extracted to disk) or the folder beside a `DICOMDIR`. An ordinary zip is opened where its
   end record says its directory is, without searching the whole file for it.
2. `volsa-dicom` parses headers and emits an index of studies and series. Of each file it reads
   only as much as the header needs, never the pixels. A folder or a zip says its files'
   names, which are shared out in runs that follow one another, one run a thread with a
   reader of its own; what each thread read is taken in in name order, so the index is as if
   read in turn. The browser fills as results arrive: the index so far is handed over at once
   for the first file, then about ten times a second at most (`index/pace.rs`), each report
   put together for the handing over and kept by the state as it is, with no copy; reporting
   every few files cost more the larger the export was. A DICOM file with no
   image, such as a structured report or a PDF, is listed as a document; any other entry that
   is not a DICOM image is skipped and counted. Before the DICOM library is given any file, here or when one
   is opened whole, `nesting.rs` walks the same bytes with the library's own token reader and
   refuses a file whose sequences nest more than 64 deep: the library builds nesting by
   recursion, and a deep enough file would overflow the reading thread's stack (SECURITY.md,
   "Files nested too deeply"). A refused file is listed with the reason. Every thread that
   reads files (the header threads, the workers and the volume builders) has a 16 MiB stack as
   a second line.
3. Selecting a series queues decoding of its slices on worker threads, nearest slices first.
   Each worker reads through a reader of the source of its own, so a zip or a folder is read
   by several at once. Decoded frames are cached under the memory budget (below). A slice's
   three preset windows are worked out when it is shown, not when it is decoded for a
   volume, from one count of its values (`volsa_volume::preset_windows`). Those of the kept
   volume's slices are remembered by the workers, so a step back to a slice already seen works
   nothing out, and those asked for a slice that a newer step has overtaken and no viewport
   shows are not worked out at all (`worker/shown.rs`).
4. `volsa-render` uploads the current frame once as a single-channel floating-point texture. A
   shader applies window/level, so changing contrast never decodes or uploads again.
   The shader then gives the value's share of the window a colour: grey, written as the share
   itself, or a row of the colour table (below), backwards when the scan is inverted. The map
   and the way round are two numbers beside the window, so changing them uploads nothing.
5. The app draws overlays (orientation letters, scale bar, corner text) with `egui` above the GPU
   viewport.

### The colour table

`volsa-render` works out a few colour maps (`colour.rs`, `colour/maps.rs`): grey, three whose
lightness rises by the same step from one entry to the next (Warm, Dusk, Sea), and one of two
ends about a pale middle (Blue to red), each from a few stated numbers in the Oklab colour
space and none from a published table. `ColourTable` puts them on the device once, as one small
texture of 256 colours to a row and a row to each map, with a bind group of its own; it belongs
to no one pipeline. A shader that colours values has `colours.wgsl` put before it, binds the
table as a group, and calls `coloured(share, how)`, where `how` is the row and whether to read
it backwards (`Colour::numbers`). The slice shader, the plane shader and the colour bar
(`colour_bar.rs`, a pass of its own that draws one row along a rectangle) all read it so, and a
second scan laid over the first is to read it the same way. Row 0 is grey, for which `coloured`
writes the share itself: a grey picture is, to the bit, what was drawn before there was a
table. The 3D looks do not read the table and stay grey.

In the app the choice is the scan's, not a viewport's (`colours.rs`, `Action::Colour`): every
viewport that shows the scan and the three planes hand its `Colour` to their pipelines, so one
scan is never shown two ways. A picture not in plain grey has a legend written over it
(`ui/legend.rs`): the bar, drawn on the card, with the ends of the window beside it and the
map's name. A slice saved as a picture is made on the processor from the same rows
(`Colour::bytes`), with the legend as a band of pixels beneath it (`ui/viewport/picture/band.rs`).
The map, as a number, and whether it is inverted are kept with the place a scan was left at.

The 3D scene follows the series of the active viewport:

1. A worker, on threads of its own so that a slice a viewport asks for never waits behind
   it, first checks that the system can still give Volsa what the volume will hold, and
   otherwise says so in a sentence. It decodes every slice of the series straight into a
   `HeldVolume` (`volsa-core`): the values as stored, 16-bit whole numbers with one rescale
   (or 32-bit numbers where whole numbers cannot give them exactly), in slabs of whole slices
   of up to 32 MiB, and the transform that places each voxel in the patient. For a series of
   more than 256 slices every eighth slice is decoded first and reduced at once to a small
   preview, which the window draws, labelled, while the rest are decoded slab by slab. The
   worker makes the preview ready for the graphics device (its values as the device holds
   them, and the largest in each block), so the window only hands its bytes over. The
   one volume in use is kept in a store shared with the window. A series is decoded once and
   held once: while its volume is being built the viewport's own request decodes only the
   slice on show, or, when that slice is already in the volume being built, has a worker copy
   it out of there, and once the volume is kept the series' frames leave the cache and the 2D
   viewport reads its slices out of the volume. A volume that gives way to another, or a
   build that fails, leaves its slices in the frame cache.
   One memory budget (2 GiB, or a quarter of the computer's memory if less, or what
   `preferences.json` says) covers the volume's values in memory, the frame cache and, on a
   card that shares the computer's memory, the card's copy. The frame cache has what the
   volume leaves of it. Past the budget, finished slabs wait in Volsa's spill file (below),
   the least used first, and come back when read.
2. The window's own thread, and no other, hands the volume to its graphics device, a little
   each frame, so that the window never pauses long and no other thread uses the device
   while the window sets itself up. Handing bytes over is all that thread does. A thread
   of the hand-over's own (`volsa-render/src/upload/feed.rs`), which never touches the
   device, reads each slab (from the spill file, where it has been put away), turns it into
   the texels the texture stores, and first looks through a volume held as floats for its
   smallest and largest value; it keeps one slab ahead and no more. Each frame the window's
   thread takes what is ready and passes on whole slices of it, at most 16 MiB a frame of a
   volume and of labels together and one slice at least, and never waits for a slab that is
   not ready. What the first scan needs built on the device (what finds the largest value
   in each block, what makes the curve for smooth planes, what finds the blocks of labels
   that hold no part) is built a piece a frame from the window's second frame on, so that
   no shader is compiled while a scan is being shown. 16-bit whole numbers go as they are stored
   (`R16Unorm`, a signed one moved up by 32,768), so the shaders' windowing is unchanged;
   other volumes go as 16-bit floats. A series longer than one texture may be (the card's
   longest 3D side, or 512 MiB) goes into up to four textures cut along its slices, each
   ending on the slice the next begins with, and both shaders read them through one function
   (`slabs.wgsl`); only a series that fits neither is halved, on a worker, and the scene says
   so; one the device turns down all the same is halved once more, also on a worker. The window's device asks for the card's own limits and, where offered, 16-bit
   normalised textures, and both devices set memory aside in small blocks. The largest value
   in each block of voxels, which lets a line of sight step over what is empty, is worked
   out by the device itself, slab by slab, by drawing into the slices of a second, small
   texture; for a device that cannot, the thread that makes the slabs ready gathers it as it
   goes and hands it over with the last.
3. For every pixel a fragment shader builds the line of sight from the camera, clips it to the
   volume's box in texture space (so a tilted stack needs no resampling), steps past the blocks
   with nothing to draw, and walks the rest: adding up lit, windowed values (Surface, VR) or
   keeping the brightest (MIP). Cut planes shorten the line; the 2D slice is an opaque sheet.
   In VR and MIP a step is half a voxel along the axis the line crosses fastest; in Surface it
   is half the least distance between voxels from every side.
   Surface and VR draw nothing fainter than a tenth of the window, so the noise in the air
   about a patient is neither shown nor allowed to dim what is behind it.
   The Surface look is lit in one of two ways (`light.rs`, `light.wgsl`). Even is the light
   of the viewer's own eye: the shader's `fragment` function, which is left word for word
   as it stood before there was a choice, and is held to that by its text and by drawing
   with a kept copy of the old shader on the same device, pixel for pixel. Lit has a
   function of its own, `fragment_lit`, in a pipeline made when the first lit picture is
   drawn: a light fixed to the camera, up, to the left and towards the viewer, with a
   weaker even
   light: along the line of sight the two are gathered apart, and the place where half the
   light has been stopped is kept with the way the surface faces there. What is gathered is
   not the grey the window makes of each value but mostly one pale tone (`toned`, four
   fifths of the way from that grey to white), as a cast of the surface would be: a surface
   that is dark in the scan would otherwise stay dark however it is lit, and the light is
   there to show shape. The face of a cut and the slice drawn in the scene are not lit and
   keep the window's own greys, as in even light. From that place,
   lifted a little off the surface, one line is followed towards a point of the light's
   disc, in steps that lengthen and step over empty blocks, and dims the side light by what
   it met; a few short lines spread about the way the surface faces dim the even light
   where they are stopped nearby. All of it reads the textures the device already holds
   and a few more numbers in the scene's uniform; nothing is worked out on the processor.
4. The picture is drawn off the screen and shown by `egui` as an image. While the camera
   moves it is drawn as finely as the device keeps up with: the device is timed on the
   pictures it draws in full, and never waited for. Where the device stamps the time at the
   start and the end of a pass (asked for on a graphics card, not on software graphics) the
   two stamps are read back a frame or two later; elsewhere a picture is handed over when
   the device has nothing else in hand, and the time runs until the device is heard to have
   done it. The moving picture is drawn in full, at three quarters or at a half of the
   size and fineness, whichever is the finest expected to fit in 8 ms, and at a half until a
   time has come. A lit picture is timed apart from an even one (of its two passes, the one
   stamped is the one that draws it into the average), and gives up fine shadows (fewer,
   longer steps) before it is drawn smaller. Each picture of a lit view moves the start of
   its lines, the point of the light's disc and the short lines by a different fixed amount;
   while the view is still the device averages them in one texture of 16-bit floats the
   size of the picture (`averaged.rs`), each counting for one part in as many as have been
   drawn, and a small shader copies the average into the 8-bit picture that is shown.
   `scene/sharpen.rs` keeps the count: after the 48th picture nothing asks for another
   frame, and any change to the scene, its size or the picture on the device starts again
   from the first. Each still picture is drawn as finely as fits 16 ms, so a slow device
   sharpens a smaller picture. The same path draws the pictures that are saved, once the
   whole volume is on the device: a lit one is the average of all 48, one handed to the
   device at each frame so that the window answers meanwhile, and the average read back
   after the last (`lit_picture.rs`); each picture of a turntable is the average of 16,
   drawn one after another. A picture's file is made and written, and a turntable's
   pictures are put together into its file, on a worker. What a lit picture needs built on
   the device (the pipeline that draws into the average, and the one that copies it) is
   built before the first scan is opened, a piece a frame after what every scan needs.
5. The camera has no perspective and lives in patient space, so nothing is mirrored, a scale bar
   holds across the picture, and the letters at the edges come from the same rule as in 2D.

The plane views and measuring hang on one point, the position:

1. The state holds one position in the patient, inside the scene's volume. Everything that
   moves through the volume moves it: a click in a plane view or on a surface in 3D, the wheel
   over a plane, a grip in the scene, and, while Link is on, scrolling a 2D viewport of the
   same study. Linked viewports in turn go to the slice nearest the position.
2. `volsa-volume` gives the three planes of the volume through the position. They follow the
   volume's own axes, each named by the anatomical plane it is nearest, so the scan's own
   slices are never resampled and a tilted scan is shown tilted.
3. Each plane is drawn by a small fragment shader that reads the scene's own 3D texture: for
   every pixel of the panel, the point of the patient it shows, then the value there, through
   the window. The value's share of the window is coloured as a slice's is, from the colour
   table, in the colours of the scene's scan. A plane view therefore costs no second copy of the volume. With Smooth on,
   the device turns the volume it holds into the coefficients of the cubic B-spline through
   its values: compute shaders run the spline's filter along every line of voxels, each way
   in turn, in a texture they read and write in place, and the result is copied into a
   second texture as large as the volume, which the same plane shader reads with eight
   blended reads a pixel. Nothing passes through the processor. A device with no compute
   shaders, or with no room for the working texture, leaves it to a worker, which hands the
   coefficients over as before.
4. Annotations (rulers, angles, regions, markers) are points in millimetres, kept with the
   series they were made on: the patient's, where the files say where the slices lie, or the
   picture's own, from its Pixel Spacing alone, which each such annotation says (its
   `Scale`). `measuring` decides which from the files alone, and why nothing can be measured
   when it cannot; it never takes a detector's spacing for the body's. They are drawn on the
   2D slices as soon as one is shown, as well as on the planes and in 3D, with no volume
   needed. What each measures is worked out from those points and from the scan's own values,
   never from the screen: a region on a slice from that slice, read in place once
   (`Session::read_slice`). A slice or a plane view shows the ones that lie in its layer; the
   3D scene shows them all, in front of the picture.
5. The list is written to `annotations.json` in Volsa's local folder (version 2 when a
   measurement is in a picture's own millimetres, otherwise version 1, as 0.6.0 wrote it;
   either opens), filed under a hash of the series, and can be saved as a table or
   as JSON, each saying whose millimetres a measurement is in. None of these holds anything
   that says whose scan it was.

Labelled parts come from files made elsewhere, or from a run that Volsa makes itself (the next
section), and are kept apart from the scan:

1. A worker reads the label file and, if there is one, the table of names beside it.
   `volsa-labels` turns them into a label set: for every voxel of the label volume the part it
   belongs to, the transform that places those voxels in the patient, and the parts with their
   names, colours, volumes and what the table says of how each was made. The workers keep the
   one set in use, as the volume store keeps the one volume.
2. The label volume keeps its own grid and is never resampled onto the scan's; see
   [adr/0004-labels-own-grid.md](adr/0004-labels-own-grid.md). Labels and scan meet in patient
   space only. The state holds what is shown of the labels (which parts, how solid, which is
   selected) and the study they were opened on; they are drawn on that study's series and on
   no other, and labels whose box lies nowhere near the series are refused.
3. The window puts one copy on the graphics device: the part numbers as a 3D texture of
   whole numbers, and a small texture of how each part looks, which is all that is sent again
   when a part is hidden, faded or selected. The part numbers are held in memory as the
   texture stores them and go to the device as a volume does, whole slices of at most 16 MiB
   a frame, after any volume on its way there; nothing draws from a label set, and the blocks
   that hold no part are not looked for, until its last slice is there.
4. The plane shader, for each pixel, finds the point of the patient it shows and reads the
   part there from the nearest label voxel: a line where the part changes, and a tint inside
   it when asked. The Parts look is a second scene shader that walks each line of sight
   through the label volume, finds where it enters a shown part, and lights that surface from
   how the part's own voxels slope; cuts shorten the line as they do for the scan. The
   device first finds which blocks of the label volume hold no part at all, and a line of
   sight goes straight to the far side of such a block.
5. Which part is under the pointer is worked out on the processor by `volsa-labels`, from the
   same label set, so naming and selecting a part read nothing back from the device.

## Labelling a scan: the path of a run

Volsa labels a brain scan with SynthSeg 2.0's networks, run through ONNX Runtime. It ships no
network, and the zip a release offers carries ONNX Runtime but never DirectML or the weights;
see [models.md](models.md) for what a person provides and
[adr/0006-voxa-runs-a-labelling-model.md](adr/0006-voxa-runs-a-labelling-model.md) for why it is
built as it is. Nothing else in Volsa depends on any of it.

1. **Looking.** When Volsa starts, and when the person names another folder, a worker looks
   at whether this computer can label a scan: it reads the model folder and checks every
   network file against the folder's list (`volsa_models::read_model`), loads the runtime from
   its folder with telemetry switched off (`Runtime::load`), and lists the graphics cards. The
   answer is a `Ready` in the state: yes, or a sentence that says what is missing. The runtime
   is loaded once in a program's life, so a runtime folder changed later takes effect at the
   next start.
2. **The button.** **Label this scan** in the Tools tab sends `LabelScan`. The reducer starts
   a run only if the computer is ready, no run is on, no label file is being read and the
   scene holds a built volume. It picks the model (Automatic takes the robust one when any
   slice spacing is over 3 mm) and sends `Effect::LabelScan` with the series, what is wanted,
   where the person wants it to go, and how much of its card the window holds itself.
3. **Where it fits.** The worker takes the volume kept for the series and, once any run before
   it is over (one run goes at a time), works out how many voxels the networks would be given,
   whole and cut to the head (`volsa_segment::sizes`). It reads what the computer has just
   now (each card by its identity with what the system lets Volsa use on it, and the ordinary
   memory the system can still promise) and asks `volsa_models::rungs` for the places that fit,
   best first: the whole scan on each discrete card, then the processor, then the scan cut
   to the head on each, where cutting makes it smaller. A run that fits nowhere ends with a
   sentence that says what it needs and what the computer has. The run goes on a thread of
   its own, not on the workers' pool, and waits there for its turn; one that is stopped while
   it waits gives up at once and lets its volume go.
4. **The networks.** For each place in turn `volsa_segment::label` prepares the volume (resamples
   to 1 mm if need be, turns its axes to the order the networks were trained on, scales
   brightness between its 0.5th and 99.5th percentile, pads each side), finds the structures,
   and tidies them. Finding is SynthSeg's: the standard network twice, once mirrored, and the
   two answers averaged; or the three robust networks in a row, each given the class at every
   voxel that the one before found; then the cortex network if the areas are wanted; then the
   scores network, given the classes in a 224 cube. Each network is opened on the place's
   device when it is needed and let go before the next. The scores network may go on the
   processor when the card cannot hold it. A card that has no room, or that stops answering, gives
   way to the next place, and the result says so when the place that worked is the processor
   or another card. A card is found by its identity each time
   a network is opened, since the system's list changes its order while a program runs.
5. **The result.** The labels are on the 1 mm grid of the preparing step, turned back to the
   scan's own axes, with their own place in the patient: they are never resampled onto the
   scan, as [adr/0004-labels-own-grid.md](adr/0004-labels-own-grid.md) requires. A table names
   every part, from the model folder's lists, and carries the model's verdict from its scores
   (failed below 0.65), who made the labels (the model and the SHA-256 of its list, the
   device, the day) and the notes. The worker builds the label set and reports it with
   `LabelsRead`, as it reports a label file, so from here on the labels are drawn, listed
   and counted by the code described above. A part's volume is its voxels counted. The
   worker holds a run's set aside until the state takes the report in and asks for it
   (`TakeLabels`): only then is it the set drawn, so what is drawn is always what is listed,
   even when **Stop** is pressed between the report and the state's taking it.
6. **Keeping.** After the report, the worker writes a gzipped label file and its table, for
   every result so that **Save as** can offer them, and, once the state has taken the result
   in, keeps them under the local folder if the person has not switched keeping off. A kept
   result is found again when the same series is shown, and the Tools tab offers to show it,
   make it again or delete it.
7. **Stopping.** A run says what it says with its own number. It ends when the person presses
   **Stop**, when the scene moves to another series, when another export is opened, or when the
   store no longer holds the volume it began with; what it reports after that is dropped. A
   network on a card finishes what it was handed before it answers; on the processor it stops
   between two steps.

The runtime sits behind a trait, `Network`, so the arithmetic around the networks is tested with
stand-ins and no runtime, and another runtime could replace this one. The window draws with
one graphics device and ONNX Runtime uses its own; the window tells a run how much of its card
it holds, so that the run leaves room. If the window's device is lost, `eframe` cannot be given
another: `volsa-app/src/ui/lost.rs` watches for it from the start, the work in hand goes on, and
the person is told once, in the window and in a message box, to start Volsa again. Annotations,
saved views and kept results are written by workers and do not depend on the card.

## Plugins: the path of a run in a helper

A plugin is a model a person adds, as a folder with a `plugin.json` ([plugins.md](plugins.md);
[adr/0007-plugins.md](adr/0007-plugins.md) for why it is built as it is). Its network never runs
in Volsa's own process.

1. **Adding.** **Add a plugin…** sends `PluginAction::Offer` with the folder. A worker checks it
   (`volsa_plugins::check_folder`: the description, every listed file's name, kind, size and sum,
   the network's structure, and that the network fits the description) and the state shows its
   card. **Add** copies the listed files under the local folder's `plugins`, into a folder named
   by the description's sum, checks the copy again, and measures the network on the processor
   and on each discrete card (`volsa_plugins::measure`), keeping the figures in `measured.json`
   beside it. A plugin that cannot run on the processor is removed again.
2. **Asking.** **Run** sends `PluginAction::Run`. The reducer refuses a scan of a modality the
   plugin does not list, warns before a contrast the scan's description names that it does not,
   and otherwise starts the run, stopping any labelling run; the two share one turn.
3. **The helper.** On a thread of its own, the worker chooses a place where the measured need
   fits (`volsa_plugins::places`, with labelling's **Runs on**), measuring first where none was,
   and `volsa_plugins::run_plugin` starts `volsa.exe --plugin-helper` through
   `volsa_models::start_helper`, which puts it in a job object (ends with Volsa or on **Stop**,
   starts nothing, memory capped at the measured need with a quarter added) before telling it
   anything. Over its pipes Volsa sends the job; the helper checks the network's sum, loads the
   runtime with telemetry off and opens the network. Volsa then samples, scales and sends each
   box or block as 32-bit numbers, and the helper answers each with its labels as 16-bit
   numbers. Nothing is written to disk. A card with no room, or one that stops answering, gives
   way to the next place.
4. **The result.** Volsa puts the labels together (each voxel from the nearest block's centre),
   keeps the largest piece if asked, and makes a label set on the plugin's own grid, with a
   table whose `added_by_you` part names the plugin and whose first note is the contrast stamp
   or note. The worker keeps it as the series' result for that plugin and the state opens it as
   labels, so it is drawn, listed and exported as any labels are, with "Added by you, not part
   of Volsa" first.

## Kinds of series, and volumes of a series

An export holds more than volumes: locating images, single images, pictures in colour, stacks
that are not regular. `SeriesInfo::kind` names what a series is, from what the index found,
and the rail of scans says it in words, and marks a plain stack or a series that cannot
be read; only a stack that cannot be shown in 3D and images that cannot be read are faults. What the files say of how a series was acquired (plane, 2D or 3D,
family of sequence, times, flip angle, field strength) is kept in `ScanFacts`, read from the
first image; images in several planes are given no plane.

A series that fills every position more than once, the same number of times, holds several
volumes. The index splits it, telling the volumes apart by the first of the temporal position,
the diffusion weighting, the echo time, the trigger time and the acquisition number that does
so, and lists each volume as a series of its own whose `VolumeSet` says which volume it is of
how many, and what sets it apart. Everything made for a series works on a volume unchanged;
the list shows one card for the set, and a viewport steps between its volumes. See
[adr/0005-volumes-of-a-series.md](adr/0005-volumes-of-a-series.md).

A picture in colour is decoded with a colour for each pixel beside its brightness. A viewport
draws it as a texture in its own colours; it has no window, and no 3D view.

## What is kept on this machine

In two folders the system gives Volsa. The settings folder (`config_dir`, on Windows in the
roaming profile, which a managed network may copy to its servers) holds only
`preferences.json` (the window's size, the interface's size, the shares of the window's width
the series list and the tab panel take, whether the person folded either, the tab open, the
theme, the layout, orientation, linking and how labels are drawn). The local folder
(`data_local_dir`, which stays on the machine) holds the rest: the saved views and annotations of each study, `choices.json` (what was chosen for labelling: the
model, the cortex areas, where a run goes by the card's name, whether results are kept, and
the two folders of the model and the runtime, which are its only paths), a `labels` folder
holding the result of labelling kept for each series, as a label file and a table named by a
hash of the series, `volsa.log`, and, only while a volume past the memory budget is open, a
spill file `cache/spill-<random number>.volsa`: the numbers of that volume's slabs and nothing
else (no name, no tag, nothing to say whose scan it is), opened by Volsa alone (on Windows no
other program can open or delete it meanwhile), deleted when its volume gives way and when
Volsa closes, and, if a stop left one, when Volsa next starts. 0.5.0 and earlier kept all
but the log in the
settings folder; as a newer Volsa starts, `moved.rs` moves what is there into the local folder,
each file whole and never over a different file of the same name (a result's two files go
together or not at all), and logs in a sentence what it moved and what it left, by Volsa's own
file names and a count of result files, whose names are hashes. The log is written by Volsa's
own `tracing` subscriber, which takes
only Volsa's crates' events and only the fields named in `log::OWN_WORDS`, so that nothing a
file says can reach it. Labelling adds no subscriber of its own: its notices are logged by
kind and key only, and the runtime's own words for a failed network, with every path taken
out, are logged as a warning by the worker. A picture of the window taken with
`VOLSA_CAPTURE` reads none of these and writes none.

## State

All application state lives in one `AppState`. It changes only through one `Action` enum handled
by one pure function, `reduce`, which returns the `Effect`s to run (start indexing, request
frames, build a volume, work out the curve for smooth planes, read labels, look for the
labelling files, run the labelling networks, stop them, keep and find a result, read and write
saved views and annotations, find the surface under a click in the 3D view). Workers report back by sending further `Action`s. This makes every interaction testable
without a window: dispatch actions, assert on state.

## The window

`volsa-app/src/ui` is the window. It draws from `AppState` and the workers' reports each frame and
holds no scan data of its own: the pictures read their slices and volumes from the session.

### What the window's thread does not do

The window's own thread brings no slab of a volume back from disk and does no work that grows
with the scan, so that a frame never waits (the stage design of 2 December 2026, part 2;
requirements NV-01 to NV-11). Where it needs a value it reads one number in memory, or has a
worker read it, and anything larger it asks of a worker, which answers with an `Action`:

- **The value under the pointer**, on a slice (either side of a wipe's line) and on a plane,
  is one voxel read from memory with `HeldVolume::value_in_memory`, which neither reads the
  disk nor waits for a slab another thread holds. Where the voxel is on disk, or its slab is
  busy, `Workers::value_of` (`worker/values.rs`) has a worker read that one number from the
  spill file with `HeldVolume::value_in_place`, the slab staying where it is, and say
  `Action::ValueRead`; the window shows the value when it looks again. The last 64 values read
  so are remembered.
- **A click on the scan in the 3D view** becomes `Action::Surface(Ask)` and then
  `Effect::FindSurface`. A worker follows the line of sight through `HeldVolume::in_place`,
  a view of the volume whose every value is read where it lies, and answers with
  `Action::Surface(Found)`. Clicks are answered one at a time in the order they were made
  (`worker/surface.rs`), each answer carries the series and the tool of its click, and the
  scene acts on each once, with that tool, in a later frame (`ui/scene.rs`, `answered`); one
  whose series or tool has changed places nothing. A solid in the Parts look is still found
  at once: the labels are in memory.
- **A volume is put away on disk** only when its slices are drawn from the graphics card.
  One volume of several, or a series in colour, has its slices copied from the values on this
  thread, and stays in memory.
- **A slice of a volume still being built** is copied out of it by a worker and arrives as a
  decoded slice does.
- **A volume the graphics card turns down** is not halved here. The scene notes the refusal
  (`ui/scene/gpu/refused.rs`) and asks the workers for a copy halved once more
  (`worker/card.rs`), which is kept with the volume and offered to the card like any halved
  copy; meanwhile the scene draws what the card holds and says a smaller copy is being made.

Still done on the window's thread, each once for something the person did and not every
frame: the statistics of a region as it is finished (on a plane they are read through
`Grid::value`, which brings back the slabs the region crosses; on a slice, one slice is read
where it lies), a slice saved as a picture, the small picture of a held series made late, and a
volume handed to the card again after the graphics device was lost (read from the spill file,
a slab a frame).

### Its parts

| Part | Where | What it holds |
|---|---|---|
| Top bar | `top.rs`, `top/menu.rs`, `bars.rs` | **Open**, the study's name and date, the search box, help, the theme (a menu of System, Light and Dark) and the menu (Settings, full screen, where the log is, About), on one line; Settings is `settings.rs`; in a narrow window the study's name goes first, then the search box shortens |
| Bottom line | `notices.rs`, `bars.rs` | The disclaimer, word for word, and the notice area: the newest notice, how many there are, and a list of all of them with **Dismiss** |
| Rail of scans | `rail.rs` and `rail/` | A card for each scan under each person's and study's heading, then **Other files** (closed until opened); only the cards in sight are laid out, from rows kept between frames; folds to a strip |
| Strip and pictures | `strip.rs`, `layout.rs`, `pictures.rs`, `viewport.rs`, `planes.rs`, `scene.rs` | The strip chooses **Slices** (1, 2 or 4 viewports), **Slices + 3D**, **Planes** or **3D**; beneath it the 2D viewports, the three planes and the 3D scene as the arrangement shows them; in a narrow middle the strip's buttons fold into one menu |
| Tab panel | `panel.rs`, `tabs.rs` and `tabs/` | **View**, **Measure**, **3D**, **Labels** and **Tools**, one open at a time; folds to a strip of icons |
| A document | `document.rs` | A structured report as text, a PDF's "Save a copy", or any other file named, in place of the strip and the pictures |
| Floating windows | `floating.rs`, `about.rs`, `help.rs`, `tags.rs`, `scene/export/progress.rs` | About, the help, a file's tags and a turntable's progress open over the pictures, never over the rail, and Esc closes the one opened last |
| Search | `search.rs` and `search/` | Opens with Ctrl+K, `/` or a click; finds actions, the parts of open labels, scans and help topics; its index is rebuilt only when they change |
| Themes | `theme.rs` | System, light and dark, defined once each; the pictures stay on black |

`screen.rs` and `screen/folds.rs` set the parts out. The window is fitted to the screen it opens
on; the rail's and the panel's widths are shares of the window's width, can be dragged, and
are kept; and below 760 points across at most one of the two side columns is open and the
pictures keep 200 points, the window folding them itself as it becomes narrow (such a fold is
not kept as the person's). The Tab key goes through the top bar, the rail, the pictures and the
panel in that order, so the pictures are drawn before the panel beside them.

### The list of actions

Every action a person can take is described once, in `ui/commands.rs` and its `commands/table/`
(a file for each part of the window), as a `Command`:

- `id`, which never changes, and `name`, what it does in plain words;
- `label`, what its button shows (which may be short, such as `1` or `VR`), and `explains`, a
  second line for the hint;
- `words`, the other words it is searched by;
- `key`, if it has one, and `place`, where it lives (the top bar, the menu, the strip, a tab, a
  card, the rail, the panel);
- `profiles`, the kinds of scan (CT, MR, basic) it is offered for when not all;
- `why_not`, a function from the state to the sentence that says why it cannot be used now,
  or `None`;
- `does`: either a change of state (an `Action`, made from the state when it is run) or a
  `Request` for the window itself (open a file, fold a column, show a tab, save a picture).

The buttons, the keys, the help's list of keys, the search, the hints and every control's
screen-reader name all read this one list, so a name, a key or a hint is written once. A button
that cannot be used is drawn greyed with its reason; in the search it is listed with the reason,
and running it posts the reason. A plugin system is to add its tools to the same list at run
time. Tests over the list (`commands/table_tests.rs`, `search/tests.rs`, `access_tests.rs`)
check that every action is found by its name and by each of its words, that no two share a key
in the same place, that every key does what the list says, and that every button the walk meets is
an entry or on the walk's stated lists (a row that belongs to one item, and the answers to a
question; requirements UI-03 and UI-04). The progress window of a turntable is outside the walk,
and its Cancel is by hand.

### Taking a picture, and timing the window

`VOLSA_CAPTURE` makes Volsa save one picture of its window and close (`ui/capture.rs` lists the
words `VOLSA_CAPTURE_SHOW` takes, among them one for each tab, `search` and `notices`).
`BareWindow` (`ui/bare.rs`) lays out the bar, the bottom line, the rail and the panel with no
screen and no pictures; the tests of the window's small sizes use it, and
`cargo run --release -p volsa-app --example measure_window` times it for a made-up study of 500
series, the measurement that spec 7.17 holds to 0.6.0's bars and list.

The real window times itself. A `Recorder` (`volsa-app/src/stopwatch.rs`) charges each frame of
the window's thread to its phases by laps, one reading of the clock each: taking in the workers'
reports and reducing them, upkeep, the bars and the rail, the pictures, what was handed to the
graphics card (timed where it is done, inside the pictures, by `stopwatch::handing`), the tab
panel, the notices and keys, and applying the frame's actions. How long the whole frame took,
with what eframe does after `ui` (turning the shapes into triangles and giving them to the
card, without the wait for the screen), is known only as the next frame begins, and what is
left of it is charged to painting then. The last 512 frames are kept in a ring made once.
Nothing in it asks for a frame: a window at rest stays at rest. `ui/watch.rs` holds it for the
window, with the speed line, an action found by search that writes the usual and the worst
frame in the bottom line.

`VOLSA_REHEARSE` names a `.json` file: Volsa then plays a fixed script on the study it was
started with (`ui/rehearse.rs` and `ui/rehearse/script.rs`), a step a frame, once the scan is
on the screen and its volume on the card: through the slices, the window changed, the 3D view
turned, the pointer over a slice and over each plane, the position dragged on each plane, and
another series shown and left again. Its actions go through `reduce` as a person's do, and its
pointer goes into the frame's input in `raw_input_hook`, so the planes read the value under it
and move the position by their own code. Each stage's frames are summed up apart (frames,
median, 99th in a hundred, worst, how many over 16.7 ms and 33 ms, the worst frame's longest
phase, and every frame over 2 ms, the longest 24, by part), the file is written and the
window closes. The file holds times, counts, the names of stages and phases, the scan's dimensions and the adapter's name, and nothing else; like a
picture, a rehearsal reads and writes none of what Volsa keeps between runs. The budgets and
what was measured are in `docs/measurements/2026-12-02-in-the-window.md`.

## Coordinates

DICOM patient coordinates are left-posterior-superior (LPS) millimetres: +x towards the patient's
left, +y towards the back, +z towards the head. Voxel coordinates are (column, row, slice). Screen
coordinates are pixels in a viewport. They are distinct types; see
[adr/0002-coordinates.md](adr/0002-coordinates.md).

## Errors

Nothing a file contains may crash the application; see [adr/0003-errors.md](adr/0003-errors.md).

## Decoding and what the tests cover

`decode_slice` reads images stored uncompressed, with run-length encoding (RLE), as JPEG
(baseline, extended and lossless) and as JPEG 2000 (lossless and lossy), and files whose data set
is deflated. Any other compression is
named on the series card when the scan is indexed, and decoding it returns
`UnsupportedTransferSyntax` with the same name.

A picture stored in colour, 8 bits a sample, as red, green and blue or as brightness and two
colour differences, is decoded to a colour for each pixel, with each pixel's brightness as its
value. Palette colour, deeper colour and the subsampled ways of storing colour are declined in
a sentence that names them.

The decoders for compressed images come from `dicom-pixeldata`. They are other people's code fed
with whatever a file holds, so each call is wrapped: a panic inside a decoder becomes a `Decode`
error for that one slice. A decoder makes room for a whole frame from what the header says, and
a request for memory that fails stops the program outright, which no wrapping catches. So
before any decoder is called, a file is refused in a sentence when it says one of its images
takes more than 256 MiB once decoded (larger than any MRI image: a slice of 1024 by 1024 values
of 16 bits takes 2 MiB), or when its pixels are stored uncompressed and it holds fewer bytes of
them than its header says (`decode/declared.rs`).

Label files are made the same way for tests, by the `testkit` feature of `volsa-labels`: NIfTI
files of every kind of number labels are stored as, in either byte order, placed either way a
NIfTI file can place its voxels.

Tests build their files in memory with the `testkit` feature of `volsa-dicom`. They cover
uncompressed pixels (unsigned, signed, 8-bit, `MONOCHROME1`, per-frame rescale in a multi-frame
file), pictures in colour, and RLE, for which the test writes the compressed frame by hand. A
JPEG picture is encoded in its test by `jpeg-encoder`, a development dependency. A JPEG 2000
picture is a small made-up file kept with the tests, written by `tools/fixtures/make_ramp_j2k.py`,
and is decoded exactly. A deflated file is deflated in its test. Lossless JPEG and lossy
JPEG 2000 have no test of their own. Files nested too deeply are written byte by byte by the
testkit's `nested_slice`, since the library's own writer recurses as its reader does; their
tests read on a thread with a 1 MiB stack, so that it is the check on nesting that keeps them
from overflowing it.

Labelling is tested in layers, none of which needs a runtime or a model folder. Each of
SynthSeg's preparing and tidying steps is held to arrays that SynthSeg's own Python made from
small made-up volumes (`tools/golden` makes them; they are kept under
`crates/volsa-segment/tests/golden`). The steps between the networks, the mirrored run and the
224 cube are run with stand-in networks (the `testkit` feature of `volsa-models`), the model
folder check with folders made in the test, the sums that say where a run fits with made-up
cards, and the reducer and the Labels and Tools tabs by actions and state with no window. A label file is
written and read back. So `cargo xtask check` needs neither on the machine. It is meant to
pass on Windows and Linux; for 0.5.0 it has been run on Windows only, and has not been built
or run on Linux. The tests that run the real networks on the converter's made-up head are marked
ignored and run by `cargo xtask check-models`; `runtime.rs` and `cards.rs`, which cannot run
without a runtime or a card, are left out of the coverage count.

Drawing is tested on a graphics device with no window (`crates/volsa-render/src/gpu.rs` and the
modules beside it). Every such device comes from one adapter (the tests that draw in software use
a second, of their own) and is started in turn with the others. On Windows none tries OpenGL: a
driver's OpenGL side can stop every thread of the program from starting or ending once a thread
that used it has ended, which stopped a run of the tests now and then. Vulkan and DirectX 12 are
tried, and DirectX 12 brings WARP, the device in software that a computer with no graphics card
draws with; `WGPU_BACKEND` names others, and is needed on a Windows computer that could draw only
with OpenGL. The tests of the interface that need the kind of device a window has (egui-wgpu's
default limits) get it from `volsa_render::render_state_without_a_window`, and
`crates/volsa-render/tests/one_instance.rs` fails when a source file outside volsa-render's `gpu`
modules makes a graphics instance of its own, whether by wgpu's constructors or by egui-wgpu's
builder. The window's own instance is made by eframe, and is not covered.
