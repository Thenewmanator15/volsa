//! Two scans together: another export added beside the one open, and two scans compared in one
//! slice view, one each side of a line.

use egui::Key;

use super::super::{Command, Does, Pick, Place, Request, Tab, Why};
use super::{PLAIN, alone};
use crate::action::Action;
use crate::compare::{CompareAction, other_to_compare, why_not, why_not_switch};
use crate::state::AppState;

/// The words comparing is found by.
const COMPARING: &[&str] = &["compare", "wipe", "two dates", "older", "newer"];

/// Why the scan in the active view cannot be compared now: it cannot be drawn whole from the
/// card, there is no other, or the view compares already.
fn cannot_compare(state: &AppState) -> Option<Why> {
    if state.comparing(state.active).is_some() {
        return Some(Why::Borrowed("This view compares two scans already."));
    }
    why_not(state, state.active).map(Why::Borrowed)
}

/// Why there is no comparison to act on in the active view.
fn not_comparing(state: &AppState) -> Option<Why> {
    let none = state.comparing(state.active).is_none();
    none.then_some(Why::Borrowed("This view is not comparing two scans."))
}

/// Compare the scan in the active view with the scan most like it of another study.
fn compare(state: &AppState) -> Option<Action> {
    let viewport = state.active;
    let with = other_to_compare(state, viewport)?;
    Some(Action::Compare(CompareAction::Start { viewport, with }))
}

/// The words adding another export is found by.
const ADDING: &[&str] = &[
    "add",
    "another",
    "second export",
    "disc",
    "beside",
    "earlier",
    "later",
];

/// Why another export cannot be added now: none is open, or one is still being read.
fn cannot_add(state: &AppState) -> Option<Why> {
    if state.index.is_none() && !state.opening.underway {
        return Some(Why::Borrowed("Open some scans first."));
    }
    crate::reducer::adding_why_not(state).map(Why::Borrowed)
}

/// The entries.
pub(super) const COMMANDS: &[Command] = &[
    Command {
        id: "add.folder",
        name: "Add another export from a folder",
        label: "Add another export from a folder…",
        explains: "Its scans join the list beside those open, under their dates. \
                   What is shown stays as it is.",
        words: ADDING,
        place: Place::TopBar,
        why_not: cannot_add,
        does: Does::Ask(Request::Add(Pick::Folder)),
        ..PLAIN
    },
    Command {
        id: "add.file",
        name: "Add another export from a zip file or a DICOMDIR",
        label: "Add another export from a zip file or a DICOMDIR…",
        explains: "Its scans join the list beside those open, under their dates. \
                   What is shown stays as it is.",
        words: ADDING,
        place: Place::TopBar,
        why_not: cannot_add,
        does: Does::Ask(Request::Add(Pick::File)),
        ..PLAIN
    },
];

/// The entries that compare two scans in one view.
pub(super) const COMPARE: &[Command] = &[
    Command {
        id: "compare.start",
        name: "Compare with another scan",
        label: "Compare",
        explains: "One picture with a line down it: this scan on the left, the scan most like \
                   it from another day on the right, at the same place in the body. Drag the \
                   line across what you want to compare.",
        words: COMPARING,
        place: Place::Tab(Tab::View),
        why_not: cannot_compare,
        does: Does::Act(compare),
        ..PLAIN
    },
    Command {
        id: "compare.flick",
        name: "Show one scan, then the other, then half of each",
        label: "Flick",
        explains: "Each press moves the line: all of the scan on the left, then all of the scan \
                   on the right, then half and half",
        words: &["flick", "compare", "wipe", "toggle", "swap"],
        key: Some(alone(Key::W, "W")),
        place: Place::Tab(Tab::View),
        why_not: not_comparing,
        does: Does::Act(|state| Some(Action::Compare(CompareAction::Flick(state.active)))),
        ..PLAIN
    },
    Command {
        id: "compare.fit",
        name: "Line the two scans up, or show them as scanned",
        label: "Line up",
        explains: "Volsa turns and moves the scan on the right to lie as the scan on the left \n                   does, without stretching it. Switch it off to see the two as they were \n                   scanned.",
        words: &[
            "line up",
            "align",
            "register",
            "fit",
            "as scanned",
            "compare",
        ],
        place: Place::Tab(Tab::View),
        why_not: |state| why_not_switch(state, state.active).map(Why::Borrowed),
        does: Does::Act(|state| Some(Action::Compare(CompareAction::ToggleFit(state.active)))),
        ..PLAIN
    },
    Command {
        id: "compare.stop",
        name: "Stop comparing",
        label: "Stop comparing",
        explains: "Show this scan alone again. Esc with the pointer over the picture does the \
                   same.",
        words: &["stop", "compare", "wipe", "alone", "close"],
        place: Place::Tab(Tab::View),
        why_not: not_comparing,
        does: Does::Act(|state| Some(Action::Compare(CompareAction::Stop(state.active)))),
        ..PLAIN
    },
    Command {
        id: "compare.card",
        name: "Compare with the scan shown",
        label: "Compare with the scan shown",
        explains: "This scan on the right of a line down the picture, the scan shown on the left",
        words: COMPARING,
        // On a card, the card's own scan is compared with the scan in the active view.
        place: Place::Card,
        why_not: cannot_compare,
        ..PLAIN
    },
];
