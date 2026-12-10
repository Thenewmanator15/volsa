//! Fine-tuning on a worker: a line-up by hand, where Volsa searches near where the person put
//! the scan compared, on the same pairs of the two dates' scans as its own line-up; and the
//! dates' fit on the two scans shown, searched near that fit. Each says whether its checks
//! passed.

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
        // Where nothing could be read, the go is told it was refused, so that it waits no more.
        self.try_pairs(index, pairs, Some(start), move |(of, with), found| {
            let found = tuned(&found.unwrap_or(FitFound::Failed));
            let from = start;
            Some(CompareAction::Hand(HandAction::Tuned {
                of,
                with,
                from,
                found,
            }))
        });
    }

    /// Fine-tune the dates' fit `start` on the two scans compared, `of` shown and `with`
    /// compared, from the scans kept; given up as a fit is. Where the two cannot be read,
    /// nothing is said, so that a later comparison asks again rather than keep a refusal.
    pub(in crate::worker) fn tune_pair(
        &self,
        index: Option<&Index>,
        of: SeriesId,
        with: SeriesId,
        start: Rigid,
    ) {
        let pair = [(of, with)];
        self.try_pairs(index, &pair, Some(start), move |(of, with), found| {
            let found = tuned(&found?);
            let from = start;
            Some(CompareAction::PairTuned {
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
