//! A scan's colours in the state: chosen for the scan and not for a viewport, never for a
//! picture stored in colour, put back by Reset view, carried from one volume of a scan to the
//! next, and kept with the place the scan was left at.

use crate::action::{Action, Effect};
use crate::colours::{Colour, ColourAction, ColourMap};
use crate::places::{Place, PlacesAction};
use crate::reducer::reduce;
use crate::reducer::scene_tests::select;
use crate::reducer::tests::loaded;
use crate::state::{AppState, Layout};
use crate::testing::{
    COLOUR, FINE_SCAN, FIRST_ECHO, SECOND_ECHO, THICK_SCAN, colour_files, id, indexed,
    three_series_files, two_echoes_files,
};

const WARM: Colour = Colour {
    map: ColourMap::Warm,
    inverted: false,
};

fn map(state: &mut AppState, viewport: usize, map: ColourMap) {
    let about = ColourAction::Map { viewport, map };
    assert_eq!(reduce(state, Action::Colour(about)), Vec::new());
}

fn invert(state: &mut AppState, viewport: usize) {
    let about = ColourAction::Invert { viewport };
    assert_eq!(reduce(state, Action::Colour(about)), Vec::new());
}

/// The three-series export read through, with what is kept for it read: nothing.
fn opened() -> AppState {
    let mut state = loaded();
    reduce(&mut state, Action::IndexDone);
    read(&mut state, &[]);
    state
}

/// A worker reports what is kept for the export that is open.
fn read(state: &mut AppState, places: &[(&str, Place)]) -> Vec<Effect> {
    let places = places.iter().map(|(series, place)| (id(series), *place));
    let report = PlacesAction::Loaded {
        opened: state.opened,
        places: places.collect(),
        first: None,
        locks: Vec::new(),
    };
    reduce(state, Action::Places(report))
}

/// The places an action asked to be written.
fn written(effects: &[Effect]) -> Vec<(String, Place)> {
    let stores = effects.iter().filter_map(|effect| match effect {
        Effect::StorePlaces { places, .. } => Some(places),
        _ => None,
    });
    let places = stores.flatten();
    places
        .map(|(series, place)| (series.0.clone(), *place))
        .collect()
}

/// Shows CM-05.
#[test]
fn a_scan_is_grey_until_a_map_is_chosen_and_then_every_picture_of_it_is_in_that_map() {
    let mut state = opened();
    reduce(&mut state, Action::SetLayout(Layout::TwoByTwo));
    select(&mut state, 1, FINE_SCAN);
    select(&mut state, 2, THICK_SCAN);
    select(&mut state, 0, FINE_SCAN);
    assert!(state.colour_in(0).is_plain_grey() && state.colour_of_scene().is_plain_grey());
    map(&mut state, 1, ColourMap::Warm);
    // The other viewport on the scan, and the planes, which show the active viewport's scan.
    assert_eq!((state.colour_in(0), state.colour_in(1)), (WARM, WARM));
    assert_eq!(state.scene.series, Some(id(FINE_SCAN)));
    assert_eq!(state.colour_of_scene(), WARM);
    // Another scan, and a viewport that shows nothing, are as they were.
    assert!(state.colour_in(2).is_plain_grey());
    assert!(state.colour_in(3).is_plain_grey() && state.colour_in(99).is_plain_grey());
    // The scan keeps its colours when it leaves the viewport and comes back.
    select(&mut state, 1, THICK_SCAN);
    assert!(state.colour_in(1).is_plain_grey());
    select(&mut state, 1, FINE_SCAN);
    assert_eq!(state.colour_in(1), WARM);
}

/// Shows CM-05.
#[test]
fn invert_turns_the_map_round_and_back_and_a_new_map_stays_inverted() {
    let mut state = opened();
    invert(&mut state, 0);
    let inverted_grey = Colour {
        map: ColourMap::Grey,
        inverted: true,
    };
    assert_eq!(state.colour_in(0), inverted_grey);
    map(&mut state, 0, ColourMap::Sea);
    let inverted_sea = Colour {
        map: ColourMap::Sea,
        inverted: true,
    };
    assert_eq!(state.colour_in(0), inverted_sea);
    invert(&mut state, 0);
    assert_eq!(state.colour_in(0).map, ColourMap::Sea);
    assert!(!state.colour_in(0).inverted);
    map(&mut state, 0, ColourMap::Grey);
    assert!(state.colour_in(0).is_plain_grey());
}

/// Shows CM-07.
#[test]
fn a_picture_stored_in_colour_takes_no_map_and_is_never_inverted() {
    let files = [three_series_files(), colour_files()].concat();
    let mut state = AppState::default();
    reduce(&mut state, Action::IndexProgress(indexed(files)));
    select(&mut state, 0, COLOUR);
    let before = state.clone();
    map(&mut state, 0, ColourMap::Dusk);
    invert(&mut state, 0);
    assert_eq!(state, before);
    assert!(state.colour_in(0).is_plain_grey());
    assert_eq!(state.coloured_series(0), None);
    // Nor is one kept for it taken up, should a file hold one.
    let kept = Place::fresh(2).coloured(WARM);
    read(&mut state, &[(COLOUR, kept)]);
    assert!(state.colours.of(&id(COLOUR)).is_plain_grey());
}

/// Shows CM-10.
#[test]
fn reset_view_shows_the_scan_in_grey_again() {
    let mut state = opened();
    map(&mut state, 0, ColourMap::Dusk);
    invert(&mut state, 0);
    reduce(&mut state, Action::ResetView(0));
    assert!(state.colour_in(0).is_plain_grey());
    // A scan never coloured is left alone: nothing is noted for it.
    let mut untouched = opened();
    let before = untouched.clone();
    reduce(&mut untouched, Action::ResetView(0));
    assert_eq!(untouched.colours, before.colours);
}

/// Shows CM-10.
#[test]
fn the_next_volume_of_a_scan_is_coloured_as_the_one_it_was_stepped_from() {
    let mut state = AppState::default();
    reduce(
        &mut state,
        Action::IndexProgress(indexed(two_echoes_files())),
    );
    reduce(&mut state, Action::IndexDone);
    read(&mut state, &[]);
    select(&mut state, 0, FIRST_ECHO);
    map(&mut state, 0, ColourMap::Warm);
    reduce(&mut state, Action::StepVolume { viewport: 0, by: 1 });
    assert_eq!(state.viewports[0].series, Some(id(SECOND_ECHO)));
    assert_eq!(state.colour_in(0), WARM);
    // A volume whose colours were chosen keeps its own.
    map(&mut state, 0, ColourMap::Sea);
    let back = Action::StepVolume {
        viewport: 0,
        by: -1,
    };
    reduce(&mut state, back);
    assert_eq!(state.colour_in(0), WARM);
    reduce(&mut state, Action::StepVolume { viewport: 0, by: 1 });
    assert_eq!(state.colour_in(0).map, ColourMap::Sea);
}

/// Shows CM-10.
#[test]
fn opening_another_export_forgets_the_colours_chosen() {
    let mut state = opened();
    map(&mut state, 0, ColourMap::Warm);
    reduce(&mut state, Action::OpenPath("elsewhere".into()));
    assert_eq!(state.colours, crate::colours::Colours::default());
}

/// Shows CM-10.
#[test]
fn a_scans_colours_are_written_with_its_place_and_taken_up_when_it_is_opened_again() {
    let mut state = opened();
    map(&mut state, 0, ColourMap::Dusk);
    invert(&mut state, 0);
    let dusk = state.colour_in(0);
    // Written when the scan leaves its viewport, as its slice and window are.
    let effects = select(&mut state, 0, THICK_SCAN);
    let left = Place::fresh(64).coloured(dusk);
    assert_eq!(written(&effects), [(FINE_SCAN.to_owned(), left)]);
    assert_eq!((left.map, left.inverted), (ColourMap::Dusk, true));
    // And asked to be kept at any time, once, while it is not what the file holds.
    map(&mut state, 0, ColourMap::Sea);
    let keep = || Action::Places(PlacesAction::Keep);
    let kept = written(&reduce(&mut state, keep()));
    assert_eq!(kept.len(), 1, "{kept:?}");
    let (thick, sea) = (kept[0].0.as_str(), kept[0].1);
    assert_eq!((thick, sea.colour().map), (THICK_SCAN, ColourMap::Sea));
    assert_eq!(written(&reduce(&mut state, keep())), []);
    // Opened again in another run, the scans are coloured as they were left.
    let mut again = loaded();
    reduce(&mut again, Action::IndexDone);
    assert!(again.colour_in(0).is_plain_grey());
    read(&mut again, &[(FINE_SCAN, left), (THICK_SCAN, sea)]);
    assert_eq!(again.colours.of(&id(FINE_SCAN)), dusk);
    assert_eq!(again.colours.of(&id(THICK_SCAN)).map, ColourMap::Sea);
    assert_eq!(again.colour_in(0), dusk, "and so is the picture of it");
    // Nothing is due to be written: it is as the file has it.
    assert_eq!(written(&reduce(&mut again, keep())), []);
}

/// Shows CM-10.
#[test]
fn what_is_kept_does_not_undo_colours_chosen_before_it_was_read() {
    let mut state = loaded();
    reduce(&mut state, Action::IndexDone);
    map(&mut state, 0, ColourMap::Grey);
    read(&mut state, &[(FINE_SCAN, Place::fresh(64).coloured(WARM))]);
    assert!(state.colour_in(0).is_plain_grey(), "the person chose grey");
    // And a place kept before there were maps leaves a scan grey.
    let mut plain = loaded();
    reduce(&mut plain, Action::IndexDone);
    read(&mut plain, &[(FINE_SCAN, Place::fresh(64))]);
    assert!(plain.colour_in(0).is_plain_grey());
}
