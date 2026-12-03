//! The scan compared with the one shown, without a window: put on the device whole, and drawn
//! right of the line in the planes.

use std::sync::Arc;

use volsa_core::HeldVolume;

use super::HeadlessScene;
use crate::plane_pipeline::SecondLayer;
use crate::slice_pipeline::RenderError;
use crate::upload::{CardRoom, UploadState};

impl HeadlessScene {
    /// Put `held` on the device as the scan compared with the one shown, whole, waiting for
    /// each of its slabs. It must fit one texture.
    ///
    /// # Errors
    ///
    /// [`RenderError::NoRoom`] when it does not fit one texture or the device has no room,
    /// and [`RenderError::DeviceLost`] when the device has stopped answering.
    pub fn compare_with(&mut self, held: &Arc<HeldVolume>) -> Result<(), RenderError> {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let room = CardRoom::of(device, None);
        self.second.start(device, Arc::clone(held), &room)?;
        match self.second.upload_whole(device, queue) {
            UploadState::Done => Ok(()),
            UploadState::Failed(why) => Err(why),
            UploadState::Idle | UploadState::Going { .. } => Err(RenderError::NoRoom),
        }
    }

    /// Draw the planes from now on with the scan compared right of the line as `layer` says,
    /// or, with `None`, the scan shown alone.
    pub fn compare_planes(&mut self, layer: Option<SecondLayer>) {
        self.plane.compare(self.second.on_card().zip(layer));
    }

    /// Let go of the scan compared; the bytes the device then holds of it.
    pub fn stop_comparing(&mut self) -> u64 {
        self.plane.compare(None);
        self.second.clear();
        self.second.bytes()
    }
}

#[cfg(test)]
impl HeadlessScene {
    /// As [`HeadlessScene::compare_with`], handing over at most `at_most_bytes` a step, as a
    /// window's frames do; how many steps it took.
    pub(crate) fn compare_paced(&mut self, held: &Arc<HeldVolume>, at_most_bytes: u64) -> usize {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let room = CardRoom::of(device, None);
        self.second
            .start(device, Arc::clone(held), &room)
            .expect("fits");
        let mut steps = 0;
        loop {
            steps += 1;
            match self.second.continue_upload(device, queue, at_most_bytes) {
                UploadState::Done => return steps,
                UploadState::Going { .. } | UploadState::Idle => {
                    assert!(steps < 100_000, "it never ends");
                    std::thread::yield_now();
                }
                UploadState::Failed(why) => panic!("{why}"),
            }
        }
    }
}
