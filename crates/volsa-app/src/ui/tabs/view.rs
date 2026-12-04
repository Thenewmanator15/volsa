//! The View tab: brightness, colour, which way round the patient is drawn, playing through the
//! slices and stepping between volumes, mirroring, turning and fitting the picture, and showing
//! the patient's details; under More, the window as numbers to type and the switches for smoothing
//! the planes and linking the views; and last a few plain sentences about the kind of scan in
//! the active viewport.

use egui::Ui;
use volsa_core::WindowLevel;

use super::super::access;
use super::super::commands::{self, Request};
use super::super::overlay::window_number;
use super::super::panel::Tab;
use super::super::volumes;
use super::{more, offer, row, section};
use crate::action::Action;
use crate::compare::Lining;
use crate::naming::{ABOUT_HEADING, about};
use crate::profile::{Unit, unit_of};
use crate::state::{AppState, Cine};

/// What the Link switch says when pointed at.
pub const LINK_SAYS: &str = "Keep the slices of this study on the planes' position, and the position on \
                             the slice scrolled to. Linked views take it that the patient did not \
                             move between series.";

/// What the Smooth switch says when pointed at.
pub const SMOOTH_SAYS: &str = "Draw the three planes from a curve through the scan's values, not a blend \
                               of the nearest. Beside a sharp edge the curve overshoots a little, \
                               which shows as a faint rim that is not in the scan. Smoothed: a curve \
                               through the measured values, not more detail.";

/// The brightness settings, by their actions, in the order they are shown. Which of them are
/// offered depends on the scan: the four CT windows and Auto for CT, Auto, Soft and Hard for
/// MR, and Auto alone for any other.
const WINDOW_IDS: [&str; 7] = [
    "window.brain",
    "window.soft_tissue",
    "window.lung",
    "window.bone",
    "window.auto",
    "window.soft",
    "window.hard",
];

/// What is said in place of the brightness settings for a picture stored in colour.
const IN_COLOUR: &str = "In its own colours: no brightness to set.";

/// Every sentence the tab keeps in a constant, for the check that none suggests a finding.
#[cfg(test)]
pub(super) const TEXTS: [&str; 1] = [IN_COLOUR];

/// The actions that mirror the picture across and down, turn it a quarter, and fit it whole.
const PICTURE_IDS: [&str; 4] = [
    "view.flip_across",
    "view.flip_down",
    "view.turn",
    "view.fit",
];

/// Draw the View tab: the brightness, the colours, the orientation, the slices, mirroring,
/// turning and fitting the picture, and showing the patient's details; under More, the window
/// as numbers and the switches that smooth the planes and link the views. Changes of state go
/// onto `actions`; what its buttons ask of the window is given back.
pub fn show(ui: &mut Ui, state: &AppState, actions: &mut Vec<Action>) -> Vec<Request> {
    let mut asked = Vec::new();
    section(ui, "Brightness");
    brightness(ui, state, actions, &mut asked);
    section(ui, "Colour");
    colour::show(ui, state, actions, &mut asked);
    section(ui, "Orientation");
    let radiological = state.radiological;
    switch(
        ui,
        "view.radiological",
        state,
        radiological,
        actions,
        &mut asked,
    );
    section(ui, "Slices");
    slices(ui, state, actions, &mut asked);
    section(ui, "Picture");
    picture(ui, state, actions, &mut asked);
    section(ui, "Compare");
    compare(ui, state, actions, &mut asked);
    section(ui, "Display");
    let patient = state.show_patient;
    switch(ui, "view.patient", state, patient, actions, &mut asked);
    more(ui, Tab::View, |ui| {
        window_numbers(ui, state, actions);
        let smooth = state.planes.smooth;
        switch(ui, "planes.smooth", state, smooth, actions, &mut asked);
        let linked = state.planes.linked;
        switch(ui, "planes.link", state, linked, actions, &mut asked);
    });
    about_the_scan(ui, state);
    asked
}

/// A few plain sentences about the kind of scan in the active viewport, each on lines of its
/// own that wrap within the panel. Nothing is drawn, not even the heading, with no scan shown.
fn about_the_scan(ui: &mut Ui, state: &AppState) {
    let Some(info) = state.shown_info(state.active) else {
        return;
    };
    section(ui, ABOUT_HEADING);
    for line in about(info) {
        ui.add(egui::Label::new(line).wrap());
    }
}

/// A switch, in the plain words of its action's name, drawn pressed while it is `on`.
fn switch(
    ui: &mut Ui,
    id: &str,
    state: &AppState,
    on: bool,
    actions: &mut Vec<Action>,
    asked: &mut Vec<Request>,
) {
    let Some(command) = commands::find(id) else {
        return;
    };
    let pressed = super::even::whole_width(ui, |ui| {
        commands::button_labelled(ui, id, command.name, state, Some(on))
    });
    if let Some(does) = pressed {
        asked.extend(does.run(state, actions));
    }
}

/// A number of the window as a number to write.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a width or a level of a window is far inside what an f32 holds"
)]
fn narrowed(number: f64) -> f32 {
    number as f32
}

/// Add a number that can be typed or dragged, called `name` for a screen reader and saying
/// `hint` when the pointer rests on it; whether it was changed.
fn field(ui: &mut Ui, number: egui::DragValue<'_>, name: &str, hint: &str) -> bool {
    let response = ui.add(number).on_hover_text(hint);
    access::call(&response, name);
    response.changed()
}

/// The brightness and contrast of the active viewport, as sliders, and the settings its
/// profile offers.
fn brightness(ui: &mut Ui, state: &AppState, actions: &mut Vec<Action>, asked: &mut Vec<Request>) {
    // No window to set where no picture is in sight to set it on: say so, once.
    let settings = match commands::no_picture(state) {
        Some(why) => {
            ui.weak(why);
            true
        }
        None => window_sliders(ui, state, actions),
    };
    if settings {
        super::even::buttons(ui, &WINDOW_IDS, state, |ui, id| {
            offer(ui, id, state, None, actions, asked);
        });
    }
}

/// The brightness and contrast of the window of the active viewport, as sliders. Whether the
/// settings it offers are to be offered too: not for a picture stored in colour.
fn window_sliders(ui: &mut Ui, state: &AppState, actions: &mut Vec<Action>) -> bool {
    let viewport = state.active;
    let Some(shown) = state.viewports.get(viewport) else {
        return false;
    };
    if state.shown_info(viewport).is_some_and(|info| info.colour) {
        ui.weak(IN_COLOUR);
        return false;
    }
    if let Some(wl) = sliders::window(ui, state, shown.wl) {
        actions.push(Action::SetWindow { viewport, wl });
    }
    true
}

/// The window and level of the active viewport, as numbers that can be typed or dragged, in
/// Hounsfield units where the scan is in them. Nothing is drawn where there is no picture in
/// sight, or the picture is stored in colour: the sliders above say why.
fn window_numbers(ui: &mut Ui, state: &AppState, actions: &mut Vec<Action>) {
    let viewport = state.active;
    let info = state.shown_info(viewport);
    let grey = commands::no_picture(state).is_none() && !info.is_some_and(|info| info.colour);
    let Some(shown) = state.viewports.get(viewport).filter(|_| grey) else {
        return;
    };
    let unit = if info.is_some_and(|info| unit_of(info) == Unit::Hu) {
        " HU"
    } else {
        ""
    };
    let (mut width, mut level) = (shown.wl.width, shown.wl.center);
    let step = f64::from((shown.wl.width / 100.0).max(0.1));
    // Written as the corner of the picture writes it, not to two decimals whatever the size.
    let written = |number: f64, _: std::ops::RangeInclusive<usize>| window_number(narrowed(number));
    let width_field = egui::DragValue::new(&mut width)
        .speed(step)
        .prefix("W ")
        .suffix(unit)
        .custom_formatter(written)
        .range(1.0..=f32::MAX);
    let level_field = egui::DragValue::new(&mut level)
        .speed(step)
        .prefix("L ")
        .suffix(unit)
        .custom_formatter(written);
    let changed = row(ui, |ui| {
        let width_hint = "Width: the span of values from black to white";
        let width_changed = field(ui, width_field, "Window width", width_hint);
        let level_hint = "Level: the value shown as mid-grey";
        let level_changed = field(ui, level_field, "Window level", level_hint);
        width_changed || level_changed
    });
    if changed {
        actions.push(Action::SetWindow {
            viewport,
            wl: WindowLevel::new(level, width),
        });
    }
}

/// The buttons that mirror the picture of the active viewport, turn it, and fit it whole.
fn picture(ui: &mut Ui, state: &AppState, actions: &mut Vec<Action>, asked: &mut Vec<Request>) {
    super::even::buttons(ui, &PICTURE_IDS, state, |ui, id| {
        offer(ui, id, state, None, actions, asked);
    });
}

/// The ids of the compare section: the four of comparing, then what fits what the view is
/// doing: Volsa's next guess where it shows one of several; while lining up by hand,
/// Fine-tune, Lock, Cancel and Undo; a locked line-up's Unlock and Forget; otherwise, while
/// comparing, Line up by hand.
fn compare_ids(state: &AppState) -> Vec<&'static str> {
    let mut ids = vec![
        "compare.start",
        "compare.flick",
        "compare.fit",
        "compare.stop",
    ];
    let Some(it) = state.comparing(state.active) else {
        return ids;
    };
    if matches!(it.lining, Lining::Guessed { guesses, .. } if guesses.len() > 1) && it.fit_on {
        ids.push("compare.next_guess");
    }
    if it.hand.is_some() {
        ids.extend([
            "compare.finetune",
            "compare.lock",
            "compare.cancel",
            "compare.hand_undo",
        ]);
    } else if matches!(it.lining, Lining::ByHand(_)) {
        ids.extend(["compare.unlock", "compare.forget"]);
    } else {
        ids.push("compare.adjust");
    }
    ids
}

/// The buttons that compare the scan of the active viewport with another, flick between the
/// two, and stop comparing.
fn compare(ui: &mut Ui, state: &AppState, actions: &mut Vec<Action>, asked: &mut Vec<Request>) {
    let ids = compare_ids(state);
    super::even::buttons(ui, &ids, state, |ui, id| {
        offer(ui, id, state, None, actions, asked);
    });
}

/// Film-like playback through the slices of the active viewport, with its speed and whether
/// it starts again, and the buttons that step between the volumes of a scan of several.
fn slices(ui: &mut Ui, state: &AppState, actions: &mut Vec<Action>, asked: &mut Vec<Request>) {
    let viewport = state.active;
    let cine = state.viewports.get(viewport).and_then(|shown| shown.cine);
    let cine = cine.unwrap_or_else(Cine::at_rest);
    let mut fps = cine.fps;
    let label = if cine.playing { "Pause" } else { "Play" };
    let play = super::even::whole_width(ui, |ui| {
        commands::button_labelled(ui, "slice.play", label, state, None)
    });
    if let Some(does) = play {
        asked.extend(does.run(state, actions));
    }
    if let Some(slice) = sliders::slice(ui, state) {
        actions.push(Action::SetSlice { viewport, slice });
    }
    // The slider says the speed it is at: there is no number beside it to say it.
    if sliders::speed(ui, &mut fps) {
        let looping = cine.looping;
        actions.push(Action::CineSet {
            viewport,
            fps,
            looping,
        });
    }
    switch(ui, "slice.loop", state, cine.looping, actions, asked);
    // Nothing is drawn, not even a row, for a scan of one volume.
    asked.extend(volumes::stepper(ui, state, actions));
}

mod colour;
mod sliders;

#[cfg(test)]
mod about_tests;
#[cfg(test)]
mod compare_tests;
#[cfg(test)]
mod looping_tests;
#[cfg(test)]
mod numbers_tests;
#[cfg(test)]
mod tests;
