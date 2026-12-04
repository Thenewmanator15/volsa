//! The colours in the list of actions: an entry for each map and one for Invert, in the View
//! tab, found by the words a person would look for, and greyed with a reason where a picture
//! has no values to colour.

use egui::Key;
use volsa_render::ColourMap;

use super::super::keys::Held;
use super::*;
use crate::colours::{ColourAction, OWN_COLOURS};
use crate::testing::{COLOUR, colour_files, id, indexed, thick_scan_ready, three_series_files};

/// What an entry does to `state`, for one that changes it.
fn acted(id: &str, state: &AppState) -> Option<Action> {
    let Does::Act(act) = find(id).expect("listed").does else {
        panic!("{id} changes the state");
    };
    act(state)
}

/// A state showing the made-up pictures stored in colour.
fn on_pictures_in_colour() -> AppState {
    let files = [three_series_files(), colour_files()].concat();
    let mut state = AppState::default();
    crate::reduce(&mut state, Action::IndexProgress(indexed(files)));
    let (viewport, series) = (0, id(COLOUR));
    crate::reduce(&mut state, Action::SelectSeries { viewport, series });
    state
}

/// Shows CM-06.
#[test]
fn each_map_is_an_entry_of_the_view_tab_that_shows_the_scan_in_it() {
    let mut state = thick_scan_ready();
    state.layout = crate::state::Layout::TwoAcross;
    state.active = 1;
    state.viewports[1] = state.viewports[0].clone();
    for map in ColourMap::ALL {
        let command = find(colour_id(map)).expect("listed");
        assert_eq!(command.label, map.name());
        assert_eq!(command.place, Place::Tab(Tab::View));
        assert!(command.profiles.is_empty(), "offered for every scan");
        assert!(command.key.is_none(), "{} has a key", command.id);
        // What it runs through is said first, as the map itself says it.
        assert!(
            command.explains.starts_with(map.runs()),
            "{}",
            command.explains
        );
        let viewport = 1;
        let shown = Action::Colour(ColourAction::Map { viewport, map });
        assert_eq!(
            acted(command.id, &state),
            Some(shown),
            "the active viewport"
        );
        assert_eq!((command.why_not)(&state), None);
    }
    let ids: Vec<&str> = ColourMap::ALL.map(colour_id).to_vec();
    let listed: Vec<&str> = all()
        .iter()
        .map(|command| command.id)
        .filter(|id| id.starts_with("colour.") && *id != "colour.invert")
        .collect();
    assert_eq!(listed, ids, "one entry a map, in the maps' order");
}

/// Shows CM-06.
#[test]
fn every_map_but_grey_says_that_it_is_a_way_of_looking_and_where_its_values_are() {
    for map in ColourMap::ALL.into_iter().skip(1) {
        let says = find(colour_id(map)).expect("listed").explains;
        let honest = "A way of looking at the same values: the bar in the picture says which \
                      value each colour stands for.";
        assert!(says.ends_with(honest), "{map:?}: {says}");
    }
}

/// Shows CM-06.
#[test]
fn invert_is_an_entry_with_the_key_i_that_turns_the_colours_of_the_active_viewport() {
    let state = thick_scan_ready();
    let invert = find("colour.invert").expect("listed");
    assert_eq!(invert.place, Place::Tab(Tab::View));
    assert_eq!(
        invert.key.map(|key| (key.key, key.shown)),
        Some((Key::I, "I"))
    );
    let turned = Action::Colour(ColourAction::Invert { viewport: 0 });
    assert_eq!(acted("colour.invert", &state), Some(turned.clone()));
    let pressed = for_key(Key::I, Held::default(), &state).expect("the key is taken");
    assert_eq!(pressed.id, "colour.invert");
    assert!(invert.explains.contains("inverted"), "{}", invert.explains);
}

/// Shows CM-06.
#[test]
fn the_colours_are_found_by_the_words_a_person_would_look_for() {
    let found = |word: &str| {
        let has = |command: &&Command| command.words.contains(&word);
        all()
            .iter()
            .filter(has)
            .map(|command| command.id)
            .collect::<Vec<_>>()
    };
    for word in ["colour", "color"] {
        assert_eq!(found(word).len(), 5, "{word}: {:?}", found(word));
    }
    assert!(found("palette").contains(&"colour.warm"));
    assert!(found("lut").contains(&"colour.sea"));
    assert_eq!(found("greyscale"), ["colour.grey"]);
    assert_eq!(found("negative"), ["colour.invert"]);
    assert_eq!(found("diverging"), ["colour.blue_to_red"]);
}

/// Shows CM-07.
#[test]
fn a_picture_stored_in_colour_is_offered_no_map_and_says_why() {
    let pictures = on_pictures_in_colour();
    let nothing = AppState::default();
    let ids = ColourMap::ALL
        .map(colour_id)
        .into_iter()
        .chain(["colour.invert"]);
    for id in ids {
        let why = find(id).expect("listed").why_not;
        assert_eq!(why(&pictures).as_deref(), Some(OWN_COLOURS), "{id}");
        assert_eq!(
            why(&nothing).as_deref(),
            Some("Open a scan to see it here.")
        );
    }
    assert!(OWN_COLOURS.ends_with('.'));
    // And the key does nothing there.
    assert!(
        for_key(Key::I, Held::default(), &pictures).is_some(),
        "it is still the key"
    );
    assert!(crate::ui::keys::pressed(Key::I, Held::default(), &pictures).is_none());
}
