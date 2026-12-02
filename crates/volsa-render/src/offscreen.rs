//! Drawing a slice without a window, for tests and thumbnails.

use volsa_core::{Affine, Patient, Voxel, WindowLevel};
use volsa_labels::LabelSet;

use crate::colour::Colour;
use crate::colour_table::ColourTable;
use crate::gpu::{Gpu, TARGET};
use crate::labels::{LabelsOnDevice, Overlay};
use crate::slice_pipeline::{RenderError, SlicePipeline};
use crate::view::ViewTransform;

/// A graphics device with no window, holding one [`SlicePipeline`].
pub struct Headless {
    gpu: Gpu,
    pipeline: SlicePipeline,
}

impl Headless {
    /// Start a graphics device: the machine's own adapter if it has one, otherwise one
    /// emulated in software.
    ///
    /// # Errors
    ///
    /// [`RenderError::NoAdapter`] when the machine has neither, and [`RenderError::Device`]
    /// when the adapter found will not start.
    pub fn new() -> Result<Self, RenderError> {
        let gpu = Gpu::start()?;
        let colours = ColourTable::new(&gpu.device, &gpu.queue);
        let pipeline = SlicePipeline::new(&gpu.device, TARGET, &colours);
        Ok(Self { gpu, pipeline })
    }

    /// Put an image on the graphics device; see [`SlicePipeline::upload`].
    ///
    /// # Errors
    ///
    /// As [`SlicePipeline::upload`], and [`RenderError::DeviceLost`] when the device has
    /// stopped answering.
    pub fn upload(&mut self, rows: u32, cols: u32, values: &[f32]) -> Result<(), RenderError> {
        if self.gpu.is_lost() {
            return Err(RenderError::DeviceLost);
        }
        self.pipeline
            .upload(&self.gpu.device, &self.gpu.queue, rows, cols, values)
    }

    /// Draw `set` over the slice in the way `overlay` says, the slice being number `slice` of a
    /// series laid out by `place`; no labels with `None`. Whether there are labels to draw.
    pub fn label(
        &mut self,
        set: Option<&LabelSet>,
        overlay: Overlay,
        (place, slice): (&Affine<Voxel, Patient>, usize),
    ) -> bool {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let labels = set.and_then(|set| LabelsOnDevice::put(device, queue, set));
        let place = Some((place, slice));
        self.pipeline
            .labels(device, labels.as_ref(), overlay, place);
        labels.is_some()
    }

    /// Colour the values this way in the pictures drawn from now on; see
    /// [`SlicePipeline::colour`].
    pub fn colour(&mut self, colour: Colour) {
        self.pipeline.colour(colour);
    }

    /// Draw the uploaded image into a picture `size` (width, height) pixels large and return
    /// it as red, green, blue, alpha bytes, row by row from the top. Square pixels are
    /// assumed. With nothing uploaded the picture is black.
    ///
    /// # Errors
    ///
    /// [`RenderError::EmptyTarget`] when either side of `size` is zero,
    /// [`RenderError::TooLarge`] when it is more than the device can hold,
    /// [`RenderError::Readback`] when the picture cannot be copied back,
    /// [`RenderError::DeviceLost`] when the device has stopped answering.
    pub fn render(
        &mut self,
        wl: WindowLevel,
        view: &ViewTransform,
        size: [u32; 2],
    ) -> Result<Vec<u8>, RenderError> {
        let viewport = size.map(|side| side as f32);
        self.pipeline
            .set_params(&self.gpu.queue, wl, view, viewport, 1.0);
        let drawn = self.gpu.picture(size, |pass| self.pipeline.draw(pass));
        self.gpu.reported(drawn)
    }
}

/// Draw one image into a picture in a single call: start a device, upload, draw, read back.
/// `size` is the picture's width and height.
///
/// # Errors
///
/// Any [`RenderError`]: no adapter, a frame whose values do not match its size, a picture of
/// no size, or a failed read-back.
pub fn render_to_rgba(
    rows: u32,
    cols: u32,
    values: &[f32],
    wl: WindowLevel,
    view: &ViewTransform,
    size: [u32; 2],
) -> Result<Vec<u8>, RenderError> {
    let mut gpu = Headless::new()?;
    gpu.upload(rows, cols, values)?;
    gpu.render(wl, view, size)
}

#[cfg(test)]
mod colour_tests;
#[cfg(test)]
mod lost_tests;
#[cfg(test)]
mod tests;
