//! The 3D viewport: the volume of the active viewport's series, turned with the mouse, with
//! a letter at each edge, a scale bar, and what the picture cannot show said beneath it.

use std::sync::Arc;
use std::time::Instant;

use egui::{Align2, Color32, Rect, Sense, Ui, pos2};
use egui_wgpu::RenderState;
use volsa_core::{HeldVolume, Patient, Point, SeriesId, Volume};
use volsa_labels::LabelSet;
use volsa_render::{CardRoom, LabelsOnDevice, RenderError, SceneParams, VolumePipeline};

use super::pen::{self, Pen};
use super::{overlay, theme};
use crate::action::Action;
use crate::annotations::Tool;
use crate::labels::name_of;
use crate::scene::SceneStatus;
use crate::state::AppState;
use crate::surface::{Click, SurfaceAction};

mod captions;
pub mod export;
mod gpu;
mod handles;
mod input;
mod pace;
mod parts;
mod picture;
mod tools;
pub mod views;

pub use captions::{
    captions, edge_letters, quality, scene_params, status_text, until_full_quality,
};
pub use input::{SceneInput, scene_input_to_actions};

/// What to say when the volume is ready and this computer cannot draw it.
pub(super) const CANNOT_DRAW: &str =
    "The 3D view cannot be drawn on this computer's graphics device.";
/// What to say while the volume is handed to the graphics device, a little each frame.
pub(crate) const UPLOADING: &str = "Putting the 3D view on the graphics device";

/// What the 3D viewport keeps between frames.
pub struct SceneView {
    /// Empty when the window has no graphics device to draw a volume with.
    gpu: Option<gpu::SceneGpu>,
    /// What the picture was last drawn from, at full quality, and when that last changed:
    /// the picture is drawn coarsely until it has been still for a moment.
    shown: Option<SceneParams>,
    changed: Instant,
    /// Part of a wheel notch scrolled on a touchpad and not yet acted on.
    part_notch: f32,
    /// What has been dragged on a handle short of a whole step.
    carried: handles::Carried,
    /// What the device is to hold of the scene's volume, and how often it was halved to
    /// fit, until the handing over begins.
    card: Option<(Arc<HeldVolume>, u32)>,
    /// What the device can hold of a volume, and how.
    room: CardRoom,
    /// A preview of the series being built, and the series the one on the device is of.
    preview: Option<(SeriesId, Volume)>,
    preview_of: Option<SeriesId>,
    /// The first end of a ruler being clicked in the scene, once it has been placed.
    ruler_from: Option<Point<Patient>>,
    /// The newest click in the scene whose answer from a worker has been acted on.
    answered: u64,
}

impl SceneView {
    /// A viewport with nothing drawn yet.
    pub fn new(render: Option<&RenderState>) -> Self {
        Self {
            gpu: render.map(gpu::SceneGpu::new),
            shown: None,
            changed: Instant::now(),
            part_notch: 0.0,
            carried: handles::Carried::default(),
            card: None,
            room: render.map(crate::card::room_on).unwrap_or_default(),
            preview: None,
            preview_of: None,
            ruler_from: None,
            answered: 0,
        }
    }

    /// Whether this volume has still to be put on the graphics device.
    pub fn needs(&self, volume: &Arc<HeldVolume>) -> bool {
        self.gpu.as_ref().is_some_and(|gpu| !gpu.holds(volume))
    }

    /// Give the viewport what the device is to hold of its volume, handed over a slab a frame.
    pub fn offer(&mut self, card: Option<(Arc<HeldVolume>, u32)>) {
        if card.is_some() {
            self.card = card;
        }
    }

    /// Give the viewport a preview of its series, to draw until the volume is on the device.
    pub fn offer_preview(&mut self, preview: Option<(SeriesId, Volume)>) {
        if preview.is_some() {
            self.preview = preview;
        }
    }

    /// Whether a volume is on its way to the graphics device.
    pub fn is_uploading(&self) -> bool {
        self.gpu.as_ref().is_some_and(gpu::SceneGpu::is_uploading)
    }

    /// What the window's graphics device can hold of a volume, and how.
    pub fn card_room(&self) -> CardRoom {
        self.room
    }

    /// Go on handing the scene's volume to the graphics device, a slab a frame, as drawing
    /// the scene does, while no 3D view is drawn: in the slices alone that Volsa opens on, and
    /// with a document in the middle of the window. The planes draw from what the device holds,
    /// and saving a picture of the scene needs it there too. With no volume, a hand-over of
    /// another series is given up. Gives how many times it had to be halved, once the whole of
    /// it is there.
    pub fn keep_on_card(
        &mut self,
        render: Option<&RenderState>,
        volume: Option<&Arc<HeldVolume>>,
        ctx: &egui::Context,
    ) -> Option<u32> {
        let (gpu, render) = (self.gpu.as_mut()?, render?);
        let Some(volume) = volume else {
            gpu.give_up_upload();
            self.card = None;
            return None;
        };
        let card = (self.card.take(), self.room);
        crate::stopwatch::handing(|| gpu.hold(render, volume, card, ctx))
    }

    /// Whether what the device is to hold of a volume waits for the handing over to begin.
    #[cfg(test)]
    pub fn has_waiting(&self) -> bool {
        self.card.is_some()
    }

    /// Whether a picture of a volume has been drawn, so there is something to see.
    pub fn has_picture(&self) -> bool {
        self.gpu.as_ref().is_some_and(gpu::SceneGpu::has_picture)
    }

    /// The pipeline that holds the scene's volume on the graphics device, for what else
    /// draws from the same volume.
    pub fn volume_pipeline(&self) -> Option<&VolumePipeline> {
        self.gpu.as_ref().map(gpu::SceneGpu::volume_pipeline)
    }

    /// Draw the Parts look from these labels, or have none to draw it from. `stamp` moves
    /// on whenever the labels, or how their parts look, change.
    pub fn label(
        &mut self,
        render: Option<&RenderState>,
        with: Option<&LabelsOnDevice>,
        stamp: u64,
    ) {
        if let Some((gpu, render)) = self.gpu.as_mut().zip(render) {
            gpu.label(render, with, stamp);
        }
    }

    /// Draw the scene into a picture for saving: `pixels` wide and high, laid out as at
    /// `viewport`. `None` when there is no graphics device to draw with.
    pub fn snapshot(
        &mut self,
        render: Option<&RenderState>,
        params: &SceneParams,
        viewport: [f32; 2],
        pixels: [u32; 2],
    ) -> Option<Result<Vec<u8>, RenderError>> {
        let (gpu, render) = (self.gpu.as_mut()?, render?);
        Some(gpu.snapshot(render, params, viewport, pixels))
    }
}

/// Draw the scene into `area` and turn what the mouse does over it into actions. `volume` is
/// the volume built for the scene's series, if it is ready, and `labels` the labels read.
pub fn show(
    ui: &mut Ui,
    area: Rect,
    state: &AppState,
    (volume, labels): (Option<&Arc<HeldVolume>>, Option<&LabelSet>),
    view: &mut SceneView,
    render: Option<&RenderState>,
    actions: &mut Vec<Action>,
) {
    let response = ui.interact(area, ui.id().with("scene"), Sense::click_and_drag());
    response.widget_info(|| captions::widget(state));
    ui.painter().rect_filled(area, 0, Color32::BLACK);
    let size = [area.width(), area.height()];
    let was = state.scene.viewport;
    // Told when it changes by half a point or more, not every frame.
    if size
        .iter()
        .zip(was)
        .any(|(now, was)| (now - was).abs() >= 0.5)
    {
        actions.push(Action::SceneResized { viewport: size });
    }
    let picture = view.picture(ui, area, state, volume, render, actions);
    let mut taken = Vec::new();
    if let Some(picture) = picture {
        let whole_picture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter()
            .image(picture, area, whole_picture, Color32::WHITE);
        taken = written_over(ui, area, state, view.said_of_the_device());
    } else {
        let ready = state.scene.status == SceneStatus::Ready;
        let uploading = view.said_of_the_device().map(str::to_owned);
        let text = status_text(&state.scene)
            .or(uploading)
            .or_else(|| ready.then(|| CANNOT_DRAW.to_owned()));
        let font = egui::TextStyle::Body.resolve(ui.style());
        let middle = Align2::CENTER_CENTER;
        let text = text.unwrap_or_default();
        ui.painter()
            .text(area.center(), middle, text, font, theme::QUIET_TEXT);
    }
    if state.scene.status == SceneStatus::Ready {
        // Drawn after the scene itself, so a press on a handle takes hold of the handle.
        handles::show(ui, area, state, &mut view.carried, actions);
        tools::draw(ui, area, state, view.ruler_from, &taken);
    }
    let sources = (volume, labels);
    let twice = pointed(
        state,
        sources,
        &response,
        area,
        (&mut view.ruler_from, &mut view.answered),
        actions,
    );
    let window_width = state
        .viewports
        .get(state.active)
        .map_or(1.0, |shown| shown.wl.width);
    let input = input::gather(ui, &response, area, twice, &mut view.part_notch);
    let input = SceneInput {
        window_width,
        ..input
    };
    actions.extend(scene_input_to_actions(state.active, &input));
}

/// Act on a click in the scene and on the pointer resting there. What a click on something
/// drawn does depends on the tool in hand. In the Parts look what is pointed at is a solid,
/// which the click also selects and the resting pointer is told the name of: it is found here
/// and now, in the labels. In the others it is a surface of the scan, which a worker finds:
/// the click is asked of it, and what it answered since the last frame is acted on (see
/// [`answered`]). Gives the point a double-click landed on a solid while navigating, which is
/// put in the middle as well.
fn pointed(
    state: &AppState,
    (volume, labels): (Option<&Arc<HeldVolume>>, Option<&LabelSet>),
    response: &egui::Response,
    area: Rect,
    (ruler_from, taken): (&mut Option<Point<Patient>>, &mut u64),
    actions: &mut Vec<Action>,
) -> Option<Point<Patient>> {
    let size = [area.width(), area.height()];
    let seen = |at: egui::Pos2| {
        let at = at - area.min;
        parts::part_seen(state, labels?, size, [at.x, at.y])
    };
    if state.tool != Tool::Ruler {
        *ruler_from = None;
    }
    let navigating = state.tool == Tool::Navigate && response.double_clicked();
    let mut pointed_at = None;
    if response.clicked() {
        let at = response.interact_pointer_pos();
        // The line of sight through the scan is followed by a worker, never here: the volume
        // may be on disk, and the line is as long as the scan is deep.
        let of_the_scan = at.filter(|_| !parts::drawn(state) && volume.is_some());
        let click = of_the_scan.and_then(|at| {
            let at = at - area.min;
            Some(Click {
                scene: scene_params(state, 1.0)?,
                viewport: size,
                at: [at.x, at.y],
                twice: navigating,
            })
        });
        if let Some(click) = click {
            actions.push(Action::Surface(SurfaceAction::Ask(Box::new(click))));
        } else {
            let part = at.and_then(seen);
            pointed_at = part.map(|(_, point)| point);
            let (begun, asked) = tools::clicked(state.tool, *ruler_from, pointed_at);
            *ruler_from = begun;
            actions.extend(asked);
            // The click that moves the position also selects the part clicked.
            actions.extend(parts::selected_by(state, part.map(|(part, _)| part)));
        }
    }
    answered(state, (ruler_from, taken), actions);
    let rests = response.hover_pos().filter(|_| !response.dragged());
    let named = rests.and_then(seen);
    if let Some(part) = named.and_then(|(part, _)| state.labels.parts.get(part)) {
        response.clone().on_hover_text_at_pointer(name_of(part));
    }
    pointed_at.filter(|_| navigating)
}

/// Act on what the workers have found under the clicks on the scan since the last frame, in
/// the order of the clicks, as if each had just been made: the tool in hand places its point,
/// and the second click of a double-click puts it in the middle. `taken` is the newest click
/// acted on, so that none is acted on twice; the state is told to let them go.
fn answered(
    state: &AppState,
    (ruler_from, taken): (&mut Option<Point<Patient>>, &mut u64),
    actions: &mut Vec<Action>,
) {
    for found in crate::surface::answers(state, *taken) {
        let (begun, asked) = tools::clicked(found.tool, *ruler_from, found.surface);
        *ruler_from = begun;
        actions.extend(asked);
        let centred = found.surface.filter(|_| found.twice);
        actions.extend(centred.map(Action::SceneCentre));
    }
    let newest = state.surfaces.found.iter().map(|found| found.number).max();
    if let Some(newest) = newest.filter(|newest| *newest > *taken) {
        *taken = newest;
        actions.push(Action::Surface(SurfaceAction::Taken(newest)));
    }
}

/// Write over the picture: a letter at each edge, a scale bar, and beneath them what the
/// picture cannot show. Says where the scale bar and the words stand, for measurements to be
/// written clear of them. `device` is what is said of the volume on its way to the device.
fn written_over(ui: &Ui, area: Rect, state: &AppState, device: Option<&str>) -> Vec<Rect> {
    let scene = &state.scene;
    let pen = Pen::over(ui, area);
    let inside = area.shrink(pen::INSET);
    let mut taken = pen::letters(&pen, inside, &edge_letters(&scene.camera)).to_vec();
    let mm_per_point = narrowed(scene.camera.mm_per_px);
    if let Some((length, label)) = overlay::scale_bar(mm_per_point, area.width() * pen::BAR_SHARE) {
        taken.push(pen::bar(&pen, inside, length, &label));
    }
    let spacing = scene.series.as_ref().and_then(|id| state.series(id));
    let spacing = spacing.map_or([1.0; 3], |series| series.info.spacing_mm);
    // At the top left, which nothing else uses, kept clear of the letter at the top.
    // The solids are not the scan: what is said of the scan's picture does not apply.
    let mut said = if parts::drawn(state) {
        vec![captions::solids(state)]
    } else {
        captions(spacing, scene.halved)
    };
    said.splice(0..0, captions::preview_text(scene));
    said.splice(0..0, device.map(str::to_owned));
    // A map shown in place of the scan says so first.
    let map = crate::susceptibility::in_the_scene(state);
    said.splice(0..0, map.then(|| crate::susceptibility::NOTE.to_owned()));
    said.extend(tools::said(state).into_iter().map(str::to_owned));
    let said = said.join("\n");
    let (down, room) = captions::caption_room(inside.width());
    let words = pen.write_wrapped(inside.left_top() + egui::vec2(0.0, down), &said, room);
    taken.extend((!said.is_empty()).then_some(words));
    taken
}

/// The size in pixels of a picture laid out at `viewport` on a screen with this many pixels
/// to the point.
pub fn pixels(viewport: [f32; 2], pixels_per_point: f32) -> [u32; 2] {
    viewport.map(|side| whole(side * pixels_per_point))
}

/// A length on the screen as a whole number of pixels, at least one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held between 1 and the largest picture first"
)]
fn whole(length: f32) -> u32 {
    length.round().clamp(1.0, 16_384.0) as u32
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "millimetres to a pixel is a small number"
)]
fn narrowed(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod click_tests;
#[cfg(test)]
mod refused_tests;
#[cfg(test)]
mod tests;
