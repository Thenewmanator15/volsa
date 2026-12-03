//! Lining two scans up: how far it has got, what the view says of it, and which scans it is
//! done on.
//!
//! Every scan of one sitting shares one Frame of Reference, and so one placement in the
//! patient. A fit found between two sittings therefore lines up every scan of the one with
//! every scan of the other: it is found once for each pair of sittings, on the pair of their
//! scans most alike (one plane, one kind, like spacing and extent), which need not be the two
//! on the screen. A T1 of one date is then compared with a T2 of another lined up by the fit
//! found on their two dates' matching scans.

use volsa_core::{Affine, FrameOfReference, Patient, SeriesId};

use crate::state::AppState;

/// What is said once Volsa has lined the two up.
pub const LINED_UP: &str = "Lined up by Volsa: turned and moved, not stretched";
/// What is said under that when the match the fit found is fair, not sure.
pub const FAIR: &str = "A fair match: press Line up to see the two as scanned";
/// What is said when Volsa found the two lined up already, as scanned.
pub const ALREADY: &str = "Already lined up as scanned";
/// What is said when Volsa could not line the two up.
pub const COULD_NOT: &str = "Could not line these dates up: shown as scanned";
/// What is said when the fit was found on other scans of the two dates than the two shown.
pub const ELSEWHERE: &str = "Lined up using a matching scan from each date";

/// A fit Volsa found and uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinedUp {
    /// From a point as the sitting of the scan shown places it to the same point as the
    /// sitting of the scan compared places it.
    pub first_to_second: Affine<Patient, Patient>,
    /// Whether the match is fair rather than sure: worth checking by eye.
    pub fair: bool,
    /// Whether the fit was found on other scans of the two dates than the two shown.
    pub elsewhere: bool,
}

/// How far Volsa has got with lining the two scans up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lining {
    /// It has not been asked to.
    Unfitted,
    /// Volsa is lining them up; how far it has got, from 0 to 1.
    Fitting(f32),
    /// Volsa lined them up.
    Fitted(LinedUp),
    /// Volsa found them lined up already: there was nothing to put right.
    Already,
    /// Volsa could not find a good match, and shows them as scanned.
    Failed,
}

/// What a worker found when it lined two scans up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FitFound {
    /// A turn and a move to use, and whether the match is only fair.
    Lined {
        /// From the first scan's patient space to the second's.
        first_to_second: Affine<Patient, Patient>,
        /// Whether the match is fair rather than sure.
        fair: bool,
    },
    /// Nothing to put right: the two lie lined up as scanned.
    Already,
    /// No good match was found.
    Failed,
}

/// A sitting: the scans of one Frame of Reference, or, where the files name none, one scan.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Sitting {
    /// Every scan whose files name this Frame of Reference.
    Frame(FrameOfReference),
    /// One scan whose files name none.
    Alone(SeriesId),
}

/// A fit kept for a pair of sittings while their export is open, so that comparing any two of
/// their scans again does not line them up again.
#[derive(Debug, Clone, PartialEq)]
pub struct Fitted {
    /// The sitting of the scan shown, then that of the scan compared.
    pub sittings: (Sitting, Sitting),
    /// The scans it was found on, one of each sitting.
    pub found_on: (SeriesId, SeriesId),
    /// What was found.
    pub found: FitFound,
}

/// The sitting of a scan.
#[must_use]
pub fn sitting_of(state: &AppState, series: &SeriesId) -> Sitting {
    let frame = state.series(series).and_then(|listed| listed.info.frame);
    frame.map_or_else(|| Sitting::Alone(series.clone()), Sitting::Frame)
}

/// What the view says of the lining up, in lines: how, then any note on it. `same_sitting`
/// says whether the files place the two alike, and `fit_on` whether the person wants the fit.
#[must_use]
pub fn words(lining: Lining, same_sitting: bool, fit_on: bool) -> Vec<String> {
    let said: Vec<String> = match (lining, fit_on) {
        (Lining::Fitting(_), true) => vec![super::LINING_UP.to_owned()],
        (Lining::Fitted(lined), true) => {
            let using = lined.elsewhere.then(|| ELSEWHERE.to_owned());
            let fair = lined.fair.then(|| FAIR.to_owned());
            std::iter::once(LINED_UP.to_owned())
                .chain(using)
                .chain(fair)
                .collect()
        }
        (Lining::Already, true) => vec![ALREADY.to_owned()],
        (Lining::Failed, true) => vec![COULD_NOT.to_owned()],
        _ if same_sitting => vec![super::AS_SCANNED.to_owned()],
        _ => vec![super::NOT_LINED_UP.to_owned()],
    };
    said
}

/// Where the lining up lands once a fit is kept for the two sittings: what was found, and
/// whether it was found on other scans than the two shown.
#[must_use]
pub fn from_kept(kept: &Fitted, shown: (&SeriesId, &SeriesId)) -> Lining {
    match kept.found {
        FitFound::Lined {
            first_to_second,
            fair,
        } => {
            let (on, other) = &kept.found_on;
            Lining::Fitted(LinedUp {
                first_to_second,
                fair,
                elsewhere: (on, other) != shown,
            })
        }
        FitFound::Already => Lining::Already,
        FitFound::Failed => Lining::Failed,
    }
}
