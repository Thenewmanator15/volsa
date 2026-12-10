//! Lining the scan compared up by hand: the person drags it to about the right place, Volsa
//! fine-tunes from there if asked, and the person locks it. Every step is six numbers: nothing
//! here reads a scan or waits on the card.

use volsa_core::{Affine, Patient, SeriesId};
use volsa_volume::Rigid;

use super::lining::{ELSEWHERE, FAIR};

mod locked;
pub(super) mod why;
#[cfg(test)]
pub use locked::{BY_HAND, GUESS_LOCKED, VOLSA_LOCKED};
pub use locked::{ByHand, Locked, locked_for, who_words};
#[cfg(test)]
pub use why::{FINE_TUNE_NEEDS, TUNING_NOW};
pub use why::{
    why_not_adjust, why_not_cancel, why_not_forget, why_not_lock, why_not_switch, why_not_tune,
    why_not_undo, why_not_unlock, why_not_while_adjusting,
};

/// What the view says while the person lines the two up by hand.
pub const ADJUSTING: &str = "Lining up by hand: drag to move, Shift+drag to turn";

/// What the view says while Volsa fine-tunes a line-up by hand.
pub const FINE_TUNING: &str = "Fine-tuning";
/// What it says once Volsa's checks passed what it fine-tuned.
pub const FINE_TUNED: &str = "Lined up by hand, fine-tuned by Volsa";
/// What it says when Volsa's checks refused what it fine-tuned.
pub const NOT_CONFIRMED: &str = "Volsa could not confirm this: lined up by hand";

/// The most steps of one go that Undo can take back: the oldest are let go of first.
pub const MOST_STEPS: usize = 100;

/// One step of lining up by hand, worked out from the view by the pointer or a key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HandStep {
    /// Carry the scan compared this far, in millimetres, in the patient of the scan shown.
    Move {
        /// How far along the patient's x, y and z.
        mm: [f64; 3],
    },
    /// Carry it round `axis`, a unit vector, by the right-hand rule about the point `about` of
    /// the patient of the scan shown, by `degrees`.
    Turn {
        /// The point turned about.
        about: [f64; 3],
        /// The axis, of unit length.
        axis: [f64; 3],
        /// How far, in degrees.
        degrees: f64,
    },
}

/// Who lined the two up, as the view says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// The person, by hand.
    Hand,
    /// The person, then Volsa fine-tuned it and its checks passed; `fair` where the match is
    /// fair rather than sure.
    FineTuned {
        /// Whether the match is fair rather than sure.
        fair: bool,
    },
    /// Volsa's best guess, kept as it was.
    Guess,
    /// Volsa's own line-up, kept as it was.
    Volsa,
}

/// Where Volsa's fine-tune of this go has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tuning {
    /// A worker is fine-tuning it.
    Running,
    /// Volsa's checks passed: the scan was moved to what it found.
    Confirmed {
        /// Whether the match is fair rather than sure.
        fair: bool,
        /// Whether it was found on other scans of the two dates than the two shown.
        elsewhere: bool,
    },
    /// Volsa's checks refused what it found: the scan stays where the person put it.
    Refused,
}

/// What a worker found when it fine-tuned a placement: a person's, or the dates' fit on two
/// scans shown (see [`super::TunedPair`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tuned {
    /// Confirmed: the placement to use instead, and whether the match is only fair.
    Confirmed {
        /// The turn and move found.
        rigid: Rigid,
        /// Whether the match is fair rather than sure.
        fair: bool,
    },
    /// Volsa's checks refused it.
    Refused,
}

/// A go of lining up by hand in one view.
#[derive(Debug, Clone, PartialEq)]
pub struct Adjusting {
    /// The placement shown when the go began: Cancel goes back to it.
    pub began: Rigid,
    /// Who lined it up as it began, where anyone had.
    pub began_who: Option<Who>,
    /// Whether the switch was on when the go began: Cancel puts it back.
    pub fit_was: bool,
    /// The placement now.
    pub placement: Rigid,
    /// The placements before each drag or key of this go, oldest first, for Undo.
    pub steps: Vec<Rigid>,
    /// Where Volsa's fine-tune has got, if it was asked.
    pub tuning: Option<Tuning>,
}

/// Something done while lining up by hand, by the person or by a worker.
#[derive(Debug, Clone, PartialEq)]
pub enum HandAction {
    /// Begin lining up by hand in this view, from what is shown.
    Begin(usize),
    /// A step of a drag or a key.
    Step {
        /// Which viewport.
        viewport: usize,
        /// The step.
        step: HandStep,
        /// Whether it begins a drag or is a key: Undo takes back to before it.
        starts: bool,
    },
    /// Take back the last drag or key.
    Undo(usize),
    /// Put the scan back as it was before the go, and end it.
    Cancel(usize),
    /// Ask Volsa to fine-tune from the placement now.
    FineTune(usize),
    /// What a worker found when it fine-tuned.
    Tuned {
        /// The scan of the sitting of the scan shown it was found on.
        of: SeriesId,
        /// The scan of the sitting of the scan compared it was found on.
        with: SeriesId,
        /// The placement it was asked to fine-tune from: only the go still there takes it.
        from: Rigid,
        /// What it found.
        found: Tuned,
    },
    /// Keep the line-up as it is.
    Lock(usize),
    /// Forget the line-up by hand and go back to Volsa's.
    Forget(usize),
    /// Begin lining up by hand again from the line-up locked.
    Unlock(usize),
}

/// What the view says of a go: that it is lining up by hand, then how Volsa's fine-tune went.
#[must_use]
pub fn go_words(go: &Adjusting) -> Vec<String> {
    let mut said = vec![ADJUSTING.to_owned()];
    match go.tuning {
        Some(Tuning::Running) => said.push(FINE_TUNING.to_owned()),
        Some(Tuning::Confirmed { fair, elsewhere }) => {
            said.push(FINE_TUNED.to_owned());
            said.extend(elsewhere.then(|| ELSEWHERE.to_owned()));
            said.extend(fair.then(|| FAIR.to_owned()));
        }
        Some(Tuning::Refused) => said.push(NOT_CONFIRMED.to_owned()),
        None => {}
    }
    said
}

/// The placement after `step`: what was shown at a point is shown where the step carries it.
/// The new map undoes the step, then makes the old one; it keeps the old point turned about.
/// A step that is not a number leaves the placement as it was.
#[must_use]
pub fn stepped(placement: &Rigid, step: &HandStep) -> Rigid {
    let undo: Affine<Patient, Patient> = match *step {
        HandStep::Move { mm: [x, y, z] } => Affine::from_columns(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [-x, -y, -z],
        ),
        HandStep::Turn {
            about,
            axis,
            degrees,
        } => turned_about(about, axis, -degrees),
    };
    let map = undo.then(&placement.first_to_second());
    let finite = map.columns().iter().flatten().all(|v| v.is_finite())
        && map.origin().iter().all(|v| v.is_finite());
    finite
        .then(|| Rigid::from_affine(&map, placement.about))
        .flatten()
        .unwrap_or(*placement)
}

/// The turn by `degrees` about the unit `axis` through `about`, by the right-hand rule
/// (Rodrigues' formula).
fn turned_about(about: [f64; 3], axis: [f64; 3], degrees: f64) -> Affine<Patient, Patient> {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [kx, ky, kz] = axis;
    let column = |e: [f64; 3]| -> [f64; 3] {
        let [ex, ey, ez] = e;
        let along = kx * ex + ky * ey + kz * ez;
        let cross = [ky * ez - kz * ey, kz * ex - kx * ez, kx * ey - ky * ex];
        let mut out = [0.0; 3];
        for (((o, e), c), k) in out.iter_mut().zip(e).zip(cross).zip(axis) {
            *o = e * cos + c * sin + k * along * (1.0 - cos);
        }
        out
    };
    let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(column);
    let [ax, ay, az] = about;
    let turned = [
        x[0] * ax + y[0] * ay + z[0] * az,
        x[1] * ax + y[1] * ay + z[1] * az,
        x[2] * ax + y[2] * ay + z[2] * az,
    ];
    let origin = [ax - turned[0], ay - turned[1], az - turned[2]];
    Affine::from_columns(x, y, z, origin)
}

#[cfg(test)]
mod tests;
