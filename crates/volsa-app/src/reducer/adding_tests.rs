//! Adding another export: its scans join the list, nothing shown changes, and what is said
//! of it once another export has been opened changes nothing.

use std::path::PathBuf;

use volsa_dicom::Index;

use super::*;
use crate::opening::OpeningAction;
use crate::state::NoticeKind;
use crate::testing::{FINE_SCAN, THICK_SCAN, id, indexed, series_files, thick_scan_ready};

/// The index of a made-up export of another day: one series, its files named apart.
fn later() -> Index {
    let files = series_files("1.2.3.20", 7, 20, 4)
        .into_iter()
        .map(|(name, bytes)| (format!("\u{0}1/{name}"), bytes))
        .collect();
    indexed(files)
}

/// A worker's report of the export open, as the workers mark it.
fn of_the_open(state: &AppState, said: OpeningAction) -> Action {
    let said = Box::new(Action::Opening(said));
    Action::Opening(OpeningAction::Of {
        opened: state.opened,
        said,
    })
}

/// Hand the state a worker's report of the export open.
fn tell(state: &mut AppState, said: OpeningAction) -> Vec<Effect> {
    let action = of_the_open(state, said);
    reduce(state, action)
}

/// Shows WP-02.
#[test]
fn adding_an_export_changes_nothing_shown_and_its_scans_join_the_list() {
    let mut state = thick_scan_ready();
    let (viewports, scene, opened) = (state.viewports.clone(), state.scene.clone(), state.opened);
    let effects = reduce(&mut state, Action::AddPath(PathBuf::from("made-up")));
    assert_eq!(effects, [Effect::AddIndex(PathBuf::from("made-up"))]);
    let so_far = of_the_open(&state, OpeningAction::Added(Box::new(later())));
    reduce(&mut state, so_far);
    let listed = |state: &AppState| state.index.as_ref().map_or(0, |index| index.series.len());
    let open = thick_scan_ready()
        .index
        .map_or(0, |index| index.series.len());
    assert_eq!(listed(&state), open + 1, "listed while it is read");
    let done = tell(&mut state, OpeningAction::AddedAll);
    assert_eq!(done, [Effect::RequestThumbnails]);
    assert_eq!(listed(&state), open + 1);
    assert_eq!(state.viewports, viewports, "nothing shown changes");
    assert_eq!(state.scene, scene);
    assert_eq!(state.opened, opened, "the export open is the same export");
    assert!(state.besides.added_onto.is_none());
    assert!(state.notices.is_empty(), "{:?}", state.notices);
}

/// Shows WP-04.
#[test]
fn what_is_said_of_an_add_after_another_export_is_opened_changes_nothing() {
    let mut state = thick_scan_ready();
    reduce(&mut state, Action::AddPath(PathBuf::from("made-up")));
    let late = of_the_open(&state, OpeningAction::Added(Box::new(later())));
    let late_end = of_the_open(&state, OpeningAction::AddedAll);
    reduce(&mut state, Action::OpenPath(PathBuf::from("another")));
    assert!(state.besides.added_onto.is_none());
    reduce(&mut state, late);
    reduce(&mut state, late_end);
    assert!(state.index.is_none(), "{:?}", state.index);
}

/// Shows WP-04.
#[test]
fn nothing_is_added_while_an_export_is_being_opened_or_added() {
    let mut state = AppState::default();
    reduce(&mut state, Action::OpenPath(PathBuf::from("made-up")));
    reduce(
        &mut state,
        Action::IndexProgress(indexed(series_files(FINE_SCAN, 2, 64, 8))),
    );
    let effects = reduce(&mut state, Action::AddPath(PathBuf::from("another")));
    assert!(effects.is_empty(), "{effects:?}");
    assert!(adding::why_not(&state).is_some());
    let mut state = thick_scan_ready();
    reduce(&mut state, Action::AddPath(PathBuf::from("one")));
    let effects = reduce(&mut state, Action::AddPath(PathBuf::from("two")));
    assert_eq!(effects, []);
}

/// Shows WP-02.
#[test]
fn an_export_that_cannot_be_added_leaves_the_list_as_it_was_and_says_why() {
    let mut state = thick_scan_ready();
    let before = state.index.clone();
    reduce(&mut state, Action::AddPath(PathBuf::from("made-up")));
    tell(&mut state, OpeningAction::Added(Box::new(later())));
    let why = "No images were found".to_owned();
    tell(&mut state, OpeningAction::Failed(why));
    assert_eq!(state.index, before);
    assert_eq!(
        state.viewports[0].series,
        Some(id(THICK_SCAN)),
        "still shown"
    );
    assert!(
        state
            .notices
            .iter()
            .any(|notice| notice.kind == NoticeKind::Error)
    );
}

/// Shows WP-02.
#[test]
fn adding_an_export_already_open_says_so_and_with_nothing_open_adding_opens() {
    let mut state = thick_scan_ready();
    reduce(&mut state, Action::AddPath(PathBuf::from("again")));
    let same = state.index.clone().expect("open");
    tell(&mut state, OpeningAction::Added(Box::new(same)));
    tell(&mut state, OpeningAction::AddedAll);
    assert!(state.notices.iter().any(|n| n.text == adding::ALREADY_OPEN));
    let mut empty = AppState::default();
    let effects = reduce(&mut empty, Action::AddPath(PathBuf::from("first")));
    assert_eq!(effects, [Effect::StartIndex(PathBuf::from("first"))]);
}
