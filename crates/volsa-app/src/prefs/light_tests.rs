//! The choice of light, kept between runs with the rest of the preferences.

use super::*;
use crate::reducer::reduce;

/// Shows LT-12.
#[test]
fn the_light_starts_lit_and_is_kept_as_the_person_leaves_it() {
    assert_eq!(Prefs::default().light, "lit");
    let mut state = AppState::default();
    assert!(state.scene.lit);
    reduce(&mut state, Action::SceneLit(false));
    let prefs = Prefs::of(&state, Arrangement::default());
    assert_eq!(prefs.light, "even");
    let folder = tempfile::tempdir().expect("a temporary folder");
    save(folder.path(), &prefs).expect("saves");
    assert_eq!(load(folder.path()).light, "even");
}

/// Shows LT-12.
#[test]
fn a_run_starts_in_the_light_the_run_before_left() {
    let even = Prefs {
        light: "even".to_owned(),
        ..Prefs::default()
    };
    let mut state = AppState::default();
    let asked = even.actions(&state);
    assert_eq!(asked, [Action::SceneLit(false)]);
    for action in asked {
        reduce(&mut state, action);
    }
    assert!(!state.scene.lit);
    assert_eq!(even.actions(&state), [], "and asks nothing more");
    assert_eq!(Prefs::default().actions(&state), [Action::SceneLit(true)]);
}

/// Shows LT-12.
#[test]
fn a_file_that_says_nothing_of_the_light_or_something_else_is_lit() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let light_of = |text: &str| {
        std::fs::write(folder.path().join(FILE), text).expect("writes");
        load(folder.path()).light
    };
    assert_eq!(light_of(r#"{"viewports": 2}"#), "lit");
    assert_eq!(light_of(r#"{"light": "even"}"#), "even");
    assert_eq!(light_of(r#"{"light": "candle"}"#), "lit");
}

/// Shows LT-12.
#[test]
fn the_light_stays_the_persons_choice_when_another_scan_or_folder_is_opened() {
    use crate::testing::{THICK_SCAN, id, three_series};
    let mut state = AppState::default();
    reduce(&mut state, Action::SceneLit(false));
    reduce(&mut state, Action::IndexProgress(three_series()));
    let (viewport, series) = (0, id(THICK_SCAN));
    reduce(&mut state, Action::SelectSeries { viewport, series });
    assert!(!state.scene.lit, "a scene started afresh keeps it");
    reduce(&mut state, Action::OpenPath("elsewhere".into()));
    assert!(
        !state.scene.lit,
        "and so does a window emptied for another folder"
    );
    reduce(&mut state, Action::SceneLit(true));
    assert!(state.scene.lit);
}
