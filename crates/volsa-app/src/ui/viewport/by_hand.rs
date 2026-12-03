//! Lining the scan compared up by hand in a view: the axes of the picture in the patient, which
//! turn the pointer's movement and the keys into millimetres of the patient, whatever the view's
//! zoom, flips and turns.

use egui::{Rect, Response, Ui, pos2, vec2};

use super::{Pane, from_card, pane};
use crate::action::Action;
use crate::compare::Tuning;
use crate::state::AppState;

mod padlock;
mod pointer;

/// Whether view `at` is being lined up by hand, Volsa fine-tuning or not.
pub(super) fn adjusting(state: &AppState, at: usize) -> bool {
    state.comparing(at).is_some_and(|it| it.hand.is_some())
}

/// Whether view `at` is being lined up by hand and Volsa is not fine-tuning it: the pointer
/// and the keys move the scan compared.
pub(super) fn lining_by_hand(state: &AppState, at: usize) -> bool {
    let go = state.comparing(at).and_then(|it| it.hand.as_ref());
    go.is_some_and(|go| go.tuning != Some(Tuning::Running))
}

/// What the pointer and the keys do while view `pane` is lined up by hand: left drags move
/// the scan compared, with Shift turn it; in the active view the arrows move it, Enter locks
/// and Ctrl+Z takes back, those keys taken so that nothing else sees them. And the padlock of
/// a locked line-up, which unlocks it. Nothing else is worked out than the six numbers. While
/// Volsa fine-tunes, nothing is dragged and the keys are taken and do nothing: Ctrl+Z then
/// takes back no measurement.
pub(super) fn take(ui: &Ui, pane: &Pane<'_>, view: &Response) -> Vec<Action> {
    let mut actions: Vec<Action> = padlock::padlock(ui, pane).into_iter().collect();
    if !adjusting(pane.state, pane.at) {
        return actions;
    }
    let moving = lining_by_hand(pane.state, pane.at);
    if moving {
        actions.extend(pointer::dragged(ui, pane, view));
    }
    // Only while the view, or nothing, has the keyboard: a button that has it keeps Enter.
    let focused = ui.memory(egui::Memory::focused);
    let ours = focused.is_none_or(|id| id == view.id);
    let free = ours && !crate::ui::typing::keys_are_taken(ui.ctx());
    if pane.state.active == pane.at && free {
        let keyed = pointer::keys(ui, pane);
        actions.extend(keyed.into_iter().filter(|_| moving));
    }
    actions
}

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
    /// The patient point at the middle of the slice shown, wherever the view is moved.
    pub middle: [f64; 3],
}

/// The axes of view `at`'s picture in the patient, as a pane of 100 by 100 points draws it;
/// `None` when it shows no slice placed in the patient.
pub(in crate::ui) fn view_axes(state: &AppState, at: usize) -> Option<ViewAxes> {
    let cell = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
    // The middle of the slice, not of the view as it is moved: a pan is in screen points,
    // and this cell is not the view's own. Zoom turns about the middle, so it is kept.
    let mut pane = pane(state, at, cell);
    pane.shown.pan = [0.0, 0.0];
    let (corner, [across, along]) = from_card::picture_in_patient(&pane)?;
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
