//! Drawing a plane through the uploaded volume without a window: the plane views' three, and
//! the plane a slice viewport draws from the volume.

use volsa_core::WindowLevel;

use super::HeadlessScene;
use crate::gpu::Gpu;
use crate::plane_view::PlaneView;
use crate::slice_pipeline::RenderError;

impl HeadlessScene {
    /// Colour the planes drawn from now on this way; see [`PlanePipeline::colour`].
    ///
    /// [`PlanePipeline::colour`]: crate::plane_pipeline::PlanePipeline::colour
    pub fn colour_planes(&mut self, colour: crate::Colour) {
        self.plane.colour(colour);
    }

    /// Draw a plane through the uploaded volume into a picture `size` (width, height) pixels
    /// large, through `window`, and return it as red, green, blue, alpha bytes, row by row
    /// from the top. Every pixel is an opaque grey, black outside the volume. With nothing
    /// uploaded the picture is black.
    ///
    /// # Errors
    ///
    /// As [`HeadlessScene::render`].
    pub fn render_plane(
        &mut self,
        view: &PlaneView,
        window: WindowLevel,
        size: [u32; 2],
    ) -> Result<Vec<u8>, RenderError> {
        let viewport = size.map(|side| side as f32);
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        self.plane.show(device, &self.pipeline);
        self.plane.set_params(queue, view, viewport, window);
        let drawn = Gpu::on(device, queue).picture(size, |pass| self.plane.draw(pass));
        self.gpu.reported(drawn)
    }

    /// Draw the plane given in the patient as [`PlanePipeline::set_through`] takes it, as a
    /// slice viewport draws one from the volume; otherwise as [`HeadlessScene::render_plane`].
    ///
    /// [`PlanePipeline::set_through`]: crate::plane_pipeline::PlanePipeline::set_through
    ///
    /// # Errors
    ///
    /// As [`HeadlessScene::render`].
    pub fn render_through(
        &mut self,
        (corner, sides): (volsa_core::Point<volsa_core::Patient>, [[f64; 3]; 2]),
        window: WindowLevel,
        size: [u32; 2],
    ) -> Result<Vec<u8>, RenderError> {
        let viewport = size.map(|side| side as f32);
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        self.plane.show(device, &self.pipeline);
        self.plane
            .set_through(queue, corner, sides, viewport, window);
        let drawn = Gpu::on(device, queue).picture(size, |pass| self.plane.draw(pass));
        self.gpu.reported(drawn)
    }
}
