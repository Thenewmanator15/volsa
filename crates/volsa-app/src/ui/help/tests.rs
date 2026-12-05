//! The help's own tests: what it draws, lists and says.

use super::*;
use crate::ui::scrolled::{Scrolled, bar_drawn};

#[test]
fn the_reference_draws_and_lists_every_key_and_mouse_action() {
    let ctx = egui::Context::default();
    let mut open = true;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        show(ui.ctx(), &mut open);
    });
    // No renderer is behind this pass to take the font texture.
    output.textures_delta.clear();
    assert!(open);
    assert_eq!(keys_listed().len() + MOUSE.len(), 64);
    let parts = MOUSE
        .iter()
        .find(|(input, _)| input.contains("labelled part"));
    let (_, does) = parts.expect("what a click on a part does is listed");
    assert!(does.contains("Select") && does.contains("name"), "{does}");
    let label = MOUSE
        .iter()
        .find(|(input, _)| input.contains("Label this scan"));
    let (where_it_is, does) = label.expect("what the button that labels does is listed");
    assert!(where_it_is.ends_with("in the Tools tab"), "{where_it_is}");
    assert!(does.contains("Volsa's own networks"), "{does}");
    let stop = MOUSE.iter().find(|(input, _)| input.contains("Stop"));
    let (where_it_is, does) = stop.expect("what Stop does is listed");
    assert!(where_it_is.ends_with("in the Tools tab"), "{where_it_is}");
    assert!(does.contains("Stop labelling"), "{does}");
    let in_3d = MOUSE
        .iter()
        .filter(|(input, _)| input.ends_with("in 3D"))
        .count();
    assert_eq!(in_3d, 5, "what the mouse does in the 3D view is listed too");
}

/// Shows UT-C-04.
#[test]
fn the_list_of_keys_has_the_ones_for_measuring_and_the_screen() {
    let listed = keys_listed();
    let does = |key: &str| listed.iter().find(|(shown, _)| *shown == key);
    let does = |key| does(key).map(|(_, does)| *does);
    for key in [
        "Ctrl+Z",
        "Ctrl+Y or Ctrl+Shift+Z",
        "M or Ctrl+2",
        "Ctrl+,",
        "Ctrl+1",
        "D",
        "T",
        "B",
        "F11",
        "?",
        "Ctrl+K or /",
    ] {
        assert!(does(key).is_some(), "{key}");
    }
    let escape = does("Esc").expect("listed");
    assert!(escape.contains("tool"), "Esc puts the tool down: {escape}");
    for key in ["Ctrl+=", "Ctrl+-", "Ctrl+0"] {
        let size = does(key).expect("listed");
        assert!(size.contains("interface"), "{key}: {size}");
    }
    let pages = does("Page Up").expect("listed");
    assert!(pages.contains("Ten slices"), "{pages}");
}

/// The reference shown in a Volsa window `width` by `height` points large, in Volsa's
/// look: what its list held and showed, whether the list's bar is drawn, and where the
/// reference is.
fn drawn_in(width: f32, height: f32) -> (Scrolled, bool, egui::Rect) {
    let ctx = egui::Context::default();
    theme::apply(&ctx, theme::ThemeChoice::Dark);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
    let mut open = true;
    let (mut scrolled, mut bar) = (None, false);
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            scrolled = show(ui.ctx(), &mut open).map(|list| Scrolled::of(&list));
        });
        // No renderer is behind this pass to take the font texture.
        output.textures_delta.clear();
        let shown = scrolled.map_or(egui::Rect::NOTHING, |scrolled| scrolled.shown);
        bar = bar_drawn(&output.shapes, shown);
    }
    let shown = ctx.memory(|memory| memory.area_rect(id()));
    let shown = shown.expect("the reference is shown");
    (scrolled.expect("its list is laid out"), bar, shown)
}

#[test]
fn where_the_list_is_cut_short_its_bar_is_drawn() {
    // In windows of these sizes the list is longer than the room for it, as the window
    // itself shows: the bar beside it says so, with no pointer over it.
    for (width, height) in [(900.0, 600.0), (1440.0, 900.0)] {
        let (scrolled, bar, shown) = drawn_in(width, height);
        assert!(scrolled.is_cut(), "the list is whole at {width}x{height}");
        assert!(bar, "no bar beside the list at {width}x{height}: {shown:?}");
        assert!(
            shown.bottom() <= height,
            "it runs off the bottom: {shown:?}"
        );
    }
}

/// Shows UT-C-04.
#[test]
fn the_list_is_whole_in_a_large_window_with_its_bar_still_drawn() {
    // As large as a screen of 3840 by 2160 pixels drawn at its own size.
    let (scrolled, bar, shown) = drawn_in(3840.0, 2160.0);
    assert!(!scrolled.is_cut(), "{scrolled:?}");
    assert!(bar, "no bar beside the list: {shown:?}");
}

#[test]
fn the_reference_fits_in_the_smallest_window() {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
    let (_, _, shown) = drawn_in(640.0, 480.0);
    assert!(screen.contains_rect(shown), "{shown:?}");
    assert!(
        shown.width() > 0.8 * screen.width(),
        "the words take the room there is, not a narrow strip of it: {shown:?}"
    );
}
