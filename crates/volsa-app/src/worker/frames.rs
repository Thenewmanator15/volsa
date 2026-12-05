//! Decoding the slices a viewport asks for, and saying each is ready with its windows.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use volsa_dicom::{Frame, IndexedSeries};
use volsa_volume::preset_windows;

use super::{Batch, Request, Shared, Workers, lock, opened, shielded};
use crate::action::Action;

impl Workers {
    /// Decode the slices of a series that are not yet in the cache, those nearest `around`
    /// first, and no more of them than `at_most` or than the cache can hold. None of a series
    /// held as a volume, and one at most of a series whose volume is being built.
    pub(super) fn request_frames(&self, listed: &IndexedSeries, around: usize, at_most: usize) {
        let shared = &self.shared;
        let series = listed.info.id.clone();
        // A held series' slices and windows come from its volume. One whose volume is being
        // built is decoded there once; here only the slice shown, and not even that one when
        // the volume already has it.
        if self.say_windows(&series, around) {
            return;
        }
        let building = lock(&shared.wanted_volume).as_ref() == Some(&series);
        let at_most = if building { at_most.min(1) } else { at_most };
        let number = shared.requests.fetch_add(1, Ordering::SeqCst) + 1;
        lock(&shared.newest).insert(series.clone(), number);
        let request = Arc::new(Request {
            series,
            around,
            opened: shared.opened.load(Ordering::SeqCst),
            number,
        });
        if building && self.shown_from_the_build(listed, &request) {
            return;
        }

        let frame_bytes =
            usize::try_from(listed.info.voxel_count() / listed.slices.len().max(1) as u64)
                .unwrap_or(usize::MAX)
                .saturating_mul(size_of::<f32>());
        let room = (lock(&shared.cache).budget() / frame_bytes.max(1)).max(1);
        let mut nearest: Vec<usize> = (0..listed.slices.len()).collect();
        nearest.sort_by_key(|slice| slice.abs_diff(around));
        nearest.truncate(room.min(at_most));
        let wanted = {
            let cache = lock(&shared.cache);
            nearest
                .into_iter()
                .filter(|slice| !cache.contains(&request.series, *slice))
                .collect()
        };
        let mut batches = opened::batches(listed, wanted).into_iter();
        let Some(first) = batches.next() else {
            return;
        };
        // The file holding the slice being shown is decoded before the others are begun, so
        // that slice is always the first to arrive.
        let shared = Arc::clone(&self.shared);
        self.spawn(move || {
            shared.decode(&first, &request);
            for batch in batches {
                let (shared, request) = (Arc::clone(&shared), Arc::clone(&request));
                rayon::spawn_fifo(move || {
                    shielded(|| shared.decode(&batch, &request));
                });
            }
        });
    }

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
