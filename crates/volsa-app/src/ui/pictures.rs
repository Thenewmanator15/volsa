//! The middle of the window: the strip that arranges the pictures, and beneath it the 3D
//! scene, the plane views and the 2D viewports, as many of them as the arrangement shows, each
//! in the part of it the layout gives them.

use std::sync::Arc;

use egui_wgpu::RenderState;
use volsa_core::HeldVolume;
use volsa_labels::LabelSet;
use volsa_render::{UPLOAD_BYTES_A_FRAME, VolumePipeline};

use super::{
    VolsaApp, compared, document, labels, layout, planes, scene, strip, theme, viewport, welcome,
};
use crate::action::Action;
use crate::measuring::SliceValues;
use crate::session::Session;
use crate::state::AppState;

impl VolsaApp {
    /// Show the document that is open, if one is, in place of the strip and the pictures, and
    /// give up the slices' room on the graphics device. Whether there was one.
    fn show_document(
        &mut self,
        ui: &mut egui::Ui,
        whole: egui::Rect,
        render: Option<&RenderState>,
        actions: &mut Vec<Action>,
    ) -> bool {
        let state = self.session.state();
        let Some(open) = &state.document else {
            return false;
        };
        let asked = document::show(ui, whole, state, open, &mut self.document_view, actions);
        self.give_up_the_slices(ui, whole, render, actions);
        for request in asked {
            self.ask(ui.ctx(), request);
        }
        true
    }

    /// Say how to begin, with the ways to open something, in place of the pictures while
    /// nothing is open. Whether it did.
    fn show_how_to_begin(
        &mut self,
        ui: &mut egui::Ui,
        whole: egui::Rect,
        actions: &mut Vec<Action>,
    ) -> bool {
        let state = self.session.state();
        if !welcome::is_empty(state) {
            return false;
        }
        let asked = welcome::show(ui, whole, state, actions);
        ui.allocate_rect(whole, egui::Sense::hover());
        for request in asked {
            self.ask(ui.ctx(), request);
        }
        true
    }

    /// Draw the strip and, beneath it, the pictures of the arrangement shown in what is left of
    /// the window. The 3D scene is drawn only when the arrangement has it; without it, its
    /// volume is put on the graphics card all the same. The volume becomes ready either way, as
    /// the worker that builds it says so, and measuring needs no picture of it.
    pub(super) fn pictures(
        &mut self,
        ui: &mut egui::Ui,
        render: Option<&RenderState>,
        actions: &mut Vec<Action>,
    ) {
        let whole = ui.available_rect_before_wrap();
        // Before anything is drawn, whatever stands in the middle of the window.
        let views = (&mut self.scene, &mut self.planes);
        let volume = settle_volume(&self.session, views, (render, ui.ctx()), actions);
        if self.show_document(ui, whole, render, actions)
            || self.show_how_to_begin(ui, whole, actions)
        {
            return;
        }
        theme::on_the_pictures_ground(ui);
        let state = self.session.state();
        let (along, rest) = layout::strip_and_pictures(whole);
        let asked = strip::show(ui, along, state, actions);
        // A scan with no 3D view has its slices alone: they are all there is.
        let areas = layout::areas(state.pictures.given(&state.scene.status), rest);
        let on_card = (&mut self.held, &mut self.compared);
        let views = (&mut self.scene, &mut self.planes);
        let volume_now = (volume.as_ref(), render);
        let set = keep_on_the_card(on_card, views, &self.session, volume_now, ui.ctx(), actions);
        let volume = volume.as_ref();
        let sources = (volume, set.as_deref());
        scene_or_card(
            ui,
            areas.scene,
            state,
            sources,
            &mut self.scene,
            render,
            actions,
        );
        let views = (&self.scene, &mut self.planes);
        Self::smooth_planes(&self.session, views, render, volume, actions);
        if let Some(cells) = areas.planes {
            // After the scene, which is what puts the volume on the graphics device.
            let held = self.scene.volume_pipeline();
            let sources = (held.zip(render), volume, set.as_deref());
            show_planes(
                ui,
                cells,
                (&self.session, &mut self.planes),
                sources,
                actions,
            );
        }
        let on_card = (
            (self.held.on_device(), self.compared.on_card()),
            whole_on_card(&self.scene, volume),
        );
        let held = (&mut self.gpus[..], &mut self.drafts);
        let of_a_slice = slices(
            ui,
            areas.slices,
            (&self.session, held, on_card),
            render,
            actions,
        );
        ui.allocate_rect(whole, egui::Sense::hover());
        for request in asked.into_iter().chain(of_a_slice) {
            self.ask(ui.ctx(), request);
        }
    }

    /// With a document open in the place of the pictures, the 2D viewports are out of sight:
    /// what was half drawn on them is given up, and `whole` is taken up.
    fn give_up_the_slices(
        &mut self,
        ui: &mut egui::Ui,
        whole: egui::Rect,
        render: Option<&RenderState>,
        actions: &mut Vec<Action>,
    ) {
        let held = (&mut self.gpus[..], &mut self.drafts);
        let _ = slices(
            ui,
            None,
            (&self.session, held, ((None, None), None)),
            render,
            actions,
        );
        ui.allocate_rect(whole, egui::Sense::hover());
    }

    /// Offer the scene what the graphics device is to hold of its series: the volume if it has
    /// still to go there, or a preview of it while it builds. Gives the volume, if built.
    fn offer_to_the_scene(
        session: &Session,
        scene: &mut scene::SceneView,
    ) -> Option<Arc<HeldVolume>> {
        let state = session.state();
        let shown = state.scene.series.as_ref();
        let volume = shown.and_then(|series| session.volume(series));
        let waiting = volume.as_ref().is_some_and(|volume| scene.needs(volume));
        let ready = shown.filter(|_| waiting);
        scene.offer(ready.and_then(|series| session.for_card(series)));
        // What the device turned down a worker makes a smaller copy of, never this thread.
        let refused = volume
            .as_ref()
            .and_then(|volume| Some((volume, scene.refused(volume)?)));
        if let Some((series, (volume, halved))) = shown.zip(refused) {
            session.workers().smaller_for_card(series, volume, halved);
        }
        let previewed = shown.filter(|_| state.scene.preview);
        let preview =
            previewed.and_then(|series| Some((series.clone(), session.take_preview(series)?)));
        scene.offer_preview(preview);
        volume
    }

    /// Have the planes drawn smooth, from the curve through the scene's volume, while that
    /// is wanted; in sight or not, a curve that is no longer wanted is given up at once.
    /// Where the graphics device makes the curve itself it does so from the volume it
    /// holds, as soon as the scene has put it there; otherwise a worker's is taken up.
    fn smooth_planes(
        session: &Session,
        (scene, planes): (&scene::SceneView, &mut planes::PlanesView),
        render: Option<&RenderState>,
        volume: Option<&Arc<HeldVolume>>,
        actions: &mut Vec<Action>,
    ) {
        let state = session.state();
        let shown = state.scene.series.as_ref();
        let smoothed = volume.filter(|_| state.planes.smooth);
        let take = || shown.and_then(|series| session.take_smoothed(series));
        let held = volume.is_some_and(|volume| !scene.needs(volume));
        let makes = |pipeline: &&VolumePipeline| {
            held && render.is_some_and(|render| pipeline.makes_curves(&render.device))
        };
        let on_device = scene.volume_pipeline().filter(makes);
        match planes.smooth(render, smoothed, on_device, take) {
            planes::Smoothing::NoRoom => actions.push(Action::Post(planes::no_room_to_smooth())),
            planes::Smoothing::LeftToAWorker => {
                // The device had no room to work it out: a worker does, and hands it over.
                if let Some(series) = shown {
                    session.workers().work_out_curve(series.clone());
                }
            }
            planes::Smoothing::Nothing => {}
        }
    }

    /// Whether the 2D viewports are out of sight, the arrangement shown having none.
    pub(super) fn slices_hidden(&self) -> bool {
        !crate::planes::slices_in_sight(self.session.state())
    }

    /// Whether the 3D scene is in sight, the arrangement shown having it.
    pub(super) fn scene_in_sight(&self) -> bool {
        let state = self.session.state();
        state.pictures.given(&state.scene.status).has_scene()
    }
}

/// Whether this frame's bytes are a volume's and not the labels': the scene's volume is on its
/// way to the card, or is handed over as the frame is drawn. A volume the card has turned
/// down hands nothing over until a smaller copy of it is offered, and its frames are the labels'.
fn volume_first(scene: &scene::SceneView, volume: Option<&Arc<HeldVolume>>) -> bool {
    volume.is_some_and(|it| scene.takes_the_frame(it)) || scene.is_uploading()
}

/// Keep on the card what the planes, the scene and the slices draw from besides the scene's
/// volume: one copy of the labels, for the planes and the scene alike, and the scan compared,
/// each handed over in the frames the volume leaves free. Gives the labels read.
fn keep_on_the_card(
    (held, compared): (&mut labels::Held, &mut compared::Compared),
    (scene, planes): (&mut scene::SceneView, &mut planes::PlanesView),
    session: &Session,
    (volume, render): (Option<&Arc<HeldVolume>>, Option<&RenderState>),
    ctx: &egui::Context,
    actions: &mut Vec<Action>,
) -> Option<Arc<LabelSet>> {
    let state = session.state();
    let set = session.labels();
    let given = (set.as_ref(), volume_first(scene, volume));
    actions.extend(keep_labels(held, render, state, given, ctx));
    compared::keep(
        compared,
        (session, held, scene),
        (render, given.1),
        ctx,
        actions,
    );
    let (on_device, stamp) = (held.on_device(), held.stamp());
    planes.label(on_device, state.labels.overlay);
    scene.label(render, on_device, stamp);
    set
}

/// Keep the labels open on the device, handing over a little of a set new to it: one frame's
/// bytes, which a volume on its way there has first (`volume_first`), and another frame asked
/// for while a set is on its way. Gives what to say when the device has no room for them.
fn keep_labels(
    held: &mut labels::Held,
    render: Option<&RenderState>,
    state: &AppState,
    (set, volume_first): (Option<&Arc<LabelSet>>, bool),
    ctx: &egui::Context,
) -> Option<Action> {
    let for_labels = if volume_first {
        0
    } else {
        UPLOAD_BYTES_A_FRAME
    };
    let kept = held.keep(render, state, set, for_labels);
    if kept.coming {
        ctx.request_repaint();
    }
    kept.no_room.then(|| Action::Post(labels::no_room()))
}

/// What the graphics card holds for the slices to draw from: the labels open, and the scene's
/// volume once the whole of it is there.
type OnCard<'a> = (
    (
        Option<&'a volsa_render::LabelsOnDevice>,
        Option<&'a volsa_render::SecondOnCard>,
    ),
    Option<&'a volsa_render::VolumePipeline>,
);

/// What the planes are drawn from: the scene's volume on the card, with the window's device;
/// the same volume on the processor; and the labels read.
type PlaneSources<'a> = (
    Option<(&'a VolumePipeline, &'a RenderState)>,
    Option<&'a Arc<HeldVolume>>,
    Option<&'a LabelSet>,
);

/// Draw the three planes into `cells`, from the scene's volume on the card and on the processor
/// and the labels read. The value under the pointer is read as on a slice, never from disk on
/// this thread.
fn show_planes(
    ui: &mut egui::Ui,
    cells: [egui::Rect; 3],
    (session, view): (&Session, &mut planes::PlanesView),
    (on_device, volume, labels): PlaneSources<'_>,
    actions: &mut Vec<Action>,
) {
    let workers = session.workers();
    let read = |at| volume.and_then(|volume| workers.value_of(volume, at));
    let scan = volume.map(|volume| planes::Scan {
        volume,
        value: &read,
    });
    let state = session.state();
    planes::show(ui, cells, state, (on_device, scan, labels), view, actions);
}

/// The scene's volume on the card, once the whole of `volume` is there, for the slices of its
/// series to be drawn from with no copy of their own.
fn whole_on_card<'a>(
    scene: &'a scene::SceneView,
    volume: Option<&Arc<HeldVolume>>,
) -> Option<&'a volsa_render::VolumePipeline> {
    volume
        .filter(|volume| !scene.needs(volume) && !scene.is_uploading())
        .and(scene.volume_pipeline())
}

/// Draw the 2D viewports in `area`, reading their slices from the session: whole, to draw
/// them, and in place, for the value under the pointer and for what is measured on them. With
/// no area, the arrangement shown has no slices, and what was half drawn on them is given up.
/// Gives what the menu of a slice asked of the window.
fn slices(
    ui: &mut egui::Ui,
    area: Option<egui::Rect>,
    (session, held, ((labels, compared), volume)): (
        &Session,
        (&mut [viewport::Gpu], &mut viewport::Drafts),
        OnCard<'_>,
    ),
    render: Option<&RenderState>,
    actions: &mut Vec<Action>,
) -> Vec<super::commands::Request> {
    let frame = |series: &_, slice| session.cached(series, slice);
    let value = |series: &_, slice, pixel| session.value_at(series, slice, pixel);
    let read = |series: &_, slice, with: &mut dyn FnMut(SliceValues<'_>)| {
        let _ = session.read_slice(series, slice, with);
    };
    let slices = viewport::Slices {
        frame: &frame,
        value: &value,
        read: &read,
        labels,
        volume,
        compared,
    };
    viewport::show(ui, area, session.state(), &slices, held, render, actions)
}

/// The volume of the scene's series, with what the graphics device is to hold of it (and, while
/// it builds, its preview) offered to the scene, which hands it over a little each frame as it is
/// drawn. This is the first thing the middle of the window does, whatever it then shows: with
/// a document in the place of the pictures nothing is drawn to hand the volume over, so it goes
/// on being handed over here, and a smooth curve nobody draws is let go. What the first scan
/// will need built on the device is built here too, a piece a frame, before any is opened:
/// what a lit picture needs with it, while the light is lit.
fn settle_volume(
    session: &Session,
    (scene, planes): (&mut scene::SceneView, &mut planes::PlanesView),
    (render, ctx): (Option<&RenderState>, &egui::Context),
    actions: &mut Vec<Action>,
) -> Option<Arc<HeldVolume>> {
    scene.build_ahead(render, ctx, session.state().scene.lit);
    let volume = VolsaApp::offer_to_the_scene(session, scene);
    if session.state().document.is_some() {
        let held = volume.as_ref();
        keep_on_card(scene, (render, ctx), held, actions);
        VolsaApp::smooth_planes(session, (scene, planes), render, held, actions);
    }
    volume
}

/// Go on putting the scene's volume on the graphics card, a little each frame, with no 3D view
/// drawn to do it, and say how often it had to be halved, once the whole of it is there.
fn keep_on_card(
    view: &mut scene::SceneView,
    (render, ctx): (Option<&RenderState>, &egui::Context),
    volume: Option<&Arc<HeldVolume>>,
    actions: &mut Vec<Action>,
) {
    let halved = view.keep_on_card(render, volume, ctx);
    actions.extend(halved.map(|halved| Action::SceneUploaded { halved }));
}

/// Draw the 3D scene in `area`; or, with no area for it in the arrangement shown, keep its
/// volume on the graphics card all the same, so that no second copy of it waits in memory.
fn scene_or_card(
    ui: &mut egui::Ui,
    area: Option<egui::Rect>,
    state: &AppState,
    sources: (Option<&Arc<HeldVolume>>, Option<&LabelSet>),
    view: &mut scene::SceneView,
    render: Option<&RenderState>,
    actions: &mut Vec<Action>,
) {
    if let Some(area) = area {
        scene::show(ui, area, state, sources, view, render, actions);
    } else {
        let (volume, _) = sources;
        keep_on_card(view, (render, ui.ctx()), volume, actions);
    }
}

#[cfg(test)]
mod tests;
