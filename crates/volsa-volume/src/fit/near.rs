//! Fine-tuning a placement made by hand: a narrow search from it alone, judged by the fit's
//! floors and by the person's placement.
//!
//! Mutual information finds the right place only from a start close enough to it. A person
//! dragging the scan by eye in one plane leaves it a few millimetres and degrees off; a search
//! from there, bounded close to it, finds the exact place without wandering off to the far
//! hill that made Volsa's own search fail.

use volsa_core::Grid;

use super::running::{on_own_threads, set_up};
use super::{FitOutcome, FitProgress, Rigid};

/// How far, in degrees about each axis, a fine-tune may turn the scan from where the person
/// left it: about the error of a placement by eye in one plane (whose tilts are not dragged
/// at all), and narrow enough that the search cannot reach a far hill.
pub const NEAR_TURN_DEGREES: f64 = 10.0;

/// How far, in millimetres, a fine-tune may move the middle of what the two scans share from
/// where the person left it: a placement by eye is within a centimetre or so, and the far
/// hills a fit settles on wrongly were found two or more centimetres from the right one.
pub const NEAR_MOVE_MM: f64 = 15.0;

/// Fine-tune `start`, the person's placement of `second` against `first`: search from it
/// alone, within [`NEAR_TURN_DEGREES`] and [`NEAR_MOVE_MM`] of it, coarse to fine as
/// [`super::fit`] does. It is [`FitOutcome::Fitted`] when what it found passes the fit's floors
/// of cover, likeness and standout, stays within its bounds, and leaves the scans at least as
/// alike as `start` does; otherwise [`FitOutcome::Failed`], or [`FitOutcome::GivenUp`] when
/// asked. Run on a worker, on threads of its own, as a fit is.
pub fn fine_tune(
    first: &(impl Grid + ?Sized),
    second: &(impl Grid + ?Sized),
    mask: Option<&dyn Grid>,
    start: &Rigid,
    give_up: &(dyn Fn() -> bool + Sync),
    said: &mut (dyn FnMut(FitProgress) + Send),
) -> FitOutcome {
    if give_up() {
        return FitOutcome::GivenUp;
    }
    on_own_threads(|| {
        let setup = match set_up(first, second, mask, Some(start), give_up) {
            Ok(setup) => setup,
            Err(outcome) => return outcome,
        };
        let from = setup.numbers_of(start);
        let judged = setup
            .search(give_up, said)
            .and_then(|searched| setup.judge_near(&searched.at, &from, give_up));
        judged.unwrap_or(FitOutcome::GivenUp)
    })
}

#[cfg(test)]
mod tests;
