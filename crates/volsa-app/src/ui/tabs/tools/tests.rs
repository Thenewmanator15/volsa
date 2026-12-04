//! The Tools tab: labelling a brain scan under "Part of Volsa", and under "Added by you" the
//! plugins the person added, with the button that adds one.

use super::*;
use crate::labelling::LabellingAction;
use crate::plugins::PluginEntry;
use crate::ui::hand::Hand;
use crate::ui::tabs::made_up::{able, open_folds, sweep_tools, tools_written};

/// The least wide a panel's contents are, in points: 260 less its margins and its bar.
const NARROW: f32 = 236.0;

/// Where the first piece of text that is `line` comes among those written.
fn at(words: &str, line: &str) -> usize {
    let lines: Vec<&str> = words.lines().collect();
    let found = lines.iter().position(|one| *one == line);
    found.unwrap_or_else(|| panic!("{line:?} is written: {words}"))
}

/// A computer that can label, with one plugin added whose files failed their check.
fn with_a_plugin(folder: &str, why: &str) -> AppState {
    let mut state = able();
    state.plugins.entries = vec![PluginEntry::broken(folder, why.to_owned())];
    state
}

/// Click on the button a screen reader calls `name`, with the tab drawn tall enough to hold all
/// of it, and gather what was asked for.
fn pressed(state: &AppState, name: &str) -> (Vec<Action>, Vec<Request>) {
    let (mut actions, mut requests) = (Vec::new(), Vec::new());
    let hand = Hand::new(NARROW, 1400.0);
    open_folds(&hand.ctx);
    let found = hand.click_named(name, &mut |ui| {
        requests.extend(show(ui, state, &mut actions));
    });
    assert!(found, "there is a button called {name:?}");
    (actions, requests)
}

/// Shows UI-01 and UI-27.
#[test]
fn the_tools_tab_lists_labelling_under_part_of_volsa_and_then_what_was_added() {
    let state = able();
    let said = tools_written(&state);
    let order = [
        "Part of Volsa",
        "Label this brain scan",
        "Label this scan",
        "Added by you",
        "Add a plugin…",
    ];
    let places: Vec<usize> = order.iter().map(|line| at(&said, line)).collect();
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{said}");
    let (actions, requests) = sweep_tools(&state);
    assert!(
        requests.contains(&Request::LabelScan),
        "the button asks the window to label the scan: {requests:?}"
    );
    let itself =
        |action: &Action| matches!(action, Action::Labelling(LabellingAction::LabelScan { .. }));
    assert!(!actions.iter().any(itself), "and does not label it itself");
}

#[test]
fn adding_a_plugin_is_asked_of_the_window_which_has_the_folder_chosen() {
    let state = able();
    let (actions, requests) = pressed(&state, "Add a plugin…");
    assert!(requests.contains(&Request::AddPlugin), "{requests:?}");
    let about_plugins = |action: &Action| matches!(action, Action::Plugins(_));
    assert!(
        !actions.iter().any(about_plugins),
        "nothing is added until a folder is chosen and its card is read: {actions:?}"
    );
}

/// Shows UI-27.
#[test]
fn a_plugin_the_person_added_is_listed_under_added_by_you_and_can_be_removed() {
    let why = "This plugin's files have changed since it was added. Remove it and add it again.";
    let state = with_a_plugin("made-up-folder", why);
    let said = tools_written(&state);
    assert!(said.contains("made-up-folder"), "{said}");
    assert!(said.contains(why), "why it cannot be run: {said}");
    assert!(
        at(&said, "Added by you") > at(&said, "Label this brain scan"),
        "after what is part of Volsa: {said}"
    );
    let (actions, _) = pressed(&state, "Remove");
    let remove = Action::Plugins(crate::plugins::PluginAction::Remove(
        "made-up-folder".to_owned(),
    ));
    assert!(actions.contains(&remove), "{actions:?}");
    let run = |action: &Action| {
        matches!(
            action,
            Action::Plugins(crate::plugins::PluginAction::Run { .. })
        )
    };
    assert!(
        !actions.iter().any(run),
        "one whose files failed their check is not run"
    );
}

#[test]
fn a_plugin_with_long_words_does_not_widen_the_narrowest_panel() {
    let long = "a-very-long-made-up-folder-name-that-goes-on-and-on-and-on-and-on-and-on";
    let state = with_a_plugin(long, &long.replace('-', " "));
    let right = std::cell::Cell::new(0.0);
    let draw = &mut |ui: &mut Ui| {
        let _ = show(ui, &state, &mut Vec::new());
        right.set(ui.min_rect().right());
    };
    let _ = Hand::new(NARROW, 900.0).settle(draw);
    assert!(right.get() <= NARROW + 0.5, "{} points across", right.get());
}

/// Shows VN-01.
#[test]
fn highlight_veins_comes_after_labelling_and_its_button_highlights_them() {
    let state = able();
    let said = tools_written(&state);
    assert!(
        at(&said, "Label this scan") < at(&said, "Highlight veins"),
        "{said}"
    );
    assert!(said.contains("not a trained model"), "{said}");
    let (actions, _) = pressed(&state, "Highlight veins");
    let finds = |action: &Action| matches!(action, Action::Labelling(LabellingAction::FindVeins));
    assert!(actions.iter().any(finds), "{actions:?}");
}

/// Shows VN-05.
#[test]
fn once_found_the_veins_are_a_switch_that_shows_and_hides_them() {
    let (mut state, _) = crate::testing::labelled_head();
    state.labels.parts[1].name = volsa_segment::VEINS_PART.to_owned();
    let said = tools_written(&state);
    assert!(said.contains("Show veins"), "{said}");
    let (actions, _) = sweep_tools(&state);
    assert!(
        actions.contains(&Action::PartShow {
            part: 1,
            shown: false
        }),
        "the switch hides them: {actions:?}"
    );
    let finds = |action: &Action| matches!(action, Action::Labelling(LabellingAction::FindVeins));
    assert!(!actions.iter().any(finds), "and does not look again");
}

/// A computer that can label, showing the 30-slice series named as GE names its phase, with
/// the echo time and field strength its files would give.
fn phase_shown() -> AppState {
    let mut state = able();
    let index = state.index.as_mut().expect("indexed");
    let thick = crate::testing::id(crate::testing::THICK_SCAN);
    let listed = index
        .series
        .iter_mut()
        .find(|listed| listed.info.id == thick);
    let info = &mut listed.expect("listed").info;
    info.description = "FILT_PHA: 3D Ax eSWAN".to_owned();
    info.scan.echo_ms = Some(25.0);
    info.scan.field_t = Some(3.0);
    state
}

/// Shows QS-01.
#[test]
fn a_phase_series_is_offered_a_susceptibility_map_whose_button_makes_it() {
    let state = phase_shown();
    let said = tools_written(&state);
    assert!(
        at(&said, "Highlight veins") < at(&said, "Susceptibility map"),
        "{said}"
    );
    assert!(said.contains("Make a susceptibility map"), "{said}");
    assert!(
        said.contains("Approximate") && said.contains("Not a measurement"),
        "what it is, and is not, is said under it: {said}"
    );
    let (actions, _) = pressed(&state, "Make a susceptibility map");
    let makes = Action::Labelling(LabellingAction::MakeSusceptibility);
    assert!(actions.contains(&makes), "{actions:?}");
}

/// Shows QS-01.
#[test]
fn a_series_that_is_not_phase_is_offered_no_map() {
    let said = tools_written(&able());
    assert!(!said.contains("Susceptibility map"), "{said}");
}

/// Shows QS-02.
#[test]
fn why_no_map_can_be_made_is_said_under_the_button() {
    let mut state = phase_shown();
    let index = state.index.as_mut().expect("indexed");
    for listed in &mut index.series {
        listed.info.scan.echo_ms = None;
    }
    let said = tools_written(&state);
    assert!(said.contains("echo time and field strength"), "{said}");
    let mut state = phase_shown();
    state.scene.map = crate::scene::MapState::Making;
    let said = tools_written(&state);
    assert!(said.contains("being worked out"), "{said}");
}

/// Shows QS-05.
#[test]
fn while_the_map_is_shown_its_button_goes_back_to_the_phase() {
    let mut state = phase_shown();
    state.scene.map = crate::scene::MapState::Shown;
    let said = tools_written(&state);
    assert!(said.contains("in place of the phase"), "{said}");
    assert!(!said.contains("Make a susceptibility map"), "{said}");
    let (actions, _) = pressed(&state, "Back to the phase");
    let back = Action::Labelling(LabellingAction::BackToPhase);
    assert!(actions.contains(&back), "{actions:?}");
}

/// Shows PL-25.
#[test]
fn a_plugins_entry_shows_and_hides_every_part_it_made_while_they_are_open() {
    let (mut state, _) = crate::testing::labelled_head();
    let mut entry = PluginEntry::broken("example.vessels", String::new());
    entry.id = "example.vessels".to_owned();
    entry.checked = Ok(());
    state.plugins.entries = vec![entry];
    let written = tools_written(&state);
    assert!(
        !written.contains("Show on the scan"),
        "not another's labels: {written}"
    );
    let added = volsa_labels::Added {
        id: "example.vessels".to_owned(),
        ..volsa_labels::Added::default()
    };
    state.labels.made = Some(volsa_labels::Made {
        added: Some(added),
        ..volsa_labels::Made::default()
    });
    let parts = state.labels.parts.len();
    let (actions, _) = pressed(&state, "Show on the scan");
    let hidden: Vec<Action> = (0..parts)
        .map(|part| Action::PartShow { part, shown: false })
        .collect();
    assert_eq!(actions, hidden);
    assert!(tools_written(&state).contains("Strength"));
}
