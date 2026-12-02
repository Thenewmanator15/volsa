//! Actions about a scan's colours: its map, and whether the map is read backwards. The colour
//! is the scan's, so it is changed for the series the viewport named shows, and every other
//! picture of that series follows.

use crate::colours::{Colour, ColourAction};
use crate::state::AppState;

/// Change the colours of the scan a viewport shows. Nothing happens for a viewport that
/// shows nothing, or a picture stored in colour, which has no values to colour.
pub(super) fn reduce(state: &mut AppState, action: ColourAction) {
    let (ColourAction::Map { viewport, .. } | ColourAction::Invert { viewport }) = action;
    let Some(series) = state.coloured_series(viewport).cloned() else {
        return;
    };
    let was = state.colours.of(&series);
    let now = match action {
        ColourAction::Map { map, .. } => Colour { map, ..was },
        ColourAction::Invert { .. } => Colour {
            inverted: !was.inverted,
            ..was
        },
    };
    state.colours.set(series, now);
}

/// Show the scan in viewport `at` in grey, the usual way round, as it is first shown. A scan
/// whose colours were never chosen is left as it is: there is nothing to put back.
pub(super) fn reset(state: &mut AppState, at: usize) {
    let series = state.coloured_series(at).cloned();
    if let Some(series) = series.filter(|series| state.colours.is_chosen(series)) {
        state.colours.set(series, Colour::default());
    }
}

/// The scan a viewport stepped to is another volume of the scan it showed: it is coloured as
/// that one was, unless its own colours have been chosen already.
pub(in crate::reducer) fn carry(state: &mut AppState, from: &volsa_core::SeriesId, at: usize) {
    let Some(to) = state.coloured_series(at).cloned() else {
        return;
    };
    if state.colours.is_chosen(from) && !state.colours.is_chosen(&to) {
        let colour = state.colours.of(from);
        state.colours.set(to, colour);
    }
}

#[cfg(test)]
mod tests;
