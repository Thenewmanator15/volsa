//! What the 3D view hands to the graphics card as it is drawn is counted by the stopwatch, as
//! what is handed over with no 3D view drawn is.

use std::time::Duration;

use super::*;
use crate::scene::Scene;
use crate::stopwatch::take_handed;
use crate::testing::{a_render_state, cube, thick_scan_ready};

/// Shows ST-01.
#[test]
fn a_volume_handed_over_as_the_scene_is_drawn_is_counted_with_the_uploads() {
    let Some(render) = a_render_state() else {
        return;
    };
    let state = thick_scan_ready();
    let ctx = egui::Context::default();
    let mut view = SceneView::new(Some(&render));
    let volume = cube(8, 1.0);
    let area = Rect::from_min_size(pos2(10.0, 20.0), Scene::FIRST_VIEWPORT.into());
    let mut actions = Vec::new();
    let _ = take_handed();
    let mut frame = ctx.run_ui(egui::RawInput::default(), |ui| {
        let sources = (Some(&volume), None);
        let render = Some(&render);
        show(ui, area, &state, sources, &mut view, render, &mut actions);
    });
    // No renderer is behind this pass to take the font texture.
    frame.textures_delta.clear();
    assert!(!view.needs(&volume), "the hand-over began with the drawing");
    let took = take_handed();
    assert!(took > Duration::ZERO, "and the stopwatch counted it");
}
