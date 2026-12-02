//! The scene on the graphics device: the volume, the off-screen picture it is drawn into,
//! and that picture as the interface shows it.

use std::sync::{Arc, Weak};
use std::time::Duration;

use egui_wgpu::{RenderState, wgpu};
use volsa_core::HeldVolume;
use volsa_render::{
    CardRoom, LabelsOnDevice, Look, PICTURE_FORMAT, PartsPipeline, Prepared, RenderError,
    SceneParams, UPLOAD_BYTES_A_FRAME, UploadState, VolumePipeline,
};

use super::pace::TIME_AGAIN;
use super::timed::{Timed, Timing};

mod refused;
mod saved;
mod sharpen;

pub use saved::Snapshot;

/// The format of the scene's picture: 8-bit greys as they are to be seen, which is how the
/// interface reads a picture it is handed, and the format a picture is read back in.
const FORMAT: wgpu::TextureFormat = PICTURE_FORMAT;

/// The off-screen picture, and the name the interface knows it by.
struct Picture {
    view: wgpu::TextureView,
    size: [u32; 2],
    id: egui::TextureId,
}

/// What the picture was last drawn from: the scene, the size it is laid out at, and how
/// the labels stood, so that it is drawn again only when one of them changes.
type Drawn = (SceneParams, [f32; 2], u64);

/// What the scene keeps on the graphics device between frames.
pub struct SceneGpu {
    pipeline: VolumePipeline,
    /// Draws the labelled parts as solids, for the Parts look.
    parts: PartsPipeline,
    /// A number that moves on when the labels on the device change.
    labels: u64,
    picture: Option<Picture>,
    /// The volume the device was last given, so it is given once and not every frame.
    given: Weak<HeldVolume>,
    drawn: Option<Drawn>,
    timing: Timing,
    /// How often the volume being handed over was halved to fit.
    halved: u32,
    /// A preview of the series being built, drawn until its volume is on the device with
    /// the volume's own shader, compiled once; made only when there is one.
    preview: Option<VolumePipeline>,
    /// What the device turned down, until something smaller of it is on the device.
    refused: Option<refused::Refused>,
    /// How far building what the first scan will need has got: nothing in the first
    /// frame, then a piece a frame.
    ahead: u8,
    /// The lit pictures of a still view, averaged on the device.
    sharpened: sharpen::Sharpened,
    /// A lit picture being drawn for saving, a picture of its average a frame.
    saving: Option<saved::Saving>,
}

impl SceneGpu {
    /// A pipeline drawing into a picture of its own, with nothing uploaded yet.
    pub fn new(render: &RenderState) -> Self {
        Self {
            pipeline: VolumePipeline::new(&render.device, FORMAT),
            parts: PartsPipeline::new(&render.device, FORMAT),
            labels: 0,
            picture: None,
            given: Weak::new(),
            drawn: None,
            timing: Timing::new(render),
            halved: 0,
            preview: None,
            refused: None,
            ahead: 0,
            sharpened: sharpen::Sharpened::new(FORMAT),
            saving: None,
        }
    }

    /// Whether this volume is the one the graphics device was last given.
    pub fn holds(&self, volume: &Arc<HeldVolume>) -> bool {
        Weak::ptr_eq(&self.given, &Arc::downgrade(volume))
    }

    /// Whether there is a volume on the graphics device to draw, or a preview of one.
    pub fn has_volume(&self) -> bool {
        self.pipeline.has_volume() || self.has_preview()
    }

    fn has_preview(&self) -> bool {
        self.preview
            .as_ref()
            .is_some_and(VolumePipeline::has_volume)
    }

    /// Build what the first scan opened will need of the device, so that no shader is
    /// compiled while it is being shown: nothing in the first frame, which is drawn as soon
    /// as before, then a piece a frame (what finds the largest value in each block of a
    /// volume, what makes the curve through it, what finds the blocks of labels that hold
    /// no part). Whether any is still to be built.
    pub fn build_ahead(&mut self, render: &RenderState) -> bool {
        match self.ahead {
            0 => {}
            1 | 2 => {
                self.pipeline.build_ahead(&render.device);
            }
            3 => self.parts.build_ahead(&render.device),
            _ => return false,
        }
        self.ahead += 1;
        true
    }

    /// Whether a volume is on its way to the graphics device.
    pub fn is_uploading(&self) -> bool {
        self.pipeline.is_uploading()
    }

    /// Draw a preview of the series being built: the one `offered`, if a new one is, or the
    /// one given before. A worker made it ready, so all that is done here is to hand its
    /// bytes over, which the stopwatch counts with what else is handed to the card. Whether
    /// there is one to draw.
    pub fn preview(&mut self, render: &RenderState, offered: Option<Prepared>) -> bool {
        if let Some(preview) = offered {
            let (device, queue) = (&render.device, &render.queue);
            // With the shader the volume itself is drawn with: nothing is compiled for it.
            let shared = self
                .preview
                .get_or_insert_with(|| self.pipeline.sharing(device));
            let hand_over = || shared.upload_prepared(device, queue, &preview);
            if crate::stopwatch::handing(hand_over).is_ok() {
                self.drawn = None;
            }
        }
        self.has_preview()
    }

    /// Give up a volume on its way to the device, and the volume itself with it: its series
    /// is no longer the one shown.
    pub fn give_up_upload(&mut self) {
        if self.pipeline.is_uploading() {
            self.pipeline.give_up_upload();
            self.given = Weak::new();
        }
    }

    /// Give up the preview, if there is one.
    pub fn drop_preview(&mut self) {
        if self.preview.take().is_some() {
            self.drawn = None;
        }
    }

    /// What is drawn: the preview while there is one, and the volume otherwise.
    fn shown(&self) -> &VolumePipeline {
        self.preview
            .as_ref()
            .filter(|preview| preview.has_volume())
            .unwrap_or(&self.pipeline)
    }

    /// The pipeline that holds the volume.
    pub fn volume_pipeline(&self) -> &VolumePipeline {
        &self.pipeline
    }

    /// Draw the Parts look from these labels, or have none to draw from. `stamp` moves on
    /// whenever the labels, or how their parts look, change.
    pub fn label(&mut self, render: &RenderState, with: Option<&LabelsOnDevice>, stamp: u64) {
        self.parts.show(&render.device, &render.queue, with);
        self.labels = stamp;
    }

    /// Whether a scene is drawn as labelled solids: that is its look, and there are labels.
    fn as_parts(&self, params: &SceneParams) -> bool {
        params.look == Look::Parts && self.parts.has_labels()
    }

    /// Hand a volume to the graphics device, a little each frame, unless it is the one given
    /// already. `card` is what the device is to hold of it, the volume or a copy halved to
    /// fit, with how often it was halved, and what the device can hold. Asks for another
    /// frame while the volume is on its way, and says how many times it was halved once the
    /// whole of it is there. A volume the device turns down is not halved here: it is noted
    /// as refused, for a worker to make a smaller copy, and nothing of it is handed over
    /// until one is offered.
    pub fn hold(
        &mut self,
        render: &RenderState,
        volume: &Arc<HeldVolume>,
        (card, room): (Option<(Arc<HeldVolume>, u32)>, CardRoom),
        ctx: &egui::Context,
    ) -> Option<u32> {
        let (device, queue) = (&render.device, &render.queue);
        if !self.holds(volume) {
            let (held, halved) = card.unwrap_or_else(|| (Arc::clone(volume), 0));
            if self.turned_down_before(volume, halved) {
                return None;
            }
            self.given = Arc::downgrade(volume);
            self.drawn = None;
            self.timing.forget();
            self.halved = halved;
            if self.pipeline.start_upload(device, held, room).is_err() {
                return self.turned_down(volume);
            }
        }
        match self
            .pipeline
            .continue_upload(device, queue, UPLOAD_BYTES_A_FRAME)
        {
            UploadState::Going { .. } => {
                ctx.request_repaint();
                None
            }
            UploadState::Done => {
                // The volume itself is drawn from now on.
                (self.preview, self.drawn, self.refused) = (None, None, None);
                Some(self.halved)
            }
            UploadState::Failed(RenderError::NoRoom) => self.turned_down(volume),
            UploadState::Failed(_) | UploadState::Idle => None,
        }
    }

    /// Draw the scene into a picture of its own, `pixels` wide and high, and give it back as
    /// red, green, blue, alpha bytes: for saving to a file. The picture on the screen is drawn
    /// afresh afterwards.
    pub fn snapshot(
        &mut self,
        render: &RenderState,
        params: &SceneParams,
        viewport: [f32; 2],
        pixels: [u32; 2],
    ) -> Result<Vec<u8>, RenderError> {
        self.drawn = None;
        let (device, queue) = (&render.device, &render.queue);
        if self.as_parts(params) {
            return self.parts.picture(device, queue, params, viewport, pixels);
        }
        self.pipeline
            .picture(device, queue, params, viewport, pixels)
    }

    /// How long the device took over the last picture of `pixels` it drew in full, as
    /// this scene is drawn. `None` when it has timed none since the volume, the size or
    /// the look changed.
    pub fn full_took(&self, pixels: [u32; 2], params: &SceneParams) -> Option<Duration> {
        self.timing.full_took(&self.timed(pixels, params))
    }

    /// Whether a picture in full has been drawn and not timed, the device having been
    /// busy, and it is worth drawing one again to time it.
    pub fn wants_timing(&self, pixels: [u32; 2], params: &SceneParams) -> bool {
        let wanted = self.timed(pixels, params);
        self.timing.wants(&wanted, sharpen::timed_as(params))
    }

    /// What a timing of this scene's picture, `pixels` wide and high, is of: a lit picture
    /// takes the device longer than an even one, and is timed apart from it.
    fn timed(&self, pixels: [u32; 2], params: &SceneParams) -> Timed {
        let (as_parts, lit) = (self.as_parts(params), sharpen::lit(params));
        (pixels, params.look, as_parts, lit)
    }

    /// How soon another frame is wanted for timing a picture in full: at once while a time
    /// is on its way from the device, to take it in, since the device is never waited for;
    /// a moment later when a picture could not be timed, the device having been busy, to
    /// draw one again. `None` when neither.
    pub fn frame_for_timing(&self, pixels: [u32; 2], params: &SceneParams) -> Option<Duration> {
        if self.timing.is_waiting() {
            return Some(Duration::ZERO);
        }
        self.wants_timing(pixels, params).then_some(TIME_AGAIN)
    }

    /// Take what was drawn as no longer worth showing: the scene has moved on.
    pub fn forget(&mut self) {
        self.drawn = None;
    }

    /// Whether a picture of a volume has been drawn, so there is something to see.
    pub fn has_picture(&self) -> bool {
        self.drawn.is_some()
    }

    /// Draw the scene into its picture, `pixels` wide and high, unless the picture already
    /// shows exactly this, and give the name the interface shows it by. `viewport` is the
    /// size the picture is laid out at, which is what the camera measures in.
    pub fn draw(
        &mut self,
        render: &RenderState,
        params: &SceneParams,
        viewport: [f32; 2],
        pixels: [u32; 2],
    ) -> egui::TextureId {
        let limit = render.device.limits().max_texture_dimension_2d;
        let pixels = pixels.map(|side| side.clamp(1, limit));
        self.timing.settle(&render.device);
        let picture = match self.picture.take() {
            Some(picture) if picture.size == pixels => picture,
            old => {
                self.drawn = None;
                Self::picture_of(render, pixels, old.map(|old| old.id))
            }
        };
        let wanted = (params.clone(), viewport, self.labels);
        // Drawn again when anything has changed, and once more when a full picture has
        // still to be timed.
        if self.drawn.as_ref() != Some(&wanted) || self.wants_timing(pixels, params) {
            let as_parts = self.as_parts(params);
            if as_parts {
                self.parts.set_params(&render.queue, params, viewport);
            } else if let Some(preview) = self.preview.as_mut().filter(|it| it.has_volume()) {
                preview.set_params(&render.queue, params, viewport);
            } else {
                self.pipeline.set_params(&render.queue, params, viewport);
            }
            let of = self.timed(pixels, params);
            // A picture that is due is timed, and the device is not waited for: its time
            // is taken in at a later frame. One with rough shadows is not one in full.
            let due = self.timing.is_due(&of, sharpen::timed_as(params));
            let describe = wgpu::CommandEncoderDescriptor::default();
            let mut encoder = render.device.create_command_encoder(&describe);
            let scene = (params, pixels, as_parts);
            self.draw_into(render, &mut encoder, &picture.view, scene, due);
            self.timing.submit(render, encoder, of, due);
            self.drawn = Some(wanted);
        }
        let id = picture.id;
        self.picture = Some(picture);
        id
    }
}

mod canvas;

#[cfg(test)]
mod tests;
