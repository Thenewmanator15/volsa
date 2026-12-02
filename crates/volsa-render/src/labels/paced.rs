//! A label set handed to the graphics device a little each frame, as a volume is: whole
//! slices, no more bytes a step than the step is allowed. The part numbers are held in
//! memory just as the texture stores them, so the thread that draws passes them on and does
//! nothing else to them. Nothing can draw from the labels until the last slice is there: a
//! label set is never shown in part as if it were whole.

use egui_wgpu::wgpu;
use volsa_labels::LabelSet;

use super::LabelsOnDevice;
use crate::lost::{self, RoomWatch};
use crate::upload::{UPLOAD_BYTES_A_FRAME, write_slices};

/// How far handing a label set to the device has got.
pub enum LabelsUploadState {
    /// Some of it is on the device: `done` of `of` bytes. Nothing draws from it yet.
    Going {
        /// Bytes handed over so far.
        done: u64,
        /// Bytes in all.
        of: u64,
    },
    /// All of it is there: the labels to draw from.
    Done(LabelsOnDevice),
    /// The device had no room for it, or stopped answering; what was made is let go.
    Failed,
}

/// A label set on its way to a graphics device. Letting go of it gives the device back what
/// was made for it.
pub struct LabelsUpload {
    /// The labels as the device will hold them, kept here until they are whole.
    coming: LabelsOnDevice,
    /// How many slices have been handed over.
    slices: u32,
}

impl LabelsUpload {
    /// Make room on `device` for `set`, with none of it handed over yet. `None` when the
    /// device has no room for it, a side of it is longer than the device holds, or its
    /// placement cannot be turned round.
    pub fn start(device: &wgpu::Device, set: &LabelSet) -> Option<Self> {
        let coming = LabelsOnDevice::room_for(device, set)?;
        Some(Self { coming, slices: 0 })
    }

    /// Hand the device more of `set`, which must be the set this was started with: whole
    /// slices, at most `at_most_bytes` of them, and one slice at least. Says how far it has
    /// got; with the last slice there, every part is shown solid in its own colour and the
    /// labels are given.
    pub fn carry_on(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        set: &LabelSet,
        at_most_bytes: u64,
    ) -> LabelsUploadState {
        let dims @ [cols, rows, slices] = self.coming.dims;
        let in_a_slice = cols as usize * rows as usize;
        let slice_bytes = (in_a_slice as u64 * 2).max(1);
        if set.dims != dims || set.numbers.len() != in_a_slice * slices as usize {
            return LabelsUploadState::Failed;
        }
        let fit = u32::try_from(at_most_bytes / slice_bytes).unwrap_or(u32::MAX);
        let until = self.slices.saturating_add(fit.max(1)).min(slices);
        let from = self.slices as usize * in_a_slice;
        let Some(part) = set.numbers.get(from..until as usize * in_a_slice) else {
            return LabelsUploadState::Failed;
        };
        // Watched for running out of room, as the volume itself is.
        let room = RoomWatch::on(device);
        write_slices(queue, &self.coming.held.parts, dims, self.slices, part);
        // Sent on its way now, so that the device holds no more than this step's bytes.
        queue.submit(std::iter::empty());
        let answering = lost::poll(device, wgpu::PollType::Poll).is_some();
        if room.ran_out() || !answering {
            return LabelsUploadState::Failed;
        }
        self.slices = until;
        if until < slices {
            return LabelsUploadState::Going {
                done: u64::from(until) * slice_bytes,
                of: u64::from(slices) * slice_bytes,
            };
        }
        self.coming.show_as_given(queue, set);
        LabelsUploadState::Done(self.coming.clone())
    }
}

impl LabelsOnDevice {
    /// Put a label set on a graphics device here and now, every part shown solid in its own
    /// colour: for a device with no window. A window hands it over a little each frame, with
    /// [`LabelsUpload`]. `None` when the device has no room for it, a side of it is longer
    /// than the device holds, or its placement cannot be turned round.
    pub fn put(device: &wgpu::Device, queue: &wgpu::Queue, set: &LabelSet) -> Option<Self> {
        let mut upload = LabelsUpload::start(device, set)?;
        loop {
            match upload.carry_on(device, queue, set, UPLOAD_BYTES_A_FRAME) {
                LabelsUploadState::Going { .. } => {}
                LabelsUploadState::Done(placed) => return Some(placed),
                LabelsUploadState::Failed => return None,
            }
        }
    }
}
