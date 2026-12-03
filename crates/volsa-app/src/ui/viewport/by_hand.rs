//! Lining the scan compared up by hand in a view: the axes of the picture in the patient, which
//! turn the pointer's movement and the keys into millimetres of the patient, whatever the view's
//! zoom, flips and turns.

use egui::{Rect, pos2, vec2};

use super::{from_card, pane};
use crate::state::AppState;

/// The directions in the patient of a view's picture, each of unit length, and the patient
/// point of the middle of the slice shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct ViewAxes {
    /// The picture's right.
    pub right: [f64; 3],
    /// The picture's down.
    pub down: [f64; 3],
    /// Out of the screen, towards the person: `down × right`, so that a turn about it by the
    /// right-hand rule is anticlockwise as seen.
    pub out: [f64; 3],
    /// The patient point at the middle of the view.
    pub middle: [f64; 3],
}

/// The axes of view `at`'s picture in the patient, as a pane of 100 by 100 points draws it;
/// `None` when it shows no slice placed in the patient.
pub(in crate::ui) fn view_axes(state: &AppState, at: usize) -> Option<ViewAxes> {
    let cell = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
    let (corner, [across, along]) = from_card::picture_in_patient(&pane(state, at, cell))?;
    let right = unit(across)?;
    let down = unit(along)?;
    let out = cross(down, right);
    let middle = [
        corner.x + 50.0 * (across[0] + along[0]),
        corner.y + 50.0 * (across[1] + along[1]),
        corner.z + 50.0 * (across[2] + along[2]),
    ];
    Some(ViewAxes {
        right,
        down,
        out,
        middle,
    })
}

/// `v` made of unit length; `None` for one of no length, or not a number.
fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let length = v.iter().map(|part| part * part).sum::<f64>().sqrt();
    (length.is_finite() && length > 0.0).then(|| v.map(|part| part / length))
}

/// The cross product `a × b`.
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
