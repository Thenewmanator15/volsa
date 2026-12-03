//! A plane view on the graphics device: its pipeline, drawn inside the interface's own pass.

use std::sync::{Arc, Mutex, PoisonError};

use egui::{Rect, Ui};
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, wgpu};
use volsa_core::{Patient, Point, WindowLevel};
use volsa_render::{
    Colour, LabelsOnDevice, Overlay, PlanePipeline, PlaneView, SecondLayer, SecondOnCard,
    SmoothedTexture, VolumePipeline,
};

use crate::ui::legend::BarGpu;

/// What one plane's panel keeps on the graphics device between frames.
pub struct PlaneGpu {
    pipeline: Arc<Mutex<PlanePipeline>>,
    /// The colour bar of the picture, for when it is shown in colour.
    bar: BarGpu,
}

impl PlaneGpu {
    /// A pipeline drawing into the window's own format, with no volume to draw from yet.
    pub fn new(render: &RenderState) -> Self {
        let pipeline = PlanePipeline::of(&render.device, &crate::ui::shaders::plane(render));
        Self {
            pipeline: Arc::new(Mutex::new(pipeline)),
            bar: BarGpu::new(render),
        }
    }

    /// The colour bar of the picture this draws.
    pub fn bar(&self) -> &BarGpu {
        &self.bar
    }

    /// Draw from the curve through the scene's volume from now on, or plainly with `None`.
    pub fn smooth(&self, with: Option<&SmoothedTexture>) {
        let mut pipeline = self.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
        pipeline.smooth(with);
    }

    /// Draw this scan compared right of the line as `layer` says from now on, or none with
    /// `None`.
    pub fn compare(&self, with: Option<(&SecondOnCard, SecondLayer)>) {
        let mut pipeline = self.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
        pipeline.compare(with);
    }

    /// Draw these labels over the plane in this way from now on, or none with `None`.
    pub fn labels(&self, with: Option<&LabelsOnDevice>, overlay: Overlay) {
        let mut pipeline = self.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
        pipeline.labels(with, overlay);
    }

    /// Whether the plane last queued is drawn from the curve.
    pub fn is_smooth(&self) -> bool {
        let pipeline = self.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
        pipeline.is_smooth()
    }

    /// Queue the drawing of a plane into `cell`, from the volume the scene holds, through
    /// `window` and coloured as `colour` says. False, with nothing queued, when the scene holds
    /// no volume.
    pub fn draw(
        &self,
        ui: &Ui,
        cell: Rect,
        render: &RenderState,
        volume: &VolumePipeline,
        view: &PlaneView,
        (window, colour): (WindowLevel, Colour),
    ) -> bool {
        let mut pipeline = self.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
        // Every frame: the scene's volume may have been replaced since the last one.
        pipeline.show(&render.device, volume);
        if !pipeline.has_volume() {
            return false;
        }
        pipeline.colour(colour);
        pipeline.set_params(&render.queue, view, [cell.width(), cell.height()], window);
        let draw = DrawPlane(Arc::clone(&self.pipeline));
        ui.painter()
            .add(egui_wgpu::Callback::new_paint_callback(cell, draw));
        true
    }
}

impl PlaneGpu {
    /// Queue the drawing of a slice of the scan into `cell` from the volume the scene holds,
    /// the plane given in the patient as [`PlanePipeline::set_through`] takes it. False, with
    /// nothing queued, unless that volume is on the device whole, `whole` (columns, rows,
    /// slices) as the scan is: not halved to fit, and not a preview. It is drawn through `window`
    /// and coloured as `colour` says.
    pub fn draw_slice(
        &self,
        (ui, cell): (&Ui, Rect),
        (render, volume): (&RenderState, &VolumePipeline),
        whole: [u32; 3],
        (corner, sides): (Point<Patient>, [[f64; 3]; 2]),
        (window, colour): (WindowLevel, Colour),
    ) -> bool {
        let mut pipeline = self.pipeline.lock().unwrap_or_else(PoisonError::into_inner);
        pipeline.show(&render.device, volume);
        if pipeline.volume_dims() != Some(whole) {
            return false;
        }
        let size = [cell.width(), cell.height()];
        pipeline.colour(colour);
        pipeline.set_through(&render.queue, corner, sides, size, window);
        let draw = DrawPlane(Arc::clone(&self.pipeline));
        ui.painter()
            .add(egui_wgpu::Callback::new_paint_callback(cell, draw));
        true
    }
}

/// Draws a plane inside egui's own render pass.
struct DrawPlane(Arc<Mutex<PlanePipeline>>);

impl CallbackTrait for DrawPlane {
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
