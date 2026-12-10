//! Comparing two scans in one slice view: the scan shown left of a line the person drags, and
//! another, often of another day, right of it, at the same place in the patient.
//!
//! What is said of the two scans in the window says how they look and how they were lined up,
//! never that anything in them differs: Volsa compares how two scans look and finds nothing.

use volsa_core::{Affine, Patient, SeriesId, SeriesInfo, StudyInfo, WindowLevel};
use volsa_volume::Rigid;

use crate::state::AppState;

mod by_hand;
mod lining;
mod pairs;
mod per_pair;
#[cfg(test)]
mod said;
#[cfg(test)]
pub(crate) use by_hand::{
    ADJUSTING, BY_HAND, FINE_TUNE_NEEDS, FINE_TUNED, FINE_TUNING, GUESS_LOCKED, NOT_CONFIRMED,
    TUNING_NOW, VOLSA_LOCKED,
};
pub use by_hand::{
    Adjusting, ByHand, HandAction, HandStep, Locked, MOST_STEPS, Tuned, Tuning, Who, locked_for,
    stepped, why_not_adjust, why_not_cancel, why_not_forget, why_not_lock, why_not_switch,
    why_not_tune, why_not_undo, why_not_unlock, why_not_while_adjusting,
};
#[cfg(test)]
pub(crate) use lining::guess_count;
#[cfg(test)]
pub(crate) use lining::{ALREADY, COULD_NOT, ELSEWHERE, FAIR, LINED_UP, LinedUp};
pub use lining::{FitFound, Fitted, GUESS, Lining, Sitting, from_kept, sitting_of};
pub use pairs::pairs_to_fit;
pub use per_pair::{TunedPair, pairs_to_tune, shows_the_fit, to_tune, tuned_for, with_tuned};
#[cfg(test)]
pub(crate) use said::SAID;

/// Where the line starts: half and half.
pub const HALF: f32 = 0.5;
/// How far Alt with an arrow key moves the line, as a share of the view's width.
pub const NUDGE: f32 = 0.05;

/// What is said when the two scans' files say they were made in one sitting.
pub const AS_SCANNED: &str = "As scanned";
/// What is said while two scans of different sittings are shown as they were scanned.
pub const NOT_LINED_UP: &str = "Shown as scanned, not lined up";
/// What is said while Volsa lines the two up.
pub const LINING_UP: &str = "Lining these up";
/// What is said when the scan compared is held at half its detail to fit the graphics card.
pub const HALF_DETAIL: &str = "at half detail";
/// What is said when the files of the two scans name two people.
pub const TWO_PEOPLE: &str = "The files name two different people";
/// What is said while the scan to compare with is read.
pub const READING: &str = "Reading the scan to compare with";
/// What a value read under the pointer right of the line says of itself.
pub const RIGHT_OF_THE_LINE: &str = "scan compared";
/// What is said when a measurement is begun or finished right of the line, over the scan
/// compared: the tools measure the scan shown alone.
pub const MEASURE_LEFT: &str = "Only the scan left of the line is measured: nothing was added. \
                                To measure the other scan, show it on its own.";

/// Why a scan cannot be compared, in sentences.
const NOTHING_SHOWN: &str = "Show a scan in this view to compare it with another.";
const STILL_READING: &str = "Wait until the scans have been read: one may hold more slices.";
const CHOOSE_THIS_VIEW: &str =
    "Choose this view first: the scan compared is drawn in the view chosen.";
const REDUCED: &str =
    "This scan is held at reduced detail on this graphics card, so it cannot be compared.";
const NO_OTHER: &str = "There is no other scan here to compare this one with.";
const IN_COLOUR: &str = "A picture stored in colour cannot be compared.";
const ONE_OF_SEVERAL: &str = "One volume of a series that holds several cannot be compared yet.";
const NOT_PLACED: &str =
    "This scan does not say where it lies in the body, so it cannot be compared.";
/// What each side is called in its top corner: by the dates of the two scans, or, where the
/// files do not tell them apart by date, by which side it is.
pub const OLDER: &str = "Older scan";
pub const NEWER: &str = "Newer scan";
pub const SHOWN: &str = "Scan shown";
pub const COMPARED: &str = "Scan compared";

/// How far the scan compared has got to the graphics card.
#[derive(Debug, Clone, PartialEq)]
pub enum Readiness {
    /// It is being read: `done` of `of` slices.
    Reading {
        /// Slices read.
        done: usize,
        /// Slices in all.
        of: usize,
    },
    /// A worker has it ready for the card, halved this many times to fit.
    Ready {
        /// How many times it was halved, each way.
        halved: u32,
    },
    /// It cannot be compared, for the reason given in a sentence.
    Failed(String),
}

/// What a slice view compares its scan with.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four switches of one comparison, each set apart from the others"
)]
pub struct Comparing {
    /// The scan shown, left of the line: the comparison ends when the view shows another.
    pub of: SeriesId,
    /// The scan compared, right of the line.
    pub with: SeriesId,
    /// Its window, its own: brightness and contrast are each scan's.
    pub wl: WindowLevel,
    /// Whether that window is still to be chosen by Volsa, from the first of its slices read.
    pub wl_pending: bool,
    /// Where the line is, as a share of the view's width from its left.
    pub line: f32,
    /// Whether the person last pointed at the right of the line: what the View tab's buttons
    /// then change is the scan compared's.
    pub right_last: bool,
    /// Whether the two scans' files give one Frame of Reference: one sitting's, so that they
    /// share the patient's coordinates.
    pub same_sitting: bool,
    /// Whether Volsa's lining up is to be used.
    pub fit_on: bool,
    /// How the two are lined up.
    pub lining: Lining,
    /// How far the scan compared has got.
    pub ready: Readiness,
    /// A go of lining up by hand, while there is one.
    pub hand: Option<Adjusting>,
}

/// Something done to a comparison, by the person or by a worker.
#[derive(Debug, Clone, PartialEq)]
pub enum CompareAction {
    /// Compare the scan a slice view shows with another.
    Start {
        /// Which viewport.
        viewport: usize,
        /// The scan to compare it with.
        with: SeriesId,
    },
    /// Stop comparing in a slice view: it shows its scan alone again.
    Stop(usize),
    /// Put the line at this share of the view's width.
    Line {
        /// Which viewport.
        viewport: usize,
        /// From 0 at the left to 1 at the right.
        at: f32,
    },
    /// Move the line by this share of the view's width.
    Nudge {
        /// Which viewport.
        viewport: usize,
        /// Less than none moves it left.
        by: f32,
    },
    /// Show all of the scan shown, then all of the scan compared, then half and half.
    Flick(usize),
    /// The pointer is over one side of the line.
    Side {
        /// Which viewport.
        viewport: usize,
        /// Whether it is the right, the scan compared's.
        right: bool,
    },
    /// Switch Volsa's lining up off, or on.
    ToggleFit(usize),
    /// Show the next of Volsa's guesses, round to the best again after the last.
    NextGuess(usize),
    /// Lining up by hand.
    Hand(HandAction),
    /// How far a worker has read the scan compared.
    Progress {
        /// The scan.
        series: SeriesId,
        /// Slices read.
        done: usize,
        /// Slices in all.
        of: usize,
    },
    /// A worker has the scan compared ready for the card.
    Ready {
        /// The scan.
        series: SeriesId,
        /// How many times it was halved to fit.
        halved: u32,
    },
    /// The scan compared cannot be read for comparing; the sentence says why.
    Failed {
        /// The scan.
        series: SeriesId,
        /// Why, in plain words.
        reason: String,
    },
    /// The graphics card has no room for the scan compared beside the scan shown.
    NoRoom,
    /// How far a worker has got with lining the scan compared up, from 0 to 1.
    Fitting {
        /// The scan compared.
        series: SeriesId,
        /// How far, from 0 to 1.
        done: f32,
    },
    /// A worker has lined up two scans of two sittings, or could not.
    Fitted {
        /// The scan of the sitting of the scan shown it was found on.
        of: SeriesId,
        /// The scan of the sitting of the scan compared it was found on.
        with: SeriesId,
        /// What was found.
        found: FitFound,
    },
    /// A worker has fine-tuned the dates' fit on two scans shown, or could not.
    PairTuned {
        /// The scan shown.
        of: SeriesId,
        /// The scan compared.
        with: SeriesId,
        /// The dates' fit it began from.
        from: Rigid,
        /// What it found.
        found: Tuned,
    },
}

/// Why the scan a viewport shows cannot be compared, in a sentence; `None` when it can.
#[must_use]
pub fn why_not(state: &AppState, viewport: usize) -> Option<&'static str> {
    let Some(info) = state.shown_info(viewport) else {
        return Some(NOTHING_SHOWN);
    };
    if state.opening.underway || state.besides.added_onto.is_some() {
        return Some(STILL_READING);
    }
    if let Some(why) = cannot_be_compared(info) {
        return Some(why);
    }
    let shown = state.viewports.get(viewport)?.series.as_ref();
    if state.scene.series.as_ref() != shown {
        return Some(CHOOSE_THIS_VIEW);
    }
    if state.scene.halved > 0 {
        return Some(REDUCED);
    }
    let others = state.index.as_ref().map_or(0, |index| {
        let can = |listed: &&volsa_dicom::IndexedSeries| {
            Some(&listed.info.id) != shown && cannot_be_compared(&listed.info).is_none()
        };
        index.series.iter().filter(can).count()
    });
    (others == 0).then_some(NO_OTHER)
}

/// Why a scan cannot be either of the two compared; `None` when it can be.
#[must_use]
pub fn cannot_be_compared(info: &SeriesInfo) -> Option<&'static str> {
    if info.colour {
        Some(IN_COLOUR)
    } else if info.set.is_some() {
        Some(ONE_OF_SEVERAL)
    } else if info.voxel_to_patient.is_none() || info.slices < 2 {
        Some(NOT_PLACED)
    } else {
        None
    }
}

/// The scan to compare the scan viewport `at` shows with, when none is named: one of another
/// study, of the same plane and the same kind as its plain name says, before any other; the
/// first listed of the best. `None` when there is none.
#[must_use]
pub fn other_to_compare(state: &AppState, at: usize) -> Option<SeriesId> {
    let shown = state.viewports.get(at)?.series.as_ref()?;
    let info = &state.series(shown)?.info;
    let (name, study) = (crate::naming::plain_name(info), study_of(state, shown)?);
    let others = state
        .index
        .as_ref()?
        .series
        .iter()
        .map(|listed| &listed.info);
    let others: Vec<&SeriesInfo> = others
        .filter(|other| other.id != *shown && cannot_be_compared(other).is_none())
        .collect();
    let elsewhere =
        |other: &&&SeriesInfo| study_of(state, &other.id).is_some_and(|it| it.id != study.id);
    // Of another date first, then of one plane, then of one kind as the plain names say.
    let rank = |other: &&SeriesInfo| {
        let plane = other.scan.plane.is_some() && other.scan.plane == info.scan.plane;
        let kind = crate::naming::plain_name(other) == name;
        (elsewhere(&other), plane, kind)
    };
    let best = others.iter().rev().max_by_key(|other| rank(other));
    best.map(|other| other.id.clone())
}

/// The study a series is in.
#[must_use]
pub fn study_of<'a>(state: &'a AppState, series: &SeriesId) -> Option<&'a StudyInfo> {
    let index = state.index.as_ref()?;
    let holds = |study: &&StudyInfo| study.series.iter().any(|info| info.id == *series);
    index.studies.iter().find(holds)
}

/// Whether the files of two scans name two different people, as the list of scans tells
/// people apart.
#[must_use]
pub fn two_people(state: &AppState, one: &SeriesId, other: &SeriesId) -> bool {
    match (study_of(state, one), study_of(state, other)) {
        (Some(one), Some(other)) => !crate::people::one_person(one, other),
        _ => false,
    }
}

/// Whether two scans' files give one Frame of Reference, and so share the patient's
/// coordinates: one that gives none shares them with nothing.
#[must_use]
pub fn one_sitting(state: &AppState, one: &SeriesId, other: &SeriesId) -> bool {
    let frame = |series| state.series(series).and_then(|listed| listed.info.frame);
    matches!((frame(one), frame(other)), (Some(one), Some(other)) if one == other)
}

impl Comparing {
    /// What the view says of how the two scans are lined up, in lines.
    #[must_use]
    pub fn lining_words(&self) -> Vec<String> {
        if let Some(go) = &self.hand {
            return by_hand::go_words(go);
        }
        lining::words(&self.lining, self.same_sitting, self.fit_on)
    }

    /// The turn and move the scan compared is shown with: the go by hand's while there is one,
    /// or Volsa's line-up or the guess shown when the switch is on; `None` while the two are
    /// shown as scanned.
    #[must_use]
    pub fn placement(&self) -> Option<Rigid> {
        if let Some(go) = &self.hand {
            return Some(go.placement);
        }
        match (self.lining, self.fit_on) {
            (Lining::Fitted(lined), true) => Some(lined.rigid),
            (Lining::Guessed { guesses, at, .. }, true) => guesses.get(at).map(|g| g.rigid),
            (Lining::ByHand(locked), true) => Some(locked.placement),
            _ => None,
        }
    }

    /// From a point as the scan shown places it to the same point as the scan compared
    /// places it: the placement shown, and otherwise the files' own placement.
    #[must_use]
    pub fn lined_up(&self) -> Affine<Patient, Patient> {
        self.placement()
            .map_or_else(Affine::identity, |rigid| rigid.first_to_second())
    }

    /// Whether the scan compared is held at less than its whole detail.
    #[must_use]
    pub fn halved(&self) -> bool {
        matches!(self.ready, Readiness::Ready { halved } if halved > 0)
    }
}

impl AppState {
    /// The comparison a viewport shows, if it shows one.
    #[must_use]
    pub fn comparing(&self, viewport: usize) -> Option<&Comparing> {
        self.viewports.get(viewport)?.compare.as_deref()
    }

    /// The scan whose colours the View tab's buttons change in a viewport: the scan compared
    /// when the person last pointed right of the line, and otherwise the scan shown.
    #[must_use]
    pub fn colour_target(&self, viewport: usize) -> Option<&SeriesId> {
        match self.comparing(viewport) {
            Some(comparing) if comparing.right_last => Some(&comparing.with),
            _ => self.coloured_series(viewport),
        }
    }

    /// The viewport that compares two scans, and its comparison: there is one at most.
    #[must_use]
    pub fn compared(&self) -> Option<(usize, &Comparing)> {
        (0..self.viewports.len()).find_map(|at| self.comparing(at).map(|it| (at, it)))
    }
}

#[cfg(test)]
mod tests;
