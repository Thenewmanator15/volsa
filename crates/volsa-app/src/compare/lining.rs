//! Lining two scans up: how far it has got, what the view says of it, and which scans it is
//! done on.
//!
//! Every scan of one sitting shares one Frame of Reference, and so one placement as scanned. A
//! fit found between two sittings lines up every scan of the one with every scan of the other:
//! it is found once for each pair of sittings, on the pair of their scans most alike (one
//! plane, one kind, like spacing and extent), which need not be the two on the screen. A phase
//! scan of one date is then compared with any scan of another lined up by the fit found on
//! their two dates' matching scans. The person can move between the scans of one sitting, so
//! two anatomical scans shown are lined up by that fit fine-tuned on them, once it is (see
//! `per_pair`).

use volsa_core::{FrameOfReference, SeriesId};
use volsa_volume::{Guesses, Rigid};

use super::by_hand::{ByHand, who_words};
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
/// What is said where Volsa's checks refused its line-up and it shows the best match it found.
pub const GUESS: &str = "Volsa's best guess, not confirmed: check it";

/// Which of several guesses is shown, counting `at` from 0: "Guess 2 of 3" for `(1, 3)`.
#[must_use]
pub fn guess_count(at: usize, of: usize) -> String {
    format!("Guess {} of {of}", at + 1)
}

/// A fit Volsa found and uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinedUp {
    /// The turn and move from a point as the sitting of the scan shown places it to the same
    /// point as the sitting of the scan compared places it.
    pub rigid: Rigid,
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
    /// Volsa's checks refused its line-up; it shows the best match it found, labelled as a
    /// guess, and the person can step through the others.
    Guessed {
        /// The places Volsa found, best first; never none.
        guesses: Guesses,
        /// Which is shown, counting from 0.
        at: usize,
        /// Whether they were found on other scans of the two dates than the two shown.
        elsewhere: bool,
    },
    /// The person locked a line-up for the two dates: nothing moves it, and Volsa does not
    /// line them up again.
    ByHand(ByHand),
}

/// What a worker found when it lined two scans up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FitFound {
    /// A turn and a move to use, and whether the match is only fair.
    Lined {
        /// From the first scan's patient space to the second's.
        rigid: Rigid,
        /// Whether the match is fair rather than sure.
        fair: bool,
    },
    /// Nothing to put right: the two lie lined up as scanned.
    Already,
    /// No match to use was found; these are the best Volsa found, best first (none where
    /// there was nothing to offer).
    Guessed(Guesses),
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
pub fn words(lining: &Lining, same_sitting: bool, fit_on: bool) -> Vec<String> {
    let said: Vec<String> = match (*lining, fit_on) {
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
        (Lining::ByHand(locked), true) => who_words(locked.who),
        (
            Lining::Guessed {
                guesses,
                at,
                elsewhere,
            },
            true,
        ) => {
            let count = (guesses.len() > 1).then(|| guess_count(at, guesses.len()));
            let using = elsewhere.then(|| ELSEWHERE.to_owned());
            std::iter::once(GUESS.to_owned())
                .chain(count)
                .chain(using)
                .collect()
        }
        _ if same_sitting => vec![super::AS_SCANNED.to_owned()],
        _ => vec![super::NOT_LINED_UP.to_owned()],
    };
    said
}

/// Where the lining up lands once a fit is kept for the two sittings: what was found, and
/// whether it was found on other scans than the two shown.
#[must_use]
pub fn from_kept(kept: &Fitted, shown: (&SeriesId, &SeriesId)) -> Lining {
    let (on, other) = &kept.found_on;
    let elsewhere = (on, other) != shown;
    match kept.found {
        FitFound::Lined { rigid, fair } => Lining::Fitted(LinedUp {
            rigid,
            fair,
            elsewhere,
        }),
        FitFound::Already => Lining::Already,
        FitFound::Guessed(guesses) if !guesses.is_empty() => Lining::Guessed {
            guesses,
            at: 0,
            elsewhere,
        },
        FitFound::Guessed(_) | FitFound::Failed => Lining::Failed,
    }
}
