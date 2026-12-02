//! Drawing a viewport's slice inside the interface's own render pass.

use std::sync::{Arc, Mutex, PoisonError};

use egui_wgpu::{CallbackResources, CallbackTrait, wgpu};
use volsa_render::SlicePipeline;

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
