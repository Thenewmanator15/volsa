//! Opening an export: a series read first is shown before the rest has been read, gives way
//! at the end of the reading only while the person has done nothing, and nothing of an export
//! outlives the opening of another.

use std::path::PathBuf;

use volsa_dicom::Index;

use super::scene_tests::corners;
use super::*;
use crate::opening::OpeningAction;
use crate::places::PlacesAction;
use crate::scene::SceneStatus;
use crate::state::ViewportState;
use crate::testing::{FINE_SCAN, SCOUT, THICK_SCAN, id, indexed, series_files, three_series};

/// A state in which a made-up export has been asked for and nothing of it read yet.
fn asked() -> AppState {
    let mut state = AppState::default();
    reduce(&mut state, Action::OpenPath(PathBuf::from("made-up")));
    state
}

/// The 64-slice series alone: what has been read when it was read first.
fn fine_alone() -> Index {
    indexed(series_files(FINE_SCAN, 2, 64, 8))
}

/// The 30-slice series alone: what has been read when it was read first, and wrongly.
fn thick_alone() -> Index {
    indexed(series_files(THICK_SCAN, 1, 30, 4))
}

/// A worker says a series of the export being opened has been read whole.
fn read_first(state: &mut AppState, series: &str) -> Vec<Effect> {
    let (opened, series) = (state.opened, id(series));
    let said = OpeningAction::ReadFirst { opened, series };
    reduce(state, Action::Opening(said))
}

/// A state in which `so_far` has been read of an export and `series` was read first.
fn early(so_far: Index, series: &str) -> AppState {
    let mut state = asked();
    reduce(&mut state, Action::IndexProgress(so_far));
    read_first(&mut state, series);
    assert_eq!(state.viewports[0].series, Some(id(series)), "shown early");
    state
}

/// The rest of the three-series export is read, and the reading ends.
fn read_through(state: &mut AppState) -> Vec<Effect> {
    reduce(state, Action::IndexProgress(three_series()));
    reduce(state, Action::IndexDone)
}

fn asks_for_a_volume(effects: &[Effect]) -> bool {
    let is_build = |effect: &Effect| matches!(effect, Effect::BuildVolume { .. });
    effects.iter().any(is_build)
}

/// Shows BL-08.
#[test]
fn a_series_read_first_is_shown_at_once_at_its_middle_slice() {
    let mut state = asked();
    assert!(state.opening.underway);
    reduce(&mut state, Action::IndexProgress(fine_alone()));
    assert_eq!(
        state.viewports[0].series, None,
        "the index alone opens nothing"
    );
    let effects = read_first(&mut state, FINE_SCAN);
    assert_eq!(state.viewports[0].series, Some(id(FINE_SCAN)));
    assert_eq!(state.viewports[0].slice, 32);
    let frames = Effect::RequestFrames {
        series: id(FINE_SCAN),
        around: 32,
    };
    assert!(effects.contains(&frames), "{effects:?}");
    assert_eq!(
        state.scene.series,
        Some(id(FINE_SCAN)),
        "the 3D view follows"
    );
    assert!(state.opening.untouched);
    assert_eq!(state.opening.read_first, Some(id(FINE_SCAN)));
}

/// Shows BL-08.
#[test]
fn an_early_pick_is_opened_only_into_a_free_first_viewport() {
    let mut state = asked();
    reduce(&mut state, Action::IndexProgress(three_series()));
    let (viewport, series) = (0, id(SCOUT));
    reduce(&mut state, Action::SelectSeries { viewport, series });
    let effects = read_first(&mut state, FINE_SCAN);
    assert_eq!(effects, Vec::new());
    assert_eq!(state.viewports[0].series, Some(id(SCOUT)), "theirs stays");
    assert!(!state.opening.untouched);
    // It is still the series that can be read, and whose volume needs no building again.
    assert_eq!(state.opening.read_first, Some(id(FINE_SCAN)));
}

/// Shows BL-08.
#[test]
fn an_early_pick_is_opened_only_if_the_end_of_reading_would_open_it() {
    // So far the 64-slice series is the most detailed; a worker names the 30-slice one.
    let mut state = asked();
    reduce(&mut state, Action::IndexProgress(three_series()));
    let effects = read_first(&mut state, THICK_SCAN);
    assert_eq!(effects, Vec::new());
    assert_eq!(state.viewports[0], ViewportState::default());
    // And a series the index does not list is not opened, nor noted.
    let mut state = asked();
    reduce(&mut state, Action::IndexProgress(thick_alone()));
    assert_eq!(read_first(&mut state, FINE_SCAN), Vec::new());
    assert_eq!(state.opening.read_first, None);
    // Nor is anything opened early when no export is being read.
    let mut state = AppState::default();
    reduce(&mut state, Action::IndexProgress(fine_alone()));
    assert_eq!(read_first(&mut state, FINE_SCAN), Vec::new());
    assert_eq!(state.viewports[0], ViewportState::default());
}

/// Shows BL-10.
#[test]
fn the_right_early_pick_stays_as_it_is_when_the_reading_ends() {
    let mut state = early(fine_alone(), FINE_SCAN);
    let series = id(FINE_SCAN);
    reduce(
        &mut state,
        Action::VolumeReady {
            series,
            corners: corners(),
        },
    );
    assert_eq!(state.scene.status, SceneStatus::Ready);
    let (shown, scene) = (state.viewports[0].clone(), state.scene.clone());
    let effects = read_through(&mut state);
    assert_eq!(state.viewports[0], shown, "the picture is left alone");
    assert_eq!(
        state.scene, scene,
        "and the 3D view: its volume is not built again"
    );
    assert!(!asks_for_a_volume(&effects), "{effects:?}");
    assert!(effects.contains(&Effect::RequestThumbnails));
    assert_eq!(state.opening, crate::opening::Opening::default());
}

/// Shows BL-10.
#[test]
fn a_series_chosen_by_hand_while_reading_is_still_built_again_at_the_end() {
    // As before: a series that was not read first may have gained slices.
    let mut state = asked();
    reduce(&mut state, Action::IndexProgress(three_series()));
    let (viewport, series) = (0, id(THICK_SCAN));
    reduce(&mut state, Action::SelectSeries { viewport, series });
    let effects = reduce(&mut state, Action::IndexDone);
    assert!(asks_for_a_volume(&effects), "{effects:?}");
}

/// Shows BL-10.
#[test]
fn an_untouched_early_pick_gives_way_once_to_a_more_detailed_series() {
    let mut state = early(thick_alone(), THICK_SCAN);
    let effects = read_through(&mut state);
    assert_eq!(state.viewports[0].series, Some(id(FINE_SCAN)));
    assert_eq!(state.viewports[0].slice, 32);
    let frames = Effect::RequestFrames {
        series: id(FINE_SCAN),
        around: 32,
    };
    assert!(effects.contains(&frames), "{effects:?}");
    assert_eq!(state.scene.series, Some(id(FINE_SCAN)));
    assert_eq!(
        state.places.automatic,
        Some(id(FINE_SCAN)),
        "Volsa's own choice"
    );
}

/// Shows BL-09.
#[test]
fn a_touch_makes_the_early_pick_the_persons_and_it_stays() {
    let touches = [
        Action::Scroll {
            viewport: 0,
            delta: 3,
        },
        Action::SceneOrbit { by: [12.0, 0.0] },
        Action::SetActive(0),
        Action::SetLayout(crate::state::Layout::TwoAcross),
    ];
    for touch in touches {
        let mut state = early(thick_alone(), THICK_SCAN);
        reduce(&mut state, touch.clone());
        assert!(!state.opening.untouched, "{touch:?}");
        let shown = state.viewports[0].clone();
        read_through(&mut state);
        assert_eq!(state.viewports[0], shown, "{touch:?}: left as they had it");
        assert_eq!(
            state.places.automatic, None,
            "{touch:?}: theirs, not Volsa's"
        );
    }
    // What a worker reports is not a touch.
    let mut state = early(thick_alone(), THICK_SCAN);
    let series = id(THICK_SCAN);
    reduce(
        &mut state,
        Action::VolumeProgress {
            series,
            done: 3,
            of: 30,
        },
    );
    assert!(state.opening.untouched);
}

/// A worker reports that the 30-slice series was the one shown first last time.
fn kept_first(state: &mut AppState) -> Vec<Effect> {
    let report = PlacesAction::Loaded {
        opened: state.opened,
        places: Vec::new(),
        first: Some(id(THICK_SCAN)),
        locks: Vec::new(),
    };
    reduce(state, Action::Places(report))
}

/// Shows BL-10.
#[test]
fn an_untouched_early_pick_gives_way_to_the_series_shown_last_time() {
    let mut state = early(fine_alone(), FINE_SCAN);
    let effects = read_through(&mut state);
    let asks = |effect: &Effect| matches!(effect, Effect::LoadPlaces { .. });
    assert!(effects.iter().any(asks), "{effects:?}");
    assert_eq!(state.places.automatic, Some(id(FINE_SCAN)));
    kept_first(&mut state);
    assert_eq!(state.viewports[0].series, Some(id(THICK_SCAN)));
}

/// Shows BL-10.
#[test]
fn a_touched_early_pick_does_not_give_way_to_the_series_shown_last_time() {
    let mut state = early(fine_alone(), FINE_SCAN);
    let (viewport, delta) = (0, 2);
    reduce(&mut state, Action::Scroll { viewport, delta });
    read_through(&mut state);
    kept_first(&mut state);
    assert_eq!(state.viewports[0].series, Some(id(FINE_SCAN)));
    assert_eq!(state.viewports[0].slice, 34);
}

/// Shows BL-11.
#[test]
fn opening_another_export_shows_nothing_of_the_first() {
    let mut state = early(fine_alone(), FINE_SCAN);
    let first = state.opened;
    reduce(&mut state, Action::OpenPath(PathBuf::from("another")));
    assert_eq!(state.viewports[0], ViewportState::default());
    assert_eq!(
        (state.index.as_ref(), state.scene.series.as_ref()),
        (None, None)
    );
    assert_eq!(state.opening.read_first, None);
    assert!(state.opening.underway && !state.opening.untouched);
    // What a worker still says of the first export is ignored, even with its index.
    reduce(&mut state, Action::IndexProgress(fine_alone()));
    let (opened, series) = (first, id(FINE_SCAN));
    let late = OpeningAction::ReadFirst { opened, series };
    assert_eq!(reduce(&mut state, Action::Opening(late)), Vec::new());
    assert_eq!(state.viewports[0], ViewportState::default());
    assert_eq!(state.opening.read_first, None);
    // And the second export's own series is then opened early as any is.
    read_first(&mut state, FINE_SCAN);
    assert_eq!(state.viewports[0].series, Some(id(FINE_SCAN)));
    let late = OpeningAction::LetGo { opened: first };
    reduce(&mut state, Action::Opening(late));
    assert_eq!(state.viewports[0].series, Some(id(FINE_SCAN)), "not let go");
}

/// Shows BL-12.
#[test]
fn a_series_that_held_more_than_was_read_is_let_go_of_everywhere() {
    let mut state = early(fine_alone(), FINE_SCAN);
    reduce(
        &mut state,
        Action::SetLayout(crate::state::Layout::TwoAcross),
    );
    let (viewport, series) = (1, id(FINE_SCAN));
    reduce(&mut state, Action::SelectSeries { viewport, series });
    let ready = Action::FrameReady {
        series: id(FINE_SCAN),
        slice: 32,
        windows: super::tests::windows(40.0),
    };
    reduce(&mut state, ready);
    assert_eq!(state.windows.len(), 1);
    let opened = state.opened;
    let effects = reduce(&mut state, Action::Opening(OpeningAction::LetGo { opened }));
    assert!(!asks_for_a_volume(&effects), "{effects:?}");
    assert_eq!(state.viewports[0], ViewportState::default());
    assert_eq!(state.viewports[1], ViewportState::default());
    assert_eq!(state.windows.len(), 0, "nothing worked out for it is kept");
    assert_eq!(state.scene.series, None);
    assert_eq!(state.opening.read_first, None);
    // The end of the reading then opens the most detailed series as it always did.
    let effects = read_through(&mut state);
    assert_eq!(state.viewports[0].series, Some(id(FINE_SCAN)));
    assert!(asks_for_a_volume(&effects), "{effects:?}");
}

/// Shows BL-12.
#[test]
fn an_export_that_cannot_be_read_through_leaves_nothing_of_it_on_show() {
    let mut state = early(fine_alone(), FINE_SCAN);
    let why = "One of its files could not be read".to_owned();
    reduce(&mut state, Action::Opening(OpeningAction::Failed(why)));
    assert_eq!(state.viewports[0], ViewportState::default());
    assert_eq!(state.opening, crate::opening::Opening::default());
    assert_eq!(state.notices.len(), 1);
}

/// A worker says something of the index of the `opened`th export.
fn said_of(state: &mut AppState, opened: u64, said: Action) -> Vec<Effect> {
    let said = Box::new(said);
    reduce(state, Action::Opening(OpeningAction::Of { opened, said }))
}

/// Shows BL-11.
#[test]
fn what_is_said_of_the_index_of_an_export_that_was_left_changes_nothing() {
    let mut state = asked();
    let first = state.opened;
    reduce(&mut state, Action::OpenPath(PathBuf::from("another")));
    let left = state.clone();
    // How far the first had got, that it is finished and that it failed all arrive late.
    let failed = Action::Opening(OpeningAction::Failed("made up".to_owned()));
    let progress = Action::IndexProgress(three_series());
    for late in [progress, Action::IndexDone, failed] {
        assert_eq!(said_of(&mut state, first, late), Vec::new());
        assert_eq!(state, left, "nothing of the export that was left");
    }
    // What is said of the export being opened is taken in as it always was.
    let second = state.opened;
    said_of(&mut state, second, Action::IndexProgress(three_series()));
    assert!(state.index.is_some() && state.opening.underway);
    let effects = said_of(&mut state, second, Action::IndexDone);
    assert!(effects.contains(&Effect::RequestThumbnails), "{effects:?}");
    assert_eq!(state.viewports[0].series, Some(id(FINE_SCAN)));
    assert!(!state.opening.underway);
}
