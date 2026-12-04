//! A window at rest stays at rest when everything the 3D view spreads over frames happens at
//! once: what is built ahead a piece a frame, a volume handed to the card a little each
//! frame, a picture timed without waiting for the card, and a lit view sharpening over 48
//! pictures. Each asks for frames while it has more to do; together they must come to an end.

use std::time::Duration;

use volsa_render::LIT_PICTURES;

use super::*;
use crate::testing::{a_render_state, cube, thick_scan_ready};

/// What a frame that asked for no other gives as the time until it wants to be drawn again.
const NEVER: Duration = Duration::MAX;

/// Shows LT-06.
#[test]
fn a_lit_view_built_ahead_handed_over_and_sharpened_ends_up_asking_for_no_more_frames() {
    let Some(render) = a_render_state() else {
        return;
    };
    // A ready scene, lit as Volsa starts, and a volume of more bytes than one frame hands
    // to the card.
    let state = thick_scan_ready();
    assert!(state.scene.lit);
    let (ctx, volume) = (egui::Context::default(), cube(208, 1.0));
    let mut view = SceneView::new(Some(&render));
    let area = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(64.0, 48.0));
    // One frame of the window, as the middle of it runs: what the first scan needs is built
    // ahead, then the scene is drawn. The time between a window's frames lets the card
    // finish what it has in hand. How soon the frame asks to be drawn again, and how many
    // pictures of the scene have been drawn so far.
    let frame = |view: &mut SceneView| {
        let _ = render
            .device
            .poll(egui_wgpu::wgpu::PollType::wait_indefinitely());
        let mut actions = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            view.build_ahead(Some(&render), ui.ctx(), state.scene.lit);
            let sources = (Some(&volume), None);
            show(ui, area, &state, sources, view, Some(&render), &mut actions);
        });
        output.textures_delta.clear();
        let again = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        let (drawn, _) = view.gpu.as_ref().expect("a device").drawn_and_averaged();
        (again, drawn)
    };
    // The volume goes to the card over more than one frame, each asking for the next at once.
    let mut on_its_way = 0;
    loop {
        let (again, _) = frame(&mut view);
        if !view.needs(&volume) && !view.is_uploading() {
            break;
        }
        assert!(again.is_zero(), "more of the volume is to come");
        on_its_way += 1;
        assert!(on_its_way < 10_000, "the volume never reached the card");
    }
    assert!(on_its_way >= 1, "a little each frame, not all in one");
    // Left alone, the view comes to rest and sharpens; then nothing asks for a frame.
    std::thread::sleep(Duration::from_millis(250));
    let mut frames = 0;
    let at_rest = loop {
        let (again, drawn) = frame(&mut view);
        if again == NEVER {
            break drawn;
        }
        frames += 1;
        assert!(frames < 4 * LIT_PICTURES, "the window never came to rest");
    };
    assert!(frames >= LIT_PICTURES - 1, "it sharpened first: {frames}");
    assert!(!view.is_sharpening() && !view.is_uploading());
    let gpu = view.gpu.as_ref().expect("a device");
    assert!(gpu.volume_pipeline().is_built_ahead() && gpu.is_light_built_ahead());
    for _ in 0..20 {
        let (again, drawn) = frame(&mut view);
        assert_eq!(again, NEVER, "at rest, nothing asks for another frame");
        assert_eq!(drawn, at_rest, "and no picture of the scene is drawn");
    }
}
