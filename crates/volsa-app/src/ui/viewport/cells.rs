//! Where each viewport of a layout goes, what is written over one with no picture, and how
//! the pixels of the series it shows are shaped.

use egui::{Rect, vec2};

use super::GAP;
use crate::state::{AppState, Layout};

/// The areas the viewports of a layout take: one, two side by side, or two rows of two.
pub fn grid(area: Rect, layout: Layout) -> Vec<Rect> {
    let (across, down) = match layout {
        Layout::One => (1_u8, 1_u8),
        Layout::TwoAcross => (2, 1),
        Layout::TwoByTwo => (2, 2),
    };
    let cell = vec2(
        (area.width() - GAP * f32::from(across - 1)) / f32::from(across),
        (area.height() - GAP * f32::from(down - 1)) / f32::from(down),
    );
    let place = |row: u8, col: u8| {
        let (row, col) = (f32::from(row), f32::from(col));
        let min = area.min + vec2(col * (cell.x + GAP), row * (cell.y + GAP));
        Rect::from_min_size(min, cell)
    };
    (0..down)
        .flat_map(|row| (0..across).map(move |col| place(row, col)))
        .collect()
}

/// What to write over a viewport that has no picture to show: why not. `None` when the slice
/// is there to be drawn, or there is no such viewport.
pub fn message(state: &AppState, viewport: usize, has_frame: bool) -> Option<String> {
    let viewport = state.viewports.get(viewport)?;
    let Some(series) = &viewport.series else {
        return Some("No series is shown here".to_owned());
    };
    if let Some(reason) = state.failed.get(&(series.clone(), viewport.slice)) {
        return Some(format!("This slice could not be decoded\n{reason}"));
    }
    (!has_frame).then(|| "Loading…".to_owned())
}

/// How many times taller than wide one pixel of the series shown is: the distance between
/// rows over the distance between columns. 1 when nothing is shown or the files do not say.
pub fn pixel_aspect(state: &AppState, viewport: usize) -> f32 {
    let shown = state
        .viewports
        .get(viewport)
        .and_then(|viewport| viewport.series.as_ref());
    let spacing = shown
        .and_then(|id| state.series(id))
        .map(|series| series.info.spacing_mm);
    match spacing {
        Some([between_cols, between_rows, _]) if between_cols > 0.0 && between_rows > 0.0 => {
            narrowed(between_rows / between_cols)
        }
        _ => 1.0,
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "ratios and screen lengths are small numbers"
)]
pub(super) fn narrowed(value: f64) -> f32 {
    value as f32
}
