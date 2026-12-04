//! The Colour part of the View tab: under Brightness, a button for each map and the switch
//! that inverts, for the scan in the active viewport.

use volsa_render::ColourMap;

use super::super::show as show_tab;
use crate::action::Action;
use crate::colours::ColourAction;
use crate::state::AppState;
use crate::testing::{COLOUR, colour_files, id, indexed, showing_a_scan_of, three_series_files};
use crate::ui::hand::Hand;

/// Where the first of some words is written, top to bottom, in the tab drawn for `state`.
fn heights(state: &AppState, words: &[&str]) -> Vec<f32> {
    let hand = Hand::new(320.0, 900.0);
    let seen = hand.settle(&mut |ui| {
        let _ = show_tab(ui, state, &mut Vec::new());
    });
    let top = |word: &&str| {
        let at = seen.text_bounds(word);
        at.unwrap_or_else(|| panic!("{word:?} is not written: {:?}", seen.words))
            .top()
    };
    words.iter().map(top).collect()
}

/// Shows CM-06.
#[test]
fn the_maps_and_invert_are_under_brightness_and_above_orientation() {
    let state = showing_a_scan_of("MR", None);
    let mut words = vec!["Brightness", "Colour"];
    words.extend(ColourMap::ALL.map(ColourMap::name));
    words.extend(["Invert the colours", "Orientation"]);
    let tops = heights(&state, &words);
    let (colour, orientation) = (tops[1], tops[tops.len() - 1]);
    assert!(tops[0] < colour, "under Brightness");
    for (word, top) in words.iter().zip(&tops).skip(2).take(6) {
        assert!(colour < *top && *top < orientation, "{word} at {top}");
    }
    // Invert is beneath the maps.
    let lowest_map = tops[2..7].iter().copied().fold(0.0, f32::max);
    assert!(tops[7] > lowest_map);
}

/// Shows CM-06.
#[test]
fn a_map_pressed_shows_the_scan_of_the_active_viewport_in_it() {
    let state = showing_a_scan_of("CT", None);
    let hand = Hand::new(320.0, 900.0);
    for (name, wanted) in [
        (
            "Show in Sea colours",
            ColourAction::Map {
                viewport: 0,
                map: ColourMap::Sea,
            },
        ),
        ("Invert the colours", ColourAction::Invert { viewport: 0 }),
    ] {
        let mut actions = Vec::new();
        let mut draw = |ui: &mut egui::Ui| {
            let _ = show_tab(ui, &state, &mut actions);
        };
        hand.settle(&mut draw);
        assert!(
            hand.click_named(name, &mut draw),
            "no button named {name:?}"
        );
        assert_eq!(actions, [Action::Colour(wanted)], "{name}");
    }
}

/// Shows CM-07.
#[test]
fn for_a_picture_stored_in_colour_the_buttons_are_there_and_do_nothing() {
    let files = [three_series_files(), colour_files()].concat();
    let mut state = AppState::default();
    crate::reduce(&mut state, Action::IndexProgress(indexed(files)));
    let (viewport, series) = (0, id(COLOUR));
    crate::reduce(&mut state, Action::SelectSeries { viewport, series });
    let hand = Hand::new(320.0, 900.0);
    let mut actions = Vec::new();
    let mut draw = |ui: &mut egui::Ui| {
        let _ = show_tab(ui, &state, &mut actions);
    };
    let seen = hand.settle(&mut draw);
    assert!(
        seen.words.iter().any(|word| word == "Warm"),
        "{:?}",
        seen.words
    );
    // A greyed button is not pressed: nothing is asked for.
    let _ = hand.click_named("Show in Warm colours", &mut draw);
    let _ = hand.click_named("Invert the colours", &mut draw);
    assert_eq!(actions, []);
}
