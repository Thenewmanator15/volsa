//! The axial, coronal and sagittal panels: the scene's volume in three planes through one
//! position, each lettered, captioned and crossed by the other two.

use egui::{Align2, Color32, Rect, Sense, Ui};
use std::sync::Arc;

use egui_wgpu::RenderState;
use volsa_core::{HeldVolume, WindowLevel};
use volsa_labels::LabelSet;
use volsa_render::{LabelsOnDevice, Overlay, PlaneView, SmoothedTexture, VolumePipeline};
use volsa_volume::{Plane, PlaneKind, ellipse_stats};

use super::pen::{self, Pen};
use super::scene::status_text;
use super::theme;
use crate::action::Action;
use crate::annotations::{Shape, Tool};
use crate::planes::plane;
use crate::state::{AppState, Notice, NoticeKind};

mod curve;
mod gpu;
mod legend;
mod mouse;
mod overlay;
mod parts;
mod shapes;
mod tools;
mod written;

use written::written_over;

pub use curve::Smoothing;
pub(super) use gpu::PlaneGpu;
pub use mouse::{PlaneInput, plane_input_to_actions};
pub use overlay::{
    Room, crosshair, crossing, interpolated_note, panel_note, plane_caption, plane_colour,
    plane_letters,
};
pub use shapes::{Drawn, Mark, beside, drawn_through, paint_all, shown_on};
pub use tools::{Draft, Pointer, drafted, preview};

/// How thick the lines of the cross and the bar along the top of a panel are, in points.
const LINE: f32 = 1.0;
const BAR: f32 = 2.0;
/// The room the cross leaves at the edges of a panel: for the letters at the sides and the
/// top, and for the scale bar and two lines of small type at the bottom.
const ROOM: Room = Room {
    sides: 26.0,
    top: 26.0,
    bottom: 48.0,
};
/// How much of a panel's width a note at its bottom left may take, leaving the corner beside
/// it to the scale bar.
const NOTE_SHARE: f32 = 0.62;

/// What the plane panels keep between frames.
pub struct PlanesView {
    /// One for each plane, in the order of [`PlaneKind::ALL`]; none with no graphics device.
    gpus: Option<[gpu::PlaneGpu; 3]>,
    /// Part of a wheel notch scrolled on a touchpad over each panel and not yet acted on.
    part_notch: [f32; 3],
    /// The annotation being drawn, if one has been begun.
    drawing: tools::Drawing,
    /// The curve the planes are drawn from when they are drawn smooth, on the graphics
    /// device, with the volume it runs through.
    curve: Option<(Arc<HeldVolume>, SmoothedTexture)>,
    /// The volume the graphics device had no room to work the curve out for: a worker
    /// was asked instead, and the device is not asked again for the same volume.
    refused: Option<Arc<HeldVolume>>,
}

impl PlanesView {
    /// Panels with nothing drawn yet.
    pub fn new(render: Option<&RenderState>) -> Self {
        Self {
            gpus: render.map(|render| PlaneKind::ALL.map(|_| gpu::PlaneGpu::new(render))),
            part_notch: [0.0; 3],
            drawing: tools::Drawing::default(),
            curve: None,
            refused: None,
        }
    }

    /// Draw these labels over every panel in this way, or none with `None`.
    pub fn label(&mut self, with: Option<&LabelsOnDevice>, overlay: Overlay) {
        for gpu in self.gpus.iter().flatten() {
            gpu.labels(with, overlay);
        }
    }
}

/// What is said when the graphics device has no room for the curve the planes would be drawn
/// smooth from.
pub fn no_room_to_smooth() -> Notice {
    let text = "The graphics device has no room to smooth the planes: they are drawn as before.";
    Notice {
        kind: NoticeKind::Warning,
        text: text.to_owned(),
        details: Vec::new(),
        key: Some("smoothing"),
    }
}

/// What the panels are drawn from: the scene's volume on the graphics device, with the
/// window's device; the same volume on the processor, for measuring and the value under the
/// pointer; and the labels read, for telling which part lies under the pointer.
pub type Sources<'a> = (
    Option<(&'a VolumePipeline, &'a RenderState)>,
    Option<Scan<'a>>,
    Option<&'a LabelSet>,
);

/// How one voxel of the scene's volume, by its column, row and slice, is read for the window's
/// thread: from memory, or, where it is on disk, as a worker has read it
/// ([`crate::worker::Workers::value_of`]).
pub type VoxelValue<'a> = dyn Fn([u32; 3]) -> Option<f32> + 'a;

/// The scene's volume on the processor, and how the value under the pointer is read of it.
#[derive(Clone, Copy)]
pub struct Scan<'a> {
    /// The volume, for what is measured on a plane.
    pub volume: &'a HeldVolume,
    /// How one of its voxels is read, never from disk on the window's thread.
    pub value: &'a VoxelValue<'a>,
}

/// Draw the three planes into `cells`, in the order of [`PlaneKind::ALL`], and turn what the
/// mouse does over each into actions: moving the position and the panel, or drawing with the
/// tool in hand.
pub fn show(
    ui: &mut Ui,
    cells: [Rect; 3],
    state: &AppState,
    (on_device, scan, labels): Sources<'_>,
    view: &mut PlanesView,
    actions: &mut Vec<Action>,
) {
    let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
    let series = state.scene.series.as_ref();
    view.drawing.keep_up(state.tool, series, cancel);
    let gpus = view.gpus.as_ref().map(<[gpu::PlaneGpu; 3]>::each_ref);
    let [first, second, third] = gpus.map_or([None; 3], |gpus| gpus.map(Some));
    let [a, b, c] = &mut view.part_notch;
    let panels = [(first, a), (second, b), (third, c)];
    for ((kind, cell), (gpu, part_notch)) in PlaneKind::ALL.into_iter().zip(cells).zip(panels) {
        let on_device = gpu.zip(on_device);
        let shown = panel(ui, (kind, cell), state, on_device, &view.drawing);
        if let Some((response, shown)) = shown {
            let input = mouse::gather(ui, &response, cell, &shown, part_notch);
            let volume = scan.map(|scan| scan.volume);
            let drawn = handled(
                state,
                kind,
                &input,
                (&shown.plane, volume),
                &mut view.drawing,
            );
            actions.extend(drawn);
            write_value(ui, cell, overlay::value_under(state, scan, input.hover_at));
            // The press that moves the position also selects the part pressed on.
            actions.extend(parts::selected_by(state, labels, &input));
            if let Some(name) = parts::named_under(state, labels, &input) {
                response.on_hover_text_at_pointer(name);
            }
        }
    }
}

/// Write the value under the pointer in the top right corner of a panel, which nothing else
/// of the panel's writing takes.
fn write_value(ui: &Ui, cell: Rect, line: Option<String>) {
    let Some(line) = line else {
        return;
    };
    let pen = Pen::over(ui, cell);
    let inside = cell.shrink(pen::INSET);
    let room = inside.width() / 2.0 - pen::LETTER_ROOM;
    pen.write_lines(inside.right_top(), Align2::RIGHT_TOP, &[line], room);
}

/// What a panel is drawn with on the graphics device: its own pipeline, and the scene's
/// volume with the window's device.
type OnDevice<'a> = (&'a gpu::PlaneGpu, (&'a VolumePipeline, &'a RenderState));

/// Draw one plane's panel. Gives what the mouse does over it and what it shows, when it has
/// a plane to show.
fn panel(
    ui: &mut Ui,
    (kind, cell): (PlaneKind, Rect),
    state: &AppState,
    on_device: Option<OnDevice<'_>>,
    drawing: &tools::Drawing,
) -> Option<(egui::Response, PlaneView)> {
    let response = ui.interact(cell, ui.id().with(("plane", kind)), Sense::click_and_drag());
    response.widget_info(|| overlay::widget(state, kind));
    ui.painter().rect_filled(cell, 0, Color32::BLACK);
    let size = [cell.width(), cell.height()];
    let shown = plane(state, kind)
        .zip(state.scene.corners)
        .map(|(plane, corners)| {
            let panel = state.planes.panel(kind);
            PlaneView::showing(plane, &corners, size, panel.zoom, panel.offset_mm)
        });
    let drawn = shown.as_ref().zip(on_device).is_some_and(|(view, device)| {
        let (gpu, (volume, render)) = device;
        let through = (window(state), state.colour_of_scene());
        gpu.draw(ui, cell, render, volume, view, through)
    });
    let smooth = on_device.is_some_and(|(gpu, _)| gpu.is_smooth());
    match &shown {
        Some(view) if drawn => {
            let legend = legend::show(ui, cell, state, on_device);
            written_over(ui, cell, state, (kind, view, smooth), (drawing, legend));
        }
        _ => {
            let none = || super::scene::CANNOT_DRAW.to_owned();
            let why = status_text(&state.scene).unwrap_or_else(none);
            let font = egui::TextStyle::Body.resolve(ui.style());
            let middle = Align2::CENTER_CENTER;
            ui.painter()
                .text(cell.center(), middle, why, font, theme::QUIET_TEXT);
        }
    }
    let top = Rect::from_min_max(cell.min, egui::pos2(cell.right(), cell.top() + BAR));
    ui.painter().rect_filled(top, 0, plane_colour(kind));
    shown.map(|shown| (response, shown))
}

/// The window the planes are shown through: the active viewport's.
fn window(state: &AppState) -> WindowLevel {
    let active = state.viewports.get(state.active);
    active.map_or(WindowLevel::new(0.5, 1.0), |shown| shown.wl)
}

/// Turn what the mouse did over a panel into actions. With the navigating tool the main
/// button moves the position; with any other it draws, and a finished annotation is added,
/// a region with what the scan holds inside it.
fn handled(
    state: &AppState,
    kind: PlaneKind,
    input: &PlaneInput,
    (plane, scan): (&Plane, Option<&HeldVolume>),
    drawing: &mut tools::Drawing,
) -> Vec<Action> {
    let navigating = state.tool == Tool::Navigate;
    let made = if navigating {
        None
    } else {
        drawing.step(kind, input, plane)
    };
    let input = PlaneInput {
        window_width: window(state).width,
        held_at: input.held_at.filter(|_| navigating),
        // With a measuring tool in hand a double-click finishes what is being drawn: it must
        // not also fit the panel.
        double_clicked: input.double_clicked && navigating,
        ..input.clone()
    };
    let mut actions = plane_input_to_actions(kind, state.active, &input);
    actions.extend(made.map(|shape| Action::AnnotationAdd(measured_on(shape, plane, scan))));
    actions
}

/// A region with what the scan holds inside it worked out, if there is a scan to read; any
/// other annotation as it is.
fn measured_on(shape: Shape, plane: &Plane, scan: Option<&HeldVolume>) -> Shape {
    match shape {
        Shape::Region {
            centre,
            across,
            down,
            radii_mm,
            stats: None,
        } => {
            let [x, y, z] = centre;
            let (on_plane, _) = plane.of(volsa_core::Point::new(x, y, z));
            let stats = scan.and_then(|scan| ellipse_stats(scan, plane, on_plane, radii_mm));
            Shape::Region {
                centre,
                across,
                down,
                radii_mm,
                stats,
            }
        }
        other => other,
    }
}

/// What the planes are drawn from: the scene's volume on the card, with the window's device;
/// the same volume on the processor; and the labels read.
type HeldSources<'a> = (
    Option<(&'a VolumePipeline, &'a RenderState)>,
    Option<&'a Arc<HeldVolume>>,
    Option<&'a LabelSet>,
);

/// Draw the three planes into `cells`, from the scene's volume on the card and on the processor
/// and the labels read. The value under the pointer is read as on a slice, never from disk on
/// this thread.
pub fn show_held(
    ui: &mut egui::Ui,
    cells: [egui::Rect; 3],
    (session, view): (&crate::session::Session, &mut PlanesView),
    (on_device, volume, labels): HeldSources<'_>,
    actions: &mut Vec<Action>,
) {
    let workers = session.workers();
    let read = |at| volume.and_then(|volume| workers.value_of(volume, at));
    let scan = volume.map(|volume| Scan {
        volume,
        value: &read,
    });
    let state = session.state();
    show(ui, cells, state, (on_device, scan, labels), view, actions);
}

#[cfg(test)]
mod away_tests;
#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod shapes_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tools_tests;
