//! Measuring in a view that compares two scans. The tools measure the scan shown, whose
//! measurements are kept; it lies left of the line, and the scan compared right of it. So a
//! measurement is made only where every part of it lies over the scan shown: a press right of
//! the line begins nothing, a measurement finished with any part right of it is not added, and
//! both say so. Rulers and values are then always of the scan under the pointer.

use egui::Rect;

use super::{OnSlice, ReadSlice, measured_on};
use crate::action::Action;
use crate::annotations::Shape;
use crate::compare::MEASURE_LEFT;
use crate::state::{Notice, NoticeKind};

/// Where the notice that a measurement was not made right of the line is kept, so that one
/// replaces the one before.
const NOTICE_KEY: &str = "measured right of the line";

impl OnSlice<'_> {
    /// Whether a place of the viewport, in points from its top left corner, is over the scan
    /// shown: anywhere when the view compares nothing, and left of the line when it does.
    pub(super) fn over_the_shown(&self, [x, _]: [f32; 2]) -> bool {
        self.line.is_none_or(|line| x < line)
    }

    /// Whether every part of a shape lies over the scan shown, as drawn on the viewport: a
    /// ruler's ends, an angle's three points (its arms are straight between them), a marker,
    /// and the whole of a region's ellipse.
    fn all_over_the_shown(&self, shape: &Shape) -> bool {
        let Some(line) = self.line else {
            return true;
        };
        let rightmost = match shape {
            Shape::Region {
                centre,
                across,
                down,
                radii_mm: [wide, tall],
                ..
            } => {
                // Across the screen the ellipse reaches its middle's x, and the root of the
                // sum of the squares of how far its two half-widths reach across.
                let along = |[x, y, z]: [f64; 3], by: f64| {
                    let [cx, cy, cz] = *centre;
                    let end = [cx + x * by, cy + y * by, cz + z * by];
                    self.seen(end)[0] - self.seen(*centre)[0]
                };
                let (a, b) = (along(*across, *wide), along(*down, *tall));
                self.seen(*centre)[0] + a.hypot(b)
            }
            other => other
                .points()
                .into_iter()
                .map(|at| self.seen(at)[0])
                .fold(f32::NEG_INFINITY, f32::max),
        };
        rightmost < line
    }

    /// What a measurement finished on the slice comes to: added, with what the slice holds
    /// inside it for a region, or, where any part of it lies right of the line, refused with a
    /// sentence.
    pub(super) fn finished(&self, shape: Shape, read: &ReadSlice<'_>) -> Action {
        if self.all_over_the_shown(&shape) {
            Action::AnnotationAdd(measured_on(shape, self, read))
        } else {
            refused()
        }
    }

    /// The part of `cell`, the viewport, that shows the scan shown: what is measured on it is
    /// drawn there alone.
    pub(super) fn shown_part(&self, cell: Rect) -> Rect {
        let mut part = cell;
        if let Some(line) = self.line {
            part.max.x = (cell.min.x + line).clamp(cell.min.x, cell.max.x);
        }
        part
    }
}

/// The notice that nothing is measured right of the line.
pub(super) fn refused() -> Action {
    Action::Post(Notice {
        kind: NoticeKind::Info,
        text: MEASURE_LEFT.to_owned(),
        details: Vec::new(),
        key: Some(NOTICE_KEY),
    })
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, vec2};

    use super::OnSlice;
    use crate::action::Action;
    use crate::compare::CompareAction;
    use crate::reducer::reduce;
    use crate::testing::{FINE_SCAN, id, thick_scan_ready};

    /// Shows WP-20.
    #[test]
    fn what_is_measured_is_drawn_over_the_scan_shown_alone() {
        let cell = Rect::from_min_size(Pos2::new(10.0, 20.0), vec2(400.0, 300.0));
        let mut state = thick_scan_ready();
        let alone = OnSlice::of(&super::super::super::pane(&state, 0, cell)).expect("placed");
        assert_eq!(alone.shown_part(cell), cell, "not comparing: all of it");
        let with = id(FINE_SCAN);
        let start = CompareAction::Start { viewport: 0, with };
        reduce(&mut state, Action::Compare(start));
        let line = CompareAction::Line {
            viewport: 0,
            at: 0.25,
        };
        reduce(&mut state, Action::Compare(line));
        let mut pane = super::super::super::pane(&state, 0, cell);
        let unseen = OnSlice::of(&pane).expect("placed");
        assert_eq!(unseen.shown_part(cell), cell, "no line drawn: all of it");
        pane.both = true;
        let on = OnSlice::of(&pane).expect("placed");
        let left = Rect::from_min_max(cell.min, Pos2::new(110.0, cell.max.y));
        assert_eq!(on.shown_part(cell), left, "left of the line");
        assert!(on.over_the_shown([99.0, 5.0]) && !on.over_the_shown([100.0, 5.0]));
    }
}
