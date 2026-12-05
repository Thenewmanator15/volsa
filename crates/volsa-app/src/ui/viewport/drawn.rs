//! Drawing a viewport's slice: handing it to the graphics device when it changes, and drawing it
//! inside the interface's own render pass.

use std::sync::{Arc, Mutex, PoisonError};

use egui::Ui;
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, wgpu};
use volsa_render::SlicePipeline;

use super::{Gpu, Pane, Slices, colour, from_card, picture, pixel_aspect};

/// Draws a viewport's slice inside egui's own render pass.
pub(super) struct DrawSlice(pub(super) Arc<Mutex<SlicePipeline>>);

impl CallbackTrait for DrawSlice {
    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        _resources: &CallbackResources,
    ) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .draw(pass);
    }
}

/// Upload the slice a viewport shows if it is not the one already uploaded, set window and
/// view, and queue the drawing. False when the slice is not there yet or cannot be shown.
pub(super) fn slice(
    ui: &Ui,
    pane: &Pane<'_>,
    slices: &Slices<'_>,
    gpu: &mut Gpu,
    render: &RenderState,
) -> bool {
    let Some(viewport) = pane.state.viewports.get(pane.at) else {
        return false;
    };
    let Some(series) = &viewport.series else {
        gpu.uploaded = None;
        return false;
    };
    gpu.from_card = from_card::draw(ui, pane, slices, &gpu.plane, render);
    if gpu.from_card {
        return true;
    }
    let map = crate::susceptibility::shown(pane.state, series);
    let wanted = (series.clone(), viewport.slice, map);
    let mut pipeline = gpu.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
    if gpu.uploaded.as_ref() != Some(&wanted) {
        let cached = (slices.frame)(series, viewport.slice);
        let Some(frame) = cached else {
            return false;
        };
        let (device, queue) = (&render.device, &render.queue);
        gpu.coloured = colour::texture(ui.ctx(), &frame);
        let grey = gpu.coloured.is_none();
        let put = || {
            let numbers = picture::numbers(&frame.values);
            pipeline.upload_numbers((device, queue), frame.rows, frame.cols, numbers)
        };
        if grey && crate::stopwatch::handing(put).is_err() {
            return false;
        }
        gpu.uploaded = Some(wanted);
    }
    let size = [pane.cell.width(), pane.cell.height()];
    let aspect = pixel_aspect(pane.state, pane.at);
    if let Some(picture) = &gpu.coloured {
        colour::draw(ui, pane.cell, &pane.shown, picture, aspect);
        return true;
    }
    let labels = slices
        .labels
        .filter(|_| crate::labels::on_study(pane.state, series));
    let place = pane
        .series()
        .and_then(|(info, _)| info.voxel_to_patient.as_ref());
    let place = place.map(|place| (place, viewport.slice));
    pipeline.labels(&render.device, labels, pane.state.labels.overlay, place);
    pipeline.colour(pane.state.colour_in(pane.at));
    pipeline.set_params(&render.queue, viewport.wl, &pane.shown, size, aspect);
    let draw = DrawSlice(Arc::clone(&gpu.pipeline));
    ui.painter()
        .add(egui_wgpu::Callback::new_paint_callback(pane.cell, draw));
    true
}
