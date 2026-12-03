//! Why a button or key of lining up by hand cannot be used, in a sentence; `None` when it can.

use crate::compare::{Lining, Readiness, pairs_to_fit};
use crate::state::AppState;

use super::{Adjusting, Tuning};

/// The view compares no two scans.
pub const NOT_COMPARING: &str = "This view is not comparing two scans.";
/// The scan compared is still being read.
pub const WAIT_FOR_SCAN: &str = "Wait until the scan compared has been read.";
/// Volsa is still lining the two up.
pub const WAIT_FOR_VOLSA: &str = "Wait until Volsa has finished lining these up.";
/// The two scans share one sitting's placement: a lock of them would be one of every pair of
/// that sitting's scans.
pub const ONE_SITTING: &str = "These two scans were made in one sitting and lie as scanned: there is nothing to line up by hand.";
/// The view is being lined up by hand already.
pub const ADJUSTING_ALREADY: &str = "This view is being lined up by hand already.";
/// The line-up is locked.
pub const LOCKED_FIRST: &str = "This line-up is locked: unlock it to adjust it.";
/// The line-up is not locked.
pub const NOT_LOCKED: &str = "This line-up is not locked.";
/// The view is not being lined up by hand.
pub const NOT_ADJUSTING: &str = "Press Line up by hand first.";
/// Volsa is fine-tuning.
pub const TUNING_NOW: &str = "Wait until Volsa has finished fine-tuning.";
/// No drag or key of this go to take back.
pub const NOTHING_TO_UNDO: &str = "There is no move to take back.";
/// The two dates have no anatomical pair to fine-tune on.
pub const FINE_TUNE_NEEDS: &str = "Volsa fine-tunes on a matching T1, T2, FLAIR or PD scan from each date, and these dates have none.";
/// The switch waits until the go is ended.
pub const FINISH_FIRST: &str = "Lock or cancel the line-up by hand first.";

/// Why lining up by hand cannot begin in a view.
#[must_use]
pub fn why_not_adjust(state: &AppState, viewport: usize) -> Option<&'static str> {
    let Some(it) = state.comparing(viewport) else {
        return Some(NOT_COMPARING);
    };
    if it.same_sitting {
        Some(ONE_SITTING)
    } else if !matches!(it.ready, Readiness::Ready { .. }) {
        Some(WAIT_FOR_SCAN)
    } else if matches!(it.lining, Lining::Fitting(_)) {
        Some(WAIT_FOR_VOLSA)
    } else if it.hand.is_some() {
        Some(ADJUSTING_ALREADY)
    } else if matches!(it.lining, Lining::ByHand(_)) {
        Some(LOCKED_FIRST)
    } else {
        None
    }
}

/// Why a go cannot be locked: as [`why_not_while_adjusting`].
#[must_use]
pub fn why_not_lock(state: &AppState, viewport: usize) -> Option<&'static str> {
    why_not_while_adjusting(state, viewport)
}

/// Why a locked line-up cannot be unlocked: no comparison, a go under way, or no lock.
#[must_use]
pub fn why_not_unlock(state: &AppState, viewport: usize) -> Option<&'static str> {
    let Some(it) = state.comparing(viewport) else {
        return Some(NOT_COMPARING);
    };
    if it.hand.is_some() {
        Some(FINISH_FIRST)
    } else if matches!(it.lining, Lining::ByHand(_)) {
        None
    } else {
        Some(NOT_LOCKED)
    }
}

/// Why a locked line-up cannot be forgotten: as [`why_not_unlock`].
#[must_use]
pub fn why_not_forget(state: &AppState, viewport: usize) -> Option<&'static str> {
    why_not_unlock(state, viewport)
}

/// Why a drag, a key or a button of a go cannot be used: no go, or Volsa fine-tuning.
#[must_use]
pub fn why_not_while_adjusting(state: &AppState, viewport: usize) -> Option<&'static str> {
    match going(state, viewport) {
        Err(why) => Some(why),
        Ok(go) if go.tuning == Some(Tuning::Running) => Some(TUNING_NOW),
        Ok(_) => None,
    }
}

/// Why Volsa cannot fine-tune a go: as [`why_not_while_adjusting`], or no anatomical pair of the
/// two dates to fine-tune on.
#[must_use]
pub fn why_not_tune(state: &AppState, viewport: usize) -> Option<&'static str> {
    why_not_while_adjusting(state, viewport).or_else(|| {
        let it = state.comparing(viewport)?;
        pairs_to_fit(state, &it.of, &it.with)
            .is_empty()
            .then_some(FINE_TUNE_NEEDS)
    })
}

/// Why the last drag or key cannot be taken back.
#[must_use]
pub fn why_not_undo(state: &AppState, viewport: usize) -> Option<&'static str> {
    why_not_while_adjusting(state, viewport).or_else(|| {
        let go = going(state, viewport).ok()?;
        go.steps.is_empty().then_some(NOTHING_TO_UNDO)
    })
}

/// Why the Line up switch cannot be used: no comparison, or a go under way.
#[must_use]
pub fn why_not_switch(state: &AppState, viewport: usize) -> Option<&'static str> {
    match going(state, viewport) {
        Err(NOT_COMPARING) => Some(NOT_COMPARING),
        Err(_) => None,
        Ok(_) => Some(FINISH_FIRST),
    }
}

/// Why a go cannot be cancelled: no comparison, or no go. It can be while Volsa fine-tunes.
#[must_use]
pub fn why_not_cancel(state: &AppState, viewport: usize) -> Option<&'static str> {
    going(state, viewport).err()
}

/// The go of a view, or why there is none.
fn going(state: &AppState, viewport: usize) -> Result<&Adjusting, &'static str> {
    let it = state.comparing(viewport).ok_or(NOT_COMPARING)?;
    it.hand.as_ref().ok_or(NOT_ADJUSTING)
}
