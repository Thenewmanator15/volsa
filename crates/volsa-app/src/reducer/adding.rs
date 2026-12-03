//! Adding another export to the one open: its scans join the list, and nothing shown changes.
//!
//! An added export is read as the export open was, by a worker, and what the worker says of it
//! is numbered as the export open is: opening another export leaves it behind like everything
//! else. While it is read, the list holds the export open with what has been read of the added
//! one joined to it. Nothing of it is shown until the person chooses it.

use std::path::PathBuf;

use volsa_dicom::Index;

use super::{OPENING, REFUSED, SKIPPED, found, post};
use crate::action::Effect;
use crate::state::{AppState, Notice, NoticeKind};

/// What is said when an export is added that holds nothing not already open.
pub(crate) const ALREADY_OPEN: &str = "Those scans are open already";

/// Why another export cannot be added now, or `None` when it can.
#[must_use]
pub(crate) fn why_not(state: &AppState) -> Option<&'static str> {
    if state.opening.underway {
        Some("Wait until the scans being opened have been read.")
    } else if state.besides.added_onto.is_some() {
        Some("Wait until the scans being added have been read.")
    } else {
        None
    }
}

/// Begin adding the export at `path` to the one open. While an export is still being opened
/// or added, nothing is done: the action is greyed then.
pub(super) fn start(state: &mut AppState, path: PathBuf) -> Vec<Effect> {
    // With nothing open, adding an export is opening it.
    if state.index.is_none() && why_not(state).is_none() {
        return super::source(state, crate::action::Action::OpenPath(path));
    }
    let open = state.index.clone().filter(|_| why_not(state).is_none());
    let Some(open) = open else {
        return Vec::new();
    };
    state.besides.added_onto = Some(open);
    vec![Effect::AddIndex(path)]
}

/// What has been read so far of the export being added: the list holds it joined to the
/// export open.
pub(super) fn so_far(state: &mut AppState, added: &Index) {
    let Some(open) = state.besides.added_onto.as_ref() else {
        return;
    };
    let joined = open.joined(added);
    post(state, SKIPPED, found::skipped_notice(&joined.skipped));
    post(state, REFUSED, found::refused_notice(&joined.refused));
    state.index = Some(joined);
    state.index_changes += 1;
}

/// The export being added has been read through. Its scans' small pictures are asked for; an
/// export that added nothing is said to be open already.
pub(super) fn done(state: &mut AppState) -> Vec<Effect> {
    let Some(open) = state.besides.added_onto.take() else {
        return Vec::new();
    };
    let listed = state.index.as_ref().map_or(0, |index| index.series.len());
    let documents = state
        .index
        .as_ref()
        .map_or(0, |index| index.documents.len());
    if listed == open.series.len() && documents == open.documents.len() {
        state.note(Notice {
            kind: NoticeKind::Info,
            text: ALREADY_OPEN.to_owned(),
            details: Vec::new(),
            key: None,
        });
    }
    vec![Effect::RequestThumbnails]
}

/// The export being added could not be read: the list is as it was before, and why is said.
pub(super) fn failed(state: &mut AppState, why: String) {
    if let Some(open) = state.besides.added_onto.take() {
        post(state, SKIPPED, found::skipped_notice(&open.skipped));
        post(state, REFUSED, found::refused_notice(&open.refused));
        state.index = Some(open);
        state.index_changes += 1;
    }
    let notice = Notice {
        kind: NoticeKind::Error,
        text: why,
        details: Vec::new(),
        key: Some(OPENING),
    };
    post(state, OPENING, Some(notice));
}
