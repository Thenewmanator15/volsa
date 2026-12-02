//! What the 3D viewport keeps of a picture or a turntable that is being saved, and the
//! drawing of a picture for a file. Nothing here waits for the graphics device longer than
//! reading one picture back takes: what was asked for waits, across frames, for the whole
//! of the volume to be on the device, and a lit picture, which is the average of 48, is
//! drawn a picture a frame.

use std::path::PathBuf;

use egui_wgpu::RenderState;
use volsa_render::{RenderError, SceneParams};

use super::{SceneView, Snapshot, export};

impl SceneView {
    /// Save what was asked for at `path` once the whole of the volume is on the device: the
    /// device is not hurried, and not waited for.
    pub fn save_when_held(&mut self, asked: export::Asked, path: PathBuf) {
        self.saving = Some((asked, path));
    }

    /// Whether something asked for has still to be saved, or a picture is part-way drawn.
    pub fn has_saving(&self) -> bool {
        self.saving.is_some() || self.picturing.is_some()
    }

    /// Take what was asked to be saved, and where: its time has come. Not while a picture
    /// is part-way drawn: that one is finished first, and what was asked after it waits.
    pub fn take_saving(&mut self) -> Option<(export::Asked, PathBuf)> {
        self.saving.take_if(|_| self.picturing.is_none())
    }

    /// Keep a picture that is being drawn to be saved until the next frame, when
    /// [`SceneView::take_drawing`] gives it back to be gone on with.
    pub fn draw_to_save(&mut self, picture: export::Picture) {
        self.picturing = Some(picture);
    }

    /// Take the picture being drawn to be saved, if one is.
    pub fn take_drawing(&mut self) -> Option<export::Picture> {
        self.picturing.take()
    }

    /// Draw the scene into a picture for saving, all at once: `pixels` wide and high, laid
    /// out as at `viewport`. A lit picture is the average of all its pictures, and the
    /// device is waited for over every one: what a turntable asks of its small pictures.
    /// `None` when there is no graphics device to draw with.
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

    /// As [`SceneView::snapshot`], a frame's share at a time, for the picture a person
    /// saves: asked at each frame for the same picture, it says [`Snapshot::Drawing`] while
    /// a lit picture has pictures yet to draw, and gives the picture once the last is drawn.
    /// A picture that is not lit is drawn at once.
    pub fn snapshot_in_frames(
        &mut self,
        render: Option<&RenderState>,
        params: &SceneParams,
        viewport: [f32; 2],
        pixels: [u32; 2],
    ) -> Option<Snapshot> {
        let (gpu, render) = (self.gpu.as_mut()?, render?);
        Some(gpu.snapshot_in_frames(render, params, viewport, pixels))
    }
}

#[cfg(test)]
mod tests;
