//! The 3D viewport and the graphics card: what the card is to hold of the scene's volume,
//! offered by the window and handed over a little each frame, with a 3D view drawn or not,
//! and what the first scan opened will need built there ahead of it.

use std::sync::Arc;

use egui_wgpu::RenderState;
use volsa_core::{HeldVolume, SeriesId};
use volsa_render::{CardRoom, Prepared, VolumePipeline};

use super::{SceneView, gpu};

impl SceneView {
    /// Build, a piece a frame from the second frame on, what the first scan opened will need
    /// of the device, asking for another frame while any is still to be built. With the
    /// Surface look `lit`, what a lit picture needs is built after the rest; in even light
    /// it is left until the light is chosen. Once all is built this asks for nothing.
    pub fn build_ahead(&mut self, render: Option<&RenderState>, ctx: &egui::Context, lit: bool) {
        if let Some((gpu, render)) = self.gpu.as_mut().zip(render)
            && (gpu.build_ahead(render) || (lit && gpu.light_ahead(render)))
        {
            ctx.request_repaint();
        }
    }

    /// Whether this volume has still to be put on the graphics device.
    pub fn needs(&self, volume: &Arc<HeldVolume>) -> bool {
        self.gpu.as_ref().is_some_and(|gpu| !gpu.holds(volume))
    }

    /// Give the viewport what the device is to hold of its volume, handed over a little each frame.
    pub fn offer(&mut self, card: Option<(Arc<HeldVolume>, u32)>) {
        if card.is_some() {
            self.card = card;
        }
    }

    /// Give the viewport a preview of its series, to draw until the volume is on the device.
    pub fn offer_preview(&mut self, preview: Option<(SeriesId, Prepared)>) {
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

    /// Go on handing the scene's volume to the graphics device, a little each frame, as drawing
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

    /// Whether this frame's bytes are `volume`'s: it is on its way to the device, or it has
    /// still to go there and what is offered of it will be handed over as the frame is drawn.
    /// Not so of a volume the device has turned down, until something smaller of it is
    /// offered: it leaves its frames free for what else is handed over.
    pub fn takes_the_frame(&self, volume: &Arc<HeldVolume>) -> bool {
        let Some(gpu) = &self.gpu else {
            return false;
        };
        if gpu.holds(volume) {
            return gpu.is_uploading();
        }
        let halved = self.card.as_ref().map_or(0, |(_, halved)| *halved);
        !gpu.turned_down_before(volume, halved)
    }

    /// Whether more of `volume` is to come to the device, once it has been offered there: it
    /// is on its way, or the device turned it down and a worker is making a smaller copy of
    /// it. Not so once the whole of it is there, nor of a volume the device turned down that
    /// nothing smaller can be made of: there is nothing to wait for.
    pub fn awaits(&self, volume: &Arc<HeldVolume>) -> bool {
        self.is_uploading() || (self.needs(volume) && self.refused(volume).is_some())
    }

    /// Whether what the device is to hold of a volume waits for the handing over to begin.
    #[cfg(test)]
    pub fn has_waiting(&self) -> bool {
        self.card.is_some()
    }

    /// The pipeline that holds the scene's volume on the graphics device, for what else
    /// draws from the same volume.
    pub fn volume_pipeline(&self) -> Option<&VolumePipeline> {
        self.gpu.as_ref().map(gpu::SceneGpu::volume_pipeline)
    }
}

#[cfg(test)]
mod tests;
