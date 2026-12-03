//! Fine-tuning a line-up by hand on a worker: Volsa searches near where the person put the scan
//! compared, on the same pairs of the two dates' scans as its own line-up, and says whether its
//! checks passed.

use volsa_core::SeriesId;
use volsa_dicom::Index;
use volsa_volume::Rigid;

use super::super::Workers;
use crate::compare::{CompareAction, FitFound, HandAction, Tuned};

impl Workers {
    /// Fine-tune the dates of the scans compared from `start` on the first of `pairs` that
    /// can be, as [`Workers::fit_second`] lines them up; given up as it is.
    pub(in crate::worker) fn fine_tune_second(
        &self,
        index: Option<&Index>,
        pairs: &[(SeriesId, SeriesId)],
        start: Rigid,
    ) {
        self.try_pairs(index, pairs, Some(start), move |(of, with), found| {
            let found = tuned(&found);
            let from = start;
            CompareAction::Hand(HandAction::Tuned {
                of,
                with,
                from,
                found,
            })
        });
    }
}

/// What a fine-tune found, in the window's terms: a line-up to use is confirmed.
fn tuned(found: &FitFound) -> Tuned {
    match *found {
        FitFound::Lined { rigid, fair } => Tuned::Confirmed { rigid, fair },
        FitFound::Already => Tuned::Confirmed {
            rigid: Rigid::NONE,
            fair: false,
        },
        FitFound::Guessed(_) | FitFound::Failed => Tuned::Refused,
    }
}
