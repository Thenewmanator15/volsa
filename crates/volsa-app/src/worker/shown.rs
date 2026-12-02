//! The preset windows of a slice, worked out when it is shown when nothing said them as it
//! was decoded: slices read out of a volume, and slices a volume put by in the frame cache.
//! Working them out for every slice decoded for a volume cost more than decoding it did.
//! Those of a kept volume's slices are remembered, so that a step back to a slice already seen
//! works nothing out, and a slice stepped past before a worker got to it is passed over.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use volsa_core::{HeldVolume, SeriesId};
use volsa_dicom::Frame;
use volsa_volume::preset_windows;

use super::{Shared, Workers, lock};
use crate::action::Action;
use crate::state::PresetWindows;

/// What the workers keep of the windows of the slices shown.
#[derive(Default)]
pub(super) struct Kit {
    /// The windows worked out so far for slices of the volume kept.
    remembered: Mutex<Remembered>,
    /// How many times the windows of a slice have been asked for: each a step newer.
    asked: AtomicU64,
    /// The slice each viewport shows now, once the session has said.
    shown: Mutex<Option<Vec<(SeriesId, usize)>>>,
    /// How many times windows have been worked out, which the tests count.
    #[cfg(test)]
    pub(super) worked_out: std::sync::atomic::AtomicUsize,
}

/// The windows of the slices of one volume, by slice.
#[derive(Default)]
struct Remembered {
    /// The very volume they are of: another, even of the same series, holds other values.
    of: Weak<HeldVolume>,
    windows: HashMap<usize, PresetWindows>,
}

impl Kit {
    /// The windows remembered for a slice of this very volume.
    fn remembered(&self, volume: &Arc<HeldVolume>, slice: usize) -> Option<PresetWindows> {
        let kept = lock(&self.remembered);
        let its_own = Weak::ptr_eq(&kept.of, &Arc::downgrade(volume));
        kept.windows.get(&slice).copied().filter(|_| its_own)
    }

    /// Remember the windows of a slice of a volume, letting go of those of any other volume.
    fn remember(&self, volume: &Arc<HeldVolume>, slice: usize, windows: PresetWindows) {
        let mut kept = lock(&self.remembered);
        let of = Arc::downgrade(volume);
        if !Weak::ptr_eq(&kept.of, &of) {
            *kept = Remembered {
                of,
                windows: HashMap::new(),
            };
        }
        kept.windows.insert(slice, windows);
    }

    /// Whether the windows asked for by ask `number` are no longer worth working out: a newer
    /// step has been asked for since, and no viewport shows the slice any more. While the
    /// session has not said what is shown, nothing is taken to be stale.
    pub(super) fn is_stale(&self, number: u64, series: &SeriesId, slice: usize) -> bool {
        let overtaken = self.asked.load(Ordering::SeqCst) != number;
        let shown = lock(&self.shown);
        let in_sight = |shown: &Vec<(SeriesId, usize)>| {
            let mut shown = shown.iter();
            shown.any(|(of, at)| of == series && *at == slice)
        };
        overtaken && shown.as_ref().is_some_and(|shown| !in_sight(shown))
    }
}

impl Workers {
    /// Say which slice each viewport shows now. Windows asked for a slice that none shows
    /// any more, and that a newer step has overtaken, are not worked out.
    pub fn showing(&self, shown: Vec<(SeriesId, usize)>) {
        *lock(&self.shared.windows.shown) = Some(shown);
    }

    /// Say, from a worker, that a slice about to be shown is ready, with its preset windows,
    /// when nothing has said so: a slice of the series' volume, if that is the one kept, or
    /// one the frame cache holds unannounced. The windows of a kept volume's slice that were
    /// worked out before are said again as they were, at once. True when the series is held as
    /// a volume, so that nothing of it is to be decoded.
    pub(super) fn say_windows(&self, series: &SeriesId, slice: usize) -> bool {
        let volume = lock(&self.shared.volumes).get(series);
        let held = volume.is_some();
        // Wherever both are locked, the store is locked first; here it is let go first.
        let frame = if held {
            None
        } else {
            lock(&self.shared.cache).take_unannounced(series, slice)
        };
        if volume.is_none() && frame.is_none() {
            return held;
        }
        let kit = &self.shared.windows;
        let seen = volume.as_ref().and_then(|of| kit.remembered(of, slice));
        if let Some(windows) = seen {
            let series = series.clone();
            self.shared.report(Action::FrameReady {
                series,
                slice,
                windows,
            });
            return held;
        }
        let number = kit.asked.fetch_add(1, Ordering::SeqCst) + 1;
        let (shared, series) = (Arc::clone(&self.shared), series.clone());
        self.spawn(move || shared.work_out_windows((volume, frame), (series, slice), number));
        held
    }
}

impl Shared {
    /// Work out the windows of a slice, of the volume kept or of a frame, remember those of a
    /// volume's slice, and say the slice is ready. A volume's slice that ask `number` asked
    /// for is passed over when it has gone stale meanwhile; a frame's never is, the cache
    /// having been told its windows are on their way.
    pub(super) fn work_out_windows(
        &self,
        (volume, frame): (Option<Arc<HeldVolume>>, Option<Arc<Frame>>),
        (series, slice): (SeriesId, usize),
        number: u64,
    ) {
        if volume.is_some() && self.windows.is_stale(number, &series, slice) {
            return;
        }
        let values = match (&volume, &frame) {
            (Some(volume), _) => u32::try_from(slice)
                .ok()
                .and_then(|at| volume.slice_values(at))
                .map(Cow::Owned),
            (None, Some(frame)) => Some(frame.values.floats()),
            (None, None) => None,
        };
        let Some(values) = values else {
            return;
        };
        let windows = preset_windows(&values);
        #[cfg(test)]
        self.windows.worked_out.fetch_add(1, Ordering::SeqCst);
        if let Some(volume) = &volume {
            self.windows.remember(volume, slice, windows);
        }
        self.report(Action::FrameReady {
            series,
            slice,
            windows,
        });
    }
}

#[cfg(test)]
mod tests;
