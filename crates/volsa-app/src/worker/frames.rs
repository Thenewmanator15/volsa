//! Decoding the slices a viewport asks for, and saying each is ready with its windows.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use volsa_dicom::{Frame, IndexedSeries};
use volsa_volume::preset_windows;

use super::{Batch, Request, Shared, Workers, lock, opened};
use crate::action::Action;

impl Workers {
    /// Show the slice a request is for from the volume being built of its series, if the
    /// slice is already in it: copied out of the volume on a worker, then held and announced
    /// as a decoded slice is, so that no file is read and decoded a second time and the
    /// window's thread reads nothing. Until it arrives the viewport shows that it is loading,
    /// never another slice in its place. False, with nothing done, when no volume of the
    /// series is being built, it does not have the slice yet, or the frame cache has it.
    pub(super) fn shown_from_the_build(
        &self,
        listed: &IndexedSeries,
        request: &Arc<Request>,
    ) -> bool {
        let shared = &self.shared;
        let Some(volume) = shared.underway(request) else {
            return false;
        };
        let (series, around) = (&request.series, request.around);
        let has = |at: &u32| volume.has_slice(*at);
        let Some(slice) = u32::try_from(around).ok().filter(has) else {
            return false;
        };
        if lock(&shared.cache).contains(series, around) {
            return false;
        }
        // Should the volume not give the slice after all, it is decoded as it would have been.
        let decoded = opened::batches(listed, vec![around]);
        let (shared, request) = (Arc::clone(shared), Arc::clone(request));
        self.spawn(move || {
            if !shared.still_wanted(&request) {
                return;
            }
            match crate::cache::held_slice(&volume, slice) {
                Some(frame) => shared.deliver(&request, around, Ok(frame)),
                None => decoded
                    .iter()
                    .for_each(|batch| shared.decode(batch, &request)),
            }
        });
        true
    }
}

impl Shared {
    /// Decode the slices of one batch, in order, unless the request has been overtaken.
    pub(super) fn decode(&self, batch: &Batch, request: &Request) {
        if !self.still_wanted(request) {
            return;
        }
        let Some(file) = self.file_of(batch, request) else {
            return;
        };
        for (slice, frame) in &batch.slices {
            if !self.still_wanted(request) {
                return;
            }
            let decoded = match &file {
                Ok(file) => file.decode(*frame).map_err(|error| error.to_string()),
                Err(error) => Err(error.clone()),
            };
            self.deliver(request, *slice, decoded);
        }
    }

    /// Hold a decoded slice for the viewport and announce it, or announce that it failed.
    fn deliver(&self, request: &Request, slice: usize, decoded: Result<Frame, String>) {
        let series = request.series.clone();
        let report = match decoded {
            Ok(frame) => {
                let windows = preset_windows(&frame.values.floats());
                let frame = Arc::new(frame);
                if !self.hold(
                    &series,
                    slice,
                    frame,
                    (request.around, request.opened),
                    true,
                ) {
                    return;
                }
                Action::FrameReady {
                    series,
                    slice,
                    windows,
                }
            }
            Err(reason) => Action::FrameFailed {
                series,
                slice,
                reason,
            },
        };
        self.report(report);
    }

    /// Whether a request is still the newest for its series, in the source still open.
    pub(super) fn still_wanted(&self, request: &Request) -> bool {
        self.opened.load(Ordering::SeqCst) == request.opened
            && lock(&self.newest).get(&request.series) == Some(&request.number)
    }
}

#[cfg(test)]
mod build_tests;
