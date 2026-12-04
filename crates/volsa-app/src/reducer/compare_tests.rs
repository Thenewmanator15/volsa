//! Comparing two scans in one slice view: begun, the line moved and flicked, each scan's own
//! window, ended by the person or by the view showing another scan, and what is greyed.

use volsa_core::WindowLevel;

use super::*;
use crate::compare::{CompareAction, HALF, NOT_LINED_UP, Readiness, why_not};
use crate::state::PresetWindows;
use crate::testing::{FINE_SCAN, SCOUT, THICK_SCAN, colour_files, id, indexed, thick_scan_ready};

fn compare(state: &mut AppState, with: &str) -> Vec<Effect> {
    let with = id(with);
    reduce(
        state,
        Action::Compare(CompareAction::Start { viewport: 0, with }),
    )
}

fn comparing() -> AppState {
    let mut state = thick_scan_ready();
    compare(&mut state, FINE_SCAN);
    state
}

fn line(state: &AppState) -> f32 {
    state.comparing(0).expect("comparing").line
}

#[test]
fn comparing_builds_the_other_scan_and_shows_both_halves_as_scanned() {
    let mut state = thick_scan_ready();
    let effects = compare(&mut state, FINE_SCAN);
    assert!(
        effects.contains(&Effect::BuildSecond {
            series: id(FINE_SCAN)
        }),
        "{effects:?}"
    );
    let frames = Effect::RequestFrames {
        series: id(FINE_SCAN),
        around: 32,
    };
    assert!(effects.contains(&frames), "{effects:?}");
    let it = state.comparing(0).expect("comparing");
    assert_eq!(
        (it.of.clone(), it.with.clone()),
        (id(THICK_SCAN), id(FINE_SCAN))
    );
    assert_eq!(it.line, HALF);
    assert!(
        !it.same_sitting,
        "the made-up files name no Frame of Reference"
    );
    assert_eq!(it.lining_words(), [NOT_LINED_UP]);
    assert_eq!(it.ready, Readiness::Reading { done: 0, of: 0 });
    assert_eq!(
        state.viewports[0].series,
        Some(id(THICK_SCAN)),
        "what is shown stays"
    );
}

/// Shows WP-10.
#[test]
fn the_line_is_moved_kept_in_the_view_and_flicked_from_one_scan_to_the_other() {
    let mut state = comparing();
    let act = |state: &mut AppState, action| reduce(state, Action::Compare(action));
    act(
        &mut state,
        CompareAction::Line {
            viewport: 0,
            at: 0.3,
        },
    );
    assert_eq!(line(&state), 0.3);
    act(
        &mut state,
        CompareAction::Nudge {
            viewport: 0,
            by: -0.5,
        },
    );
    assert_eq!(line(&state), 0.0, "kept within the view");
    act(
        &mut state,
        CompareAction::Line {
            viewport: 0,
            at: 0.7,
        },
    );
    let mut seen = Vec::new();
    for _ in 0..4 {
        act(&mut state, CompareAction::Flick(0));
        seen.push(line(&state));
    }
    assert_eq!(
        seen,
        [1.0, 0.0, HALF, 1.0],
        "all of one, all of the other, half and half"
    );
}

/// Shows WP-11.
#[test]
fn the_window_changed_is_that_of_the_side_last_pointed_at() {
    let mut state = comparing();
    let presets: PresetWindows = std::array::from_fn(|at| WindowLevel::new(at as f32 * 10.0, 99.0));
    let ready = Action::FrameReady {
        series: id(FINE_SCAN),
        slice: 32,
        windows: presets,
    };
    reduce(&mut state, ready);
    assert_eq!(
        state.comparing(0).expect("comparing").wl,
        presets[0],
        "its own first window"
    );
    let first = state.viewports[0].wl;
    let side = |right| Action::Compare(CompareAction::Side { viewport: 0, right });
    reduce(&mut state, side(true));
    let wanted = WindowLevel::new(40.0, 400.0);
    reduce(
        &mut state,
        Action::SetWindow {
            viewport: 0,
            wl: wanted,
        },
    );
    assert_eq!(state.comparing(0).expect("comparing").wl, wanted);
    assert_eq!(state.viewports[0].wl, first, "the scan shown keeps its own");
    reduce(
        &mut state,
        Action::ApplyPreset {
            viewport: 0,
            preset: 1,
        },
    );
    assert_eq!(state.comparing(0).expect("comparing").wl, presets[1]);
    reduce(&mut state, side(false));
    reduce(
        &mut state,
        Action::SetWindow {
            viewport: 0,
            wl: wanted,
        },
    );
    assert_eq!(state.viewports[0].wl, wanted);
    assert_eq!(state.comparing(0).expect("comparing").wl, presets[1]);
}

/// Shows WP-08.
#[test]
fn stopping_or_showing_another_scan_ends_the_comparison_and_lets_the_other_scan_go() {
    let mut state = comparing();
    let effects = reduce(&mut state, Action::Compare(CompareAction::Stop(0)));
    assert!(state.comparing(0).is_none());
    assert!(effects.contains(&Effect::DropSecond), "{effects:?}");
    let mut state = comparing();
    let shown = Action::SelectSeries {
        viewport: 0,
        series: id(SCOUT),
    };
    let effects = reduce(&mut state, shown);
    assert!(state.compared().is_none());
    assert!(effects.contains(&Effect::DropSecond), "{effects:?}");
}

/// Shows WP-12.
#[test]
fn what_the_workers_say_of_the_scan_compared_is_kept_with_the_comparison() {
    let mut state = comparing();
    let said = |action| Action::Compare(action);
    let series = id(FINE_SCAN);
    reduce(
        &mut state,
        said(CompareAction::Progress {
            series: series.clone(),
            done: 8,
            of: 64,
        }),
    );
    let ready = |state: &AppState| state.comparing(0).expect("comparing").ready.clone();
    assert_eq!(ready(&state), Readiness::Reading { done: 8, of: 64 });
    reduce(
        &mut state,
        said(CompareAction::Ready {
            series: series.clone(),
            halved: 1,
        }),
    );
    assert_eq!(ready(&state), Readiness::Ready { halved: 1 });
    assert!(state.comparing(0).expect("comparing").halved());
    let reason = "made-up reason".to_owned();
    reduce(
        &mut state,
        said(CompareAction::Failed {
            series,
            reason: reason.clone(),
        }),
    );
    assert_eq!(ready(&state), Readiness::Failed(reason));
}

/// Shows WP-13.
#[test]
fn comparing_is_greyed_with_a_reason_where_the_scan_shown_cannot_be_drawn_whole() {
    assert!(why_not(&AppState::default(), 0).is_some(), "nothing shown");
    assert_eq!(why_not(&thick_scan_ready(), 0), None);
    let mut colour = AppState::default();
    reduce(&mut colour, Action::IndexProgress(indexed(colour_files())));
    let series = colour.index.as_ref().expect("indexed").series[0]
        .info
        .id
        .clone();
    reduce(
        &mut colour,
        Action::SelectSeries {
            viewport: 0,
            series,
        },
    );
    let why = why_not(&colour, 0).expect("greyed");
    assert!(why.contains("colour"), "{why}");
    let mut halved = thick_scan_ready();
    halved.scene.halved = 1;
    assert!(why_not(&halved, 0).is_some());
    // Greyed, it does nothing.
    let effects = compare(&mut halved, FINE_SCAN);
    assert_eq!(effects, []);
    assert!(halved.compared().is_none());
}

/// Shows WP-13.
#[test]
fn a_scan_is_not_compared_with_itself_nor_with_one_that_cannot_be() {
    let mut state = thick_scan_ready();
    assert_eq!(compare(&mut state, THICK_SCAN), []);
    assert_eq!(compare(&mut state, "not listed"), []);
    assert!(state.compared().is_none());
}

/// Shows WP-13.
#[test]
fn nothing_is_compared_while_an_export_is_still_being_read() {
    // Found in a picture of the window: a scan compared before its export had been read
    // through was built from the few slices listed so far.
    let mut state = thick_scan_ready();
    state.opening.underway = true;
    assert!(why_not(&state, 0).is_some_and(|why| why.starts_with("Wait")));
    assert_eq!(compare(&mut state, FINE_SCAN), []);
    assert!(state.compared().is_none());
}
