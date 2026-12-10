//! Fine-tuning the dates' fit on the two scans shown.
//!
//! The scans of one sitting share a Frame of Reference, but the person in them can move
//! between one scan and the next: on public scans of five people the head moved 0.7 to 6.3 mm
//! (at the corners of a 180 mm box) between the T1 and the T2 of one visit. The dates' fit,
//! found on one pair of their scans, is then a few millimetres off for another pair. So where
//! the two scans shown are both anatomical, and not the pair the fit was found on, a worker
//! fine-tunes the dates' fit on them, starting from it; what it confirms is kept for the two
//! while the export is open and used in place of the dates' fit. The dates' fit is shown
//! meanwhile, and stays where the fine-tune is refused. Every other scan, whose brightness
//! says little of where the head lies, rides on the dates' fit as before.

use volsa_core::SeriesId;
use volsa_volume::Rigid;

use super::by_hand::Tuned;
use super::lining::{FitFound, Fitted, LinedUp, Lining};
use super::pairs::{MOST_PAIRS, anatomical, pairs_to_fit};
use crate::state::AppState;

/// A fine-tune of the dates' fit on two scans shown, kept while the export is open.
#[derive(Debug, Clone, PartialEq)]
pub struct TunedPair {
    /// The scan shown, then the scan compared.
    pub pair: (SeriesId, SeriesId),
    /// The dates' fit it began from: it stands for that fit alone.
    pub from: Rigid,
    /// What it found.
    pub found: Tuned,
}

/// The dates' fit to fine-tune on the two scans `shown`, when they are to be: both are
/// anatomical, the fit `kept` for their dates is one to use (turned and moved, or nothing to
/// put right), and it was found on other scans than these.
#[must_use]
pub fn to_tune(state: &AppState, kept: &Fitted, shown: (&SeriesId, &SeriesId)) -> Option<Rigid> {
    let rigid = match kept.found {
        FitFound::Lined { rigid, .. } => rigid,
        FitFound::Already => Rigid::NONE,
        FitFound::Guessed(_) | FitFound::Failed => return None,
    };
    let (on, other) = &kept.found_on;
    let tuned_on = (on, other) != shown && both_anatomical(state, shown);
    tuned_on.then_some(rigid)
}

/// Whether the two scans `shown` are both of the kinds a fit is found on.
#[must_use]
fn both_anatomical(state: &AppState, shown: (&SeriesId, &SeriesId)) -> bool {
    let anatomical = |series: &SeriesId| {
        state
            .series(series)
            .is_some_and(|listed| anatomical(&listed.info).is_some())
    };
    anatomical(shown.0) && anatomical(shown.1)
}

/// Whether the lining up shown is the dates' fit `from`, as a fine-tune of it on the two
/// shown would replace it.
#[must_use]
pub fn shows_the_fit(lining: &Lining, from: &Rigid) -> bool {
    match lining {
        Lining::Fitted(lined) => lined.rigid == *from,
        Lining::Already => *from == Rigid::NONE,
        _ => false,
    }
}

/// What a fine-tune of `from` on the two scans `shown` found, if it is done.
#[must_use]
pub fn tuned_for(state: &AppState, shown: (&SeriesId, &SeriesId), from: &Rigid) -> Option<Tuned> {
    let kept = state
        .besides
        .tuned
        .iter()
        .find(|kept| (&kept.pair.0, &kept.pair.1) == shown && kept.from == *from);
    kept.map(|kept| kept.found)
}

/// The lining up with a fine-tune's answer: what it confirmed, found on the two shown, in
/// place of the dates' fit `lining`; the dates' fit where it was refused.
#[must_use]
pub fn with_tuned(lining: &Lining, found: Tuned) -> Lining {
    match found {
        Tuned::Confirmed { rigid, .. } if rigid == Rigid::NONE => Lining::Already,
        Tuned::Confirmed { rigid, fair } => Lining::Fitted(LinedUp {
            rigid,
            fair,
            elsewhere: false,
        }),
        Tuned::Refused => *lining,
    }
}

/// The pairs a fine-tune by hand of `of` against `with` searches on, in the order they are
/// tried: the two shown first, where both are anatomical, as Volsa's own line-up of them is
/// fine-tuned on them; then the dates' pairs, as [`pairs_to_fit`] gives them.
#[must_use]
pub fn pairs_to_tune(
    state: &AppState,
    of: &SeriesId,
    with: &SeriesId,
) -> Vec<(SeriesId, SeriesId)> {
    let mut pairs = pairs_to_fit(state, of, with);
    if both_anatomical(state, (of, with)) {
        pairs.retain(|pair| (&pair.0, &pair.1) != (of, with));
        pairs.insert(0, (of.clone(), with.clone()));
        pairs.truncate(MOST_PAIRS);
    }
    pairs
}
