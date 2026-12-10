//! The grid of viewports: what each one draws, what is written over it, what is measured on
//! it, and its mouse.

use std::sync::{Arc, Mutex};

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui};
use egui_wgpu::RenderState;
use volsa_core::{SeriesId, SeriesInfo, StudyInfo};
use volsa_dicom::Frame;
use volsa_render::{LabelsOnDevice, SlicePipeline, ViewTransform};

use super::overlay;
use super::theme;
use crate::action::Action;
use crate::measuring::SliceValues;
use crate::state::AppState;
use crate::ui::commands::Request;
pub use dropped::Carried;

mod annotate;
mod by_hand;
mod by_keys;
mod cells;
mod colour;
mod drawn;
mod dropped;
mod from_card;
mod menu;
mod mouse;
mod picture;
mod said;
mod tools;
mod value;
mod wipe;

pub(in crate::ui) use by_hand::view_axes;
use cells::narrowed;
pub use cells::{grid, message, pixel_aspect};
use drawn::slice;
pub(super) use mouse::turned as wheel_turned;
pub use picture::save as save_slice;
pub use tools::Drafts;

/// Where a viewport gets a decoded slice from, by series and place: `None` until it is there.
pub type Frames<'a> = dyn Fn(&SeriesId, usize) -> Option<Arc<Frame>> + 'a;

/// Where a viewport reads a single value of a slice from, by series, place and the pixel as its
/// column and row: for the value under the pointer, which is asked for as the pointer moves.
/// `None` when the value is not there to be read, or the slice is a picture in colour.
pub type ValueAt<'a> = dyn Fn(&SeriesId, usize, (usize, usize)) -> Option<f32> + 'a;

/// Where a viewport reads the values of a slice from, where they lie, by series and place: the
/// values are handed to the reader given, if they are there to be read and the slice is not a
/// picture in colour. For what a region drawn on a slice holds, read once as it is finished.
pub type ReadSlice<'a> = dyn Fn(&SeriesId, usize, &mut dyn FnMut(SliceValues<'_>)) + 'a;

/// What a viewport reads slices from: the whole decoded slice, to draw it, a single value of
/// it, to say what is under the pointer, and its values in place, to measure on it.
pub struct Slices<'a> {
    /// A whole decoded slice.
    pub frame: &'a Frames<'a>,
    /// One value of a slice.
    pub value: &'a ValueAt<'a>,
    /// A slice's values, where they lie.
    pub read: &'a ReadSlice<'a>,
    /// The labels open, as the graphics device holds them, to draw over the slices of their
    /// study.
    pub labels: Option<&'a LabelsOnDevice>,
    /// The scene's volume, once the whole of it is on the card: the slices of its series are
    /// drawn from it, with no copy of their own.
    pub volume: Option<&'a volsa_render::VolumePipeline>,
    /// The scan compared, once the whole of it is on the card, for the view that compares.
    pub compared: Option<&'a volsa_render::SecondOnCard>,
}

/// Space between neighbouring viewports, in points.
pub const GAP: f32 = 4.0;
/// Thickness of the line round the active viewport, in points.
const ACTIVE_BORDER: f32 = 2.0;

/// What one viewport keeps between frames.
pub struct Gpu {
    pipeline: Arc<Mutex<SlicePipeline>>,
    /// The slice that is uploaded now, so it is uploaded once and not every frame, and whether
    /// it was of a susceptibility map shown in place of its series.
    uploaded: Option<(SeriesId, usize, bool)>,
    /// That slice as a picture in its own colours, when it is stored in colour.
    coloured: Option<egui::TextureHandle>,
    /// Draws the slice from the scan's volume on the card, when it is there.
    plane: super::planes::PlaneGpu,
    /// Whether the slice was last drawn so.
    from_card: bool,
    /// Part of a wheel notch scrolled on a touchpad and not yet acted on.
    part_notch: f32,
}

impl Gpu {
    /// A pipeline drawing into the window's own format, with nothing uploaded yet.
    pub fn new(render: &RenderState) -> Self {
        let pipeline = SlicePipeline::of(&render.device, &super::shaders::slice(render));
        Self {
            pipeline: Arc::new(Mutex::new(pipeline)),
            uploaded: None,
            coloured: None,
            plane: super::planes::PlaneGpu::new(render),
            from_card: false,
            part_notch: 0.0,
        }
    }

    /// Whether a slice has been uploaded, so there is something to see.
    pub fn has_picture(&self) -> bool {
        self.from_card || self.uploaded.is_some()
    }
}

/// One viewport being drawn this frame.
struct Pane<'a> {
    state: &'a AppState,
    at: usize,
    cell: Rect,
    /// The view the slice is drawn with: the person's own, mirrored if the convention asks.
    shown: ViewTransform,
    /// Whether the value under the pointer is the scan compared's, right of the line.
    of_compared: bool,
    /// Whether the view is drawn with both scans it compares, the line between them: only then
    /// is the right of the line the scan compared, for the value under the pointer and for
    /// measuring. While the scan compared is read, or cannot be shown, all of it is the scan
    /// shown.
    both: bool,
}

impl Pane<'_> {
    /// What the view compares, while it is drawn with both scans.
    fn wiped(&self) -> Option<&crate::compare::Comparing> {
        self.state.comparing(self.at).filter(|_| self.both)
    }

    /// The series this viewport shows and the study it belongs to.
    fn series(&self) -> Option<(&SeriesInfo, &StudyInfo)> {
        let id = self.state.viewports.get(self.at)?.series.as_ref()?;
        let index = self.state.index.as_ref()?;
        let study = index
            .studies
            .iter()
            .find(|study| study.series.iter().any(|s| s.id == *id))?;
        Some((study.series.iter().find(|series| series.id == *id)?, study))
    }
}

/// Draw the viewports of the current layout into `area`, and turn what the mouse does over
/// each into actions: what it asks of the viewport, and what it measures on the slice the
/// active one shows. `held` is what each viewport keeps between frames: what is on the
/// graphics device, and what is being drawn on its slice. With no `area`, the arrangement
/// shown has no viewports: nothing is drawn, and what was being drawn on a slice is given up,
/// not kept for when the slices are shown again. Gives what the menu of a slice asks of the
/// window.
pub fn show(
    ui: &mut Ui,
    area: Option<Rect>,
    state: &AppState,
    slices: &Slices<'_>,
    (gpus, drafts): (&mut [Gpu], &mut Drafts),
    render: Option<&RenderState>,
    actions: &mut Vec<Action>,
) -> Vec<Request> {
    let Some(area) = area else {
        drafts.give_up();
        return Vec::new();
    };
    dropped::follow_pointer(ui);
    let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
    drafts.keep_up(state, cancel);
    let mut asked = Vec::new();
    for (at, cell) in grid(area, state.layout).into_iter().enumerate() {
        let Some(viewport) = state.viewports.get(at) else {
            continue;
        };
        let response = ui.interact(
            cell,
            ui.id().with(("viewport", at)),
            Sense::click_and_drag(),
        );
        // With a measuring tool in hand and the keyboard on the viewport, the arrows and Enter
        // are the point's: they are taken here, before the keys of the actions look.
        let keyed = by_keys::take(ui, &response, state, at);
        ui.painter().rect_filled(cell, 0, Color32::BLACK);
        let mut pane = pane(state, at, cell);
        let mut gpu = gpus.get_mut(at);
        let drawn = match (gpu.as_deref_mut(), render) {
            (Some(gpu), Some(render)) => slice(ui, &pane, slices, gpu, render),
            _ => false,
        };
        let both = drawn && gpu.as_deref().is_some_and(|gpu| gpu.from_card);
        let both = both && slices.compared.is_some();
        pane.both = both;
        if drawn {
            if both {
                wipe::draw_line(ui, &pane);
            }
            let value = wipe::value_under(&mut pane, slices.value, response.hover_pos());
            let bar = gpu.as_deref().map(|gpu| gpu.plane.bar()).zip(render);
            let taken = annotate::overlays(ui, &pane, value, bar);
            let held = (&mut *drafts, slices.read);
            actions.extend(tools::measure(ui, &pane, &response, held, (&taken, &keyed)));
        }
        written_over(ui, &pane, drawn);
        // With the keyboard on a viewport the arrows are Volsa's, to step through its slices.
        by_keys::keep(ui.ctx(), &response, drafts, at);
        by_keys::announce(&response, state, at, drafts, &keyed);
        if response.has_focus() {
            focus_ring(ui, cell);
        }
        actions.extend(wipe::line(ui, &pane, &response, both));
        let mut unused = 0.0;
        let part_notch = gpu.map_or(&mut unused, |gpu| &mut gpu.part_notch);
        actions.extend(dropped::take(ui, &response, cell, at));
        let input = mouse::gather(ui, &response, cell, viewport.wl.width, part_notch);
        let input = mouse::for_tool(input, state.tool);
        actions.extend(overlay::input_to_actions(at, &input));
        menu::offer(&response, state, actions, &mut asked);
    }
    asked
}

/// Viewport `at` of `state` being drawn in `cell` this frame, with the view its slice is drawn
/// with: the person's own, mirrored if the convention asks.
fn pane(state: &AppState, at: usize, cell: Rect) -> Pane<'_> {
    let viewport = state.viewports.get(at);
    let shown = viewport.and_then(|viewport| state.series(viewport.series.as_ref()?));
    let placement = shown.and_then(|series| series.info.voxel_to_patient.as_ref());
    let view = viewport.map_or_else(ViewTransform::fit, |viewport| viewport.view);
    Pane {
        state,
        at,
        cell,
        shown: overlay::display_view(placement, &view, state.radiological),
        of_compared: false,
        both: false,
    }
}

/// Mark the viewport that has the keyboard, inside its edge, in the colour of what is selected.
fn focus_ring(ui: &Ui, cell: Rect) {
    let line = Stroke::new(2.0, ui.visuals().selection.stroke.color);
    let inside = cell.shrink(ACTIVE_BORDER + 1.0);
    ui.painter()
        .rect_stroke(inside, 0, line, StrokeKind::Inside);
}

/// Write over a viewport why it has no picture, if it has none, and mark it if it is the
/// active one.
fn written_over(ui: &Ui, pane: &Pane<'_>, drawn: bool) {
    if let Some(text) = message(pane.state, pane.at, drawn) {
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.painter().text(
            pane.cell.center(),
            Align2::CENTER_CENTER,
            text,
            font,
            theme::QUIET_TEXT,
        );
    }
    if pane.at == pane.state.active {
        let line = Stroke::new(ACTIVE_BORDER, theme::ACCENT);
        ui.painter()
            .rect_stroke(pane.cell, 0, line, StrokeKind::Inside);
    }
}

#[cfg(test)]
mod by_hand_drag_tests;
#[cfg(test)]
mod by_hand_tests;
#[cfg(test)]
mod by_keys_tests;
#[cfg(test)]
mod by_keys_window_tests;
#[cfg(test)]
mod dropped_tests;
#[cfg(test)]
mod in_hand_tests;
#[cfg(test)]
mod labels_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod picture_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tools_tests;
#[cfg(test)]
mod wipe_measure_tests;
#[cfg(test)]
mod wipe_tests;
