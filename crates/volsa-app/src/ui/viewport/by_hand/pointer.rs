//! The pointer's drags and the view's keys while the scan compared is lined up by hand, turned
//! into steps in the patient with the view's own mapping, so that the scan follows the pointer
//! at any zoom and whatever the view's flips and turns.

use egui::{Event, Key, PointerButton, Pos2, Response, Ui, Vec2};

use super::super::{Pane, from_card};
use super::view_axes;
use crate::action::Action;
use crate::compare::{CompareAction, HandAction, HandStep};

/// How far the pointer must be from where a Shift+drag began, in points, before the angle
/// about it is taken: nearer, a small move is a large and meaningless turn.
pub(super) const TURN_CLEAR: f32 = 8.0;

/// A step of the go in view `viewport`.
fn step(viewport: usize, step: HandStep, starts: bool) -> Action {
    let action = HandAction::Step {
        viewport,
        step,
        starts,
    };
    Action::Compare(CompareAction::Hand(action))
}

/// What a left drag in the view does this frame: a still step that starts on the frame it
/// begins, so that Undo takes the whole drag back; then a move as far as the pointer moved,
/// or with Shift held a turn about where the drag began. A drag on the line's grip is the
/// grip's, and never reaches here.
pub(super) fn dragged(ui: &Ui, pane: &Pane<'_>, view: &Response) -> Vec<Action> {
    if !view.dragged_by(PointerButton::Primary) {
        return Vec::new();
    }
    let Some((corner, [across, along])) = from_card::picture_in_patient(pane) else {
        return Vec::new();
    };
    let at = pane.at;
    let mut actions = Vec::new();
    if view.drag_started_by(PointerButton::Primary) {
        actions.push(step(at, HandStep::Move { mm: [0.0; 3] }, true));
    }
    let delta = view.drag_delta();
    let in_patient = |by: Vec2| -> [f64; 3] {
        let (x, y) = (f64::from(by.x), f64::from(by.y));
        let mut mm = [0.0; 3];
        for ((part, a), b) in mm.iter_mut().zip(across).zip(along) {
            *part = x * a + y * b;
        }
        mm
    };
    if ui.input(|input| input.modifiers.shift) {
        let origin = ui.input(|input| input.pointer.press_origin());
        let now = view.interact_pointer_pos();
        let (Some(origin), Some(now)) = (origin, now) else {
            return actions;
        };
        let degrees = turned(origin, now - delta, now);
        let axis = view_axes(pane.state, at).map(|axes| axes.out);
        if let (Some(degrees), Some(axis)) = (degrees, axis) {
            let from_corner = in_patient(origin - pane.cell.min);
            let mut about = [corner.x, corner.y, corner.z];
            for (part, add) in about.iter_mut().zip(from_corner) {
                *part += add;
            }
            let turn = HandStep::Turn {
                about,
                axis,
                degrees,
            };
            actions.push(step(at, turn, false));
        }
    } else if delta != Vec2::ZERO {
        actions.push(step(
            at,
            HandStep::Move {
                mm: in_patient(delta),
            },
            false,
        ));
    }
    actions
}

/// How far, in degrees, the pointer turned about `origin` going from `before` to `now`,
/// anticlockwise as seen being more than none; `None` until both, and the way between them,
/// are [`TURN_CLEAR`] from it, or when it did not turn.
fn turned(origin: Pos2, before: Pos2, now: Pos2) -> Option<f64> {
    let clear = |p: Pos2| (p - origin).length() >= TURN_CLEAR;
    // And the way between them: a pointer passing over the start in one frame went round it
    // by no angle a hand can have meant.
    let path = now - before;
    let along = ((origin - before).dot(path) / path.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
    let nearest = before + path * along;
    if !clear(before) || !clear(now) || !clear(nearest) {
        return None;
    }
    // Screen y runs down: up the screen is anticlockwise from its right.
    let angle = |p: Pos2| f64::from(origin.y - p.y).atan2(f64::from(p.x - origin.x));
    let mut degrees = (angle(now) - angle(before)).to_degrees();
    if degrees > 180.0 {
        degrees -= 360.0;
    } else if degrees <= -180.0 {
        degrees += 360.0;
    }
    (degrees != 0.0 && degrees.is_finite()).then_some(degrees)
}

/// The view's keys while it is lined up by hand: the arrows move the scan a millimetre in the
/// view's plane, five with Shift (Alt with an arrow stays the line's); Enter locks; Ctrl+Z
/// takes back. Each is taken from the frame's events.
pub(super) fn keys(ui: &Ui, pane: &Pane<'_>) -> Vec<Action> {
    let Some(axes) = view_axes(pane.state, pane.at) else {
        return Vec::new();
    };
    let at = pane.at;
    let of_key = |event: &Event| -> Option<Action> {
        let Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            return None;
        };
        let plain = !modifiers.alt && !modifiers.command && !modifiers.ctrl;
        let far = if modifiers.shift { 5.0 } else { 1.0 };
        let along = |v: [f64; 3], by: f64| HandStep::Move {
            mm: v.map(|part| part * by * far),
        };
        let hand = |action| Some(Action::Compare(CompareAction::Hand(action)));
        match key {
            Key::ArrowRight if plain => Some(step(at, along(axes.right, 1.0), true)),
            Key::ArrowLeft if plain => Some(step(at, along(axes.right, -1.0), true)),
            Key::ArrowDown if plain => Some(step(at, along(axes.down, 1.0), true)),
            Key::ArrowUp if plain => Some(step(at, along(axes.down, -1.0), true)),
            Key::Enter if plain && !modifiers.shift => hand(HandAction::Lock(at)),
            Key::Z if modifiers.command && !modifiers.shift && !modifiers.alt => {
                hand(HandAction::Undo(at))
            }
            _ => None,
        }
    };
    ui.input_mut(|input| {
        let mut taken = Vec::new();
        input.events.retain(|event| match of_key(event) {
            Some(action) => {
                taken.push(action);
                false
            }
            None => true,
        });
        taken
    })
}
