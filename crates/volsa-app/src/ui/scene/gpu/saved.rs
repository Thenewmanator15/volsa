//! A picture of the scene drawn to be saved from the window, without holding the window up.
//! A lit picture is the average of 48, and drawing them all at once keeps the window's
//! thread for as long as the device takes: here one is handed over at each frame, as a still
//! view on the screen is sharpened, and the picture is read back when the last is drawn. Any
//! other picture is one picture, drawn and read back at once.

use std::sync::Weak;

use egui_wgpu::RenderState;
use volsa_core::HeldVolume;
use volsa_render::{LitPicture, RenderError, SceneParams};

use super::SceneGpu;

/// How many pictures of a lit picture's average are handed to the device at each frame: as
/// many as a still view on the screen is given.
const PICTURES_A_FRAME: u32 = 1;

/// How far a picture drawn to be saved has got.
pub enum Snapshot {
    /// More of it is drawn at the next frame: ask again then, for the same picture.
    Drawing,
    /// The picture as red, green, blue, alpha bytes, or why it could not be drawn.
    Drawn(Result<Vec<u8>, RenderError>),
}

/// A lit picture part-way drawn, and what it is of: the scene, the size it is laid out at,
/// its size in pixels, and the volume the device was holding when it was begun.
pub(super) struct Saving {
    picture: LitPicture,
    of: (SceneParams, [f32; 2], [u32; 2]),
    volume: Weak<HeldVolume>,
}

impl SceneGpu {
    /// Draw the scene into a picture of its own for saving, as [`SceneGpu::snapshot`] does,
    /// a frame's share at a time. Asked at each frame for the same scene, `viewport` and
    /// `pixels`, it hands the device the next of a lit picture's 48 and says
    /// [`Snapshot::Drawing`] until the last, when it reads the average back. Asked for another
    /// picture, or once the device holds another volume, it starts again from the first.
    pub fn snapshot_in_frames(
        &mut self,
        render: &RenderState,
        params: &SceneParams,
        viewport: [f32; 2],
        pixels: [u32; 2],
    ) -> Snapshot {
        let begun = self.saving.take();
        let fresh = LitPicture::new(params, viewport, pixels).filter(|_| !self.as_parts(params));
        let Some(fresh) = fresh else {
            return Snapshot::Drawn(self.snapshot(render, params, viewport, pixels));
        };
        let of = (params.clone(), viewport, pixels);
        let same = |saving: &Saving| saving.of == of && Weak::ptr_eq(&saving.volume, &self.given);
        let mut saving = begun.filter(same).unwrap_or_else(|| Saving {
            picture: fresh,
            of,
            volume: self.given.clone(),
        });
        let (device, queue) = (&render.device, &render.queue);
        let drawing =
            saving
                .picture
                .draw_more((device, queue), &mut self.pipeline, PICTURES_A_FRAME);
        match drawing {
            Ok(false) => {
                self.saving = Some(saving);
                Snapshot::Drawing
            }
            Ok(true) => Snapshot::Drawn(saving.picture.read(device, queue)),
            Err(why) => Snapshot::Drawn(Err(why)),
        }
    }
}
