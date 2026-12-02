//! The Colour part of the View tab: the maps the scan in the active viewport can be shown in,
//! the one in use drawn pressed, and the switch that reads it backwards. For a picture stored
//! in colour, and with no picture in sight, the buttons are greyed and each says why.

use egui::Ui;
use volsa_render::ColourMap;

use super::super::super::commands::{Request, colour_id};
use super::super::{even, offer};
use super::switch;
use crate::action::Action;
use crate::state::AppState;

/// Draw the maps and the Invert switch for the scan in the active viewport.
pub(super) fn show(
    ui: &mut Ui,
    state: &AppState,
    actions: &mut Vec<Action>,
    asked: &mut Vec<Request>,
) {
    let colour = state.colour_in(state.active);
    let ids = ColourMap::ALL.map(colour_id);
    even::buttons(ui, &ids, state, |ui, id| {
        let in_use = id == colour_id(colour.map);
        offer(ui, id, state, Some(in_use), actions, asked);
    });
    switch(ui, "colour.invert", state, colour.inverted, actions, asked);
}

#[cfg(test)]
mod tests;
