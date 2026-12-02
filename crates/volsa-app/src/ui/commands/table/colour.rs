//! The colours a scan is shown in: grey, each of the colour maps, and Invert. They act on the
//! scan in the active viewport, and every picture of that scan follows.

use egui::Key;
use volsa_render::ColourMap;

use super::super::{Command, Does, Place, Tab, Why};
use super::{PLAIN, alone, no_picture};
use crate::action::Action;
use crate::colours::{ColourAction, OWN_COLOURS};
use crate::state::AppState;

/// The words each map is found by.
const MAPS: &[&str] = &[
    "colour",
    "color",
    "colour map",
    "colormap",
    "palette",
    "lut",
    "false colour",
    "pseudocolour",
];

/// Show the scan in the active viewport through `map`.
fn show_in(state: &AppState, map: ColourMap) -> Action {
    let viewport = state.active;
    Action::Colour(ColourAction::Map { viewport, map })
}

/// Why the colours cannot be changed: no picture is in sight, or the one shown is stored in
/// its own colours and has no values to colour.
fn no_values_to_colour(state: &AppState) -> Option<Why> {
    if let Some(why) = no_picture(state) {
        return Some(why);
    }
    let stored_in_colour = state
        .shown_info(state.active)
        .is_some_and(|info| info.colour);
    stored_in_colour.then_some(Why::Borrowed(OWN_COLOURS))
}

/// The entries: the maps in the order of [`ColourMap::ALL`], then Invert.
pub(super) const COMMANDS: &[Command] = &[
    Command {
        id: "colour.grey",
        name: "Show in grey",
        label: ColourMap::Grey.name(),
        explains: "Black to white: how a scan is first shown",
        words: &[
            "grey",
            "gray",
            "greyscale",
            "grayscale",
            "black and white",
            "colour",
            "color",
        ],
        place: Place::Tab(Tab::View),
        why_not: no_values_to_colour,
        does: Does::Act(|state| Some(show_in(state, ColourMap::Grey))),
        ..PLAIN
    },
    Command {
        id: "colour.warm",
        name: "Show in Warm colours",
        label: ColourMap::Warm.name(),
        explains: "Black, through red and yellow, to white.\nA way of looking at the same values: \
                   the bar in the picture says which value each colour stands for.",
        words: MAPS,
        place: Place::Tab(Tab::View),
        why_not: no_values_to_colour,
        does: Does::Act(|state| Some(show_in(state, ColourMap::Warm))),
        ..PLAIN
    },
    Command {
        id: "colour.dusk",
        name: "Show in Dusk colours",
        label: ColourMap::Dusk.name(),
        explains: "Dark violet, through pink and orange, to pale yellow.\nA way of looking at the \
                   same values: the bar in the picture says which value each colour stands for.",
        words: MAPS,
        place: Place::Tab(Tab::View),
        why_not: no_values_to_colour,
        does: Does::Act(|state| Some(show_in(state, ColourMap::Dusk))),
        ..PLAIN
    },
    Command {
        id: "colour.sea",
        name: "Show in Sea colours",
        label: ColourMap::Sea.name(),
        explains: "Dark purple, through blue and green, to light yellow.\nA way of looking at the \
                   same values: the bar in the picture says which value each colour stands for.",
        words: MAPS,
        place: Place::Tab(Tab::View),
        why_not: no_values_to_colour,
        does: Does::Act(|state| Some(show_in(state, ColourMap::Sea))),
        ..PLAIN
    },
    Command {
        id: "colour.blue_to_red",
        name: "Show in blue to red",
        label: ColourMap::BlueToRed.name(),
        explains: "Blue below the middle of the window, pale grey at it, red above: for values \
                   with a sign, with the level set to the value between them.\nA way of looking \
                   at the same values: the bar in the picture says which value each colour \
                   stands for.",
        words: &[
            "colour",
            "color",
            "colour map",
            "diverging",
            "two-ended",
            "signed",
            "palette",
        ],
        place: Place::Tab(Tab::View),
        why_not: no_values_to_colour,
        does: Does::Act(|state| Some(show_in(state, ColourMap::BlueToRed))),
        ..PLAIN
    },
    Command {
        id: "colour.invert",
        name: "Invert the colours",
        label: "Invert",
        explains: "Read the colours the other way round: low values light, high values dark. \
                   The picture says \"inverted\" while it is on.",
        words: &["invert", "inverse", "negative", "reverse", "white on black"],
        key: Some(alone(Key::I, "I")),
        place: Place::Tab(Tab::View),
        why_not: no_values_to_colour,
        does: Does::Act(|state| {
            let viewport = state.active;
            Some(Action::Colour(ColourAction::Invert { viewport }))
        }),
        ..PLAIN
    },
];

/// The action that shows the scan through `map`.
pub(in crate::ui) const fn id_of(map: ColourMap) -> &'static str {
    match map {
        ColourMap::Grey => "colour.grey",
        ColourMap::Warm => "colour.warm",
        ColourMap::Dusk => "colour.dusk",
        ColourMap::Sea => "colour.sea",
        ColourMap::BlueToRed => "colour.blue_to_red",
    }
}
