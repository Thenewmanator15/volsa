//! The keys of lining the scan on the right up by hand: Q and E turn it a degree in the view's
//! plane about the middle of the view, A and Z move it a millimetre through the slices, five
//! times as far with Shift. The arrows, Enter, Ctrl+Z and Esc are the view's own while it is
//! lined up by hand (see `ui::viewport::by_hand`), since other entries have those keys.

use egui::Key;

use super::super::{Command, Does, Place, Why};
use super::{PLAIN, alone, shifted};
use crate::action::Action;
use crate::compare::{CompareAction, HandAction, HandStep, why_not_while_adjusting};
use crate::state::AppState;
use crate::ui::viewport::view_axes;

/// Why a key of lining up by hand cannot be used in the active view.
fn not_adjusting(state: &AppState) -> Option<Why> {
    why_not_while_adjusting(state, state.active).map(Why::Borrowed)
}

/// A step of the scan on the right in the active view, worked out from the view's axes; `None`
/// while the view is not lined up by hand.
fn stepped(state: &AppState, step: impl FnOnce([f64; 3], [f64; 3]) -> HandStep) -> Option<Action> {
    if not_adjusting(state).is_some() {
        return None;
    }
    let axes = view_axes(state, state.active)?;
    let step = step(axes.out, axes.middle);
    let viewport = state.active;
    let starts = true;
    let action = HandAction::Step {
        viewport,
        step,
        starts,
    };
    Some(Action::Compare(CompareAction::Hand(action)))
}

/// Turn the scan by `degrees` about the axis out of the screen, anticlockwise as seen.
fn turn(state: &AppState, degrees: f64) -> Option<Action> {
    stepped(state, |axis, about| HandStep::Turn {
        about,
        axis,
        degrees,
    })
}

/// Move the scan `mm` out of the screen: towards the person, or away for less than none.
fn towards(state: &AppState, mm: f64) -> Option<Action> {
    stepped(state, |out, _| HandStep::Move {
        mm: out.map(|part| part * mm),
    })
}

/// The entries.
pub(super) const COMMANDS: &[Command] = &[
    Command {
        id: "compare.hand.turn_left",
        name: "Turn the scan on the right a degree anticlockwise",
        label: "Turn left",
        words: &["anticlockwise"],
        key: Some(alone(Key::Q, "Q")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| turn(state, 1.0)),
        ..PLAIN
    },
    Command {
        id: "compare.hand.turn_left_more",
        name: "Turn the scan on the right five degrees anticlockwise",
        label: "Turn left more",
        words: &["anticlockwise"],
        key: Some(shifted(Key::Q, "Shift+Q")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| turn(state, 5.0)),
        ..PLAIN
    },
    Command {
        id: "compare.hand.turn_right",
        name: "Turn the scan on the right a degree clockwise",
        label: "Turn right",
        words: &["clockwise"],
        key: Some(alone(Key::E, "E")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| turn(state, -1.0)),
        ..PLAIN
    },
    Command {
        id: "compare.hand.turn_right_more",
        name: "Turn the scan on the right five degrees clockwise",
        label: "Turn right more",
        words: &["clockwise"],
        key: Some(shifted(Key::E, "Shift+E")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| turn(state, -5.0)),
        ..PLAIN
    },
    Command {
        id: "compare.hand.away",
        name: "Push the scan on the right a millimetre away, through the slices",
        label: "Away",
        words: &["away"],
        key: Some(alone(Key::A, "A")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| towards(state, -1.0)),
        ..PLAIN
    },
    Command {
        id: "compare.hand.away_more",
        name: "Push the scan on the right five millimetres away, through the slices",
        label: "Away more",
        words: &["away"],
        key: Some(shifted(Key::A, "Shift+A")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| towards(state, -5.0)),
        ..PLAIN
    },
    Command {
        id: "compare.hand.towards",
        name: "Pull the scan on the right a millimetre towards you, through the slices",
        label: "Towards",
        words: &["towards"],
        key: Some(alone(Key::Z, "Z")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| towards(state, 1.0)),
        ..PLAIN
    },
    Command {
        id: "compare.hand.towards_more",
        name: "Pull the scan on the right five millimetres towards you, through the slices",
        label: "Towards more",
        words: &["towards"],
        key: Some(shifted(Key::Z, "Shift+Z")),
        place: Place::Keys,
        why_not: not_adjusting,
        does: Does::Act(|state| towards(state, 5.0)),
        ..PLAIN
    },
];
