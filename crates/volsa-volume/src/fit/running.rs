//! Running a fit: on threads of its own, from the copies to the judgment.

use volsa_core::Grid;

use super::copies::{GaveUp, NoCopy};
use super::guesses::{Guessed, Guesses};
use super::setup::Setup;
use super::{FEWEST_VOXELS, Fit, FitOutcome, FitProgress, Rigid, Unfit};

/// `work` on threads of its own, as many as the pool it is called from has (see [`super::fit`]).
pub(super) fn on_own_threads<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(rayon::current_num_threads())
        .thread_name(|index| format!("volsa-fit-{index}"))
        .build();
    match pool {
        Ok(pool) => pool.install(work),
        // Without threads of its own it still fits, on the threads it was called from.
        Err(_) => work(),
    }
}

/// An outcome with no guess.
pub(super) const fn nothing(outcome: FitOutcome) -> Guessed {
    Guessed {
        outcome,
        guesses: Guesses::NONE,
    }
}

/// [`super::fit_guessing`], on the threads it is called from.
pub(super) fn fit_here(
    first: &(impl Grid + ?Sized),
    second: &(impl Grid + ?Sized),
    mask: Option<&dyn Grid>,
    give_up: &(dyn Fn() -> bool + Sync),
    said: &mut (dyn FnMut(FitProgress) + Send),
) -> Guessed {
    let setup = match set_up(first, second, mask, None, give_up) {
        Ok(setup) => setup,
        Err(outcome) => return nothing(outcome),
    };
    let judged = setup.search(give_up, said).and_then(|searched| {
        let outcome = setup.judge(&searched.at, searched.rivalled, give_up)?;
        Ok((outcome, setup.guesses(&searched, give_up)?))
    });
    match judged {
        Ok((
            outcome @ FitOutcome::Failed {
                why: Unfit::LittleOverlap,
                ..
            },
            _,
        )) => nothing(outcome),
        Ok((outcome, guesses)) => Guessed { outcome, guesses },
        Err(GaveUp) => nothing(FitOutcome::GivenUp),
    }
}

/// What a fit or a fine-tune works with, searching close to `near` alone where it is given;
/// or the outcome where there is nothing to work with.
pub(super) fn set_up(
    first: &(impl Grid + ?Sized),
    second: &(impl Grid + ?Sized),
    mask: Option<&dyn Grid>,
    near: Option<&Rigid>,
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<Setup, FitOutcome> {
    let not_fitted = |why| FitOutcome::Failed {
        found: Fit {
            rigid: Rigid::NONE,
            before: 0.0,
            after: 0.0,
            covered: 0.0,
            standout: 0.0,
        },
        why,
    };
    if mask.is_some_and(|mask| mask.dims() != first.dims()) {
        return Err(not_fitted(Unfit::BadMask));
    }
    let longest = |dims: [u32; 3]| dims.into_iter().max().unwrap_or(0);
    if longest(first.dims()) < FEWEST_VOXELS || longest(second.dims()) < FEWEST_VOXELS {
        return Err(not_fitted(Unfit::TooCoarse));
    }
    match Setup::new(first, second, mask, near, give_up) {
        Ok(Some(setup)) => Ok(setup),
        Ok(None) => Err(not_fitted(Unfit::BadMask)),
        Err(NoCopy::GaveUp) => Err(FitOutcome::GivenUp),
        Err(NoCopy::Unread) => Err(not_fitted(Unfit::Unread)),
    }
}
