//! Whether what a fit found is to be used.

use super::{
    Fit, FitOutcome, LEAST_COVERED, LEAST_GAIN, LEAST_LIKENESS, LEAST_STANDOUT, STILL_MM, Unfit,
};

/// Whether a fit that moves the first scan's corners at most `moved` millimetres is to be used;
/// one `rivalled` by another far from it nearly as alike (see [`super::RIVAL_SHARE`]) is not.
pub(super) fn verdict(found: Fit, moved: f64, rivalled: bool) -> FitOutcome {
    let why = if found.covered < LEAST_COVERED {
        Unfit::LittleOverlap
    } else if found.after < LEAST_LIKENESS {
        Unfit::Unlike
    } else if found.standout < LEAST_STANDOUT || rivalled {
        Unfit::NoPeak
    } else if found.gain() >= LEAST_GAIN {
        return FitOutcome::Fitted(found);
    } else if moved <= STILL_MM {
        // The scans match, and the fit hardly moves them for nothing: they were lined up
        // already, and are not moved by what is only roughness.
        return FitOutcome::AsScanned(found);
    } else {
        Unfit::NotBetter
    };
    FitOutcome::Failed { found, why }
}
