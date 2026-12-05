//! The count of a still, lit view's pictures, alone and with a graphics device drawing them.

use volsa_core::{Point, WindowLevel};
use volsa_render::{Camera, CutPlane, Look, NamedView};

use super::*;
use crate::testing::{a_render_state, cube};
use crate::ui::scene::SceneView;

const VIEWPORT: [f32; 2] = [64.0, 48.0];
const PIXELS: [u32; 2] = [64, 48];
const LAID_OUT: ([f32; 2], [u32; 2]) = (VIEWPORT, PIXELS);

/// A scene of the cube the tests draw, as it would be drawn in full, in the light given.
fn scene(light: Light) -> SceneParams {
    SceneParams {
        camera: Camera::looking(NamedView::Anterior, Point::new(3.5, 3.5, 3.5), 0.25),
        window: WindowLevel::new(0.5, 1.0),
        look: Look::Surface,
        cuts: Vec::new(),
        slice: None,
        quality: 1.0,
        skip_empty: true,
        light,
    }
}

/// Which picture a scene is, if it is lit.
fn picture(scene: &SceneParams) -> Option<u32> {
    drawn_lit(scene).map(|lit| lit.picture)
}

/// Long enough for any device on any machine, however busy; a test that waits this long has
/// failed.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// A viewport whose device holds the whole of `volume`. It is handed over a little each frame,
/// a little less on a busy machine, and no frame waits for it, so this goes on for as many
/// frames as it takes.
fn holding(render: &RenderState, volume: &std::sync::Arc<volsa_core::HeldVolume>) -> SceneView {
    let (mut view, ctx) = (SceneView::new(Some(render)), egui::Context::default());
    let started = std::time::Instant::now();
    while view
        .keep_on_card(Some(render), Some(volume), &ctx)
        .is_none()
    {
        assert!(
            started.elapsed() < PATIENCE,
            "the volume never reached the card"
        );
        std::thread::yield_now();
    }
    view
}

/// Shows LT-06.
#[test]
fn a_still_view_is_drawn_48_times_and_then_asks_for_no_more() {
    let mut sharpening = Sharpening::default();
    let still = scene(Light::SHARPENED);
    let mut last = None;
    for nth in 0..LIT_PICTURES {
        assert!(nth == 0 || sharpening.wants_more(), "before picture {nth}");
        let drawn = sharpening.next(still.clone(), LAID_OUT, None, nth > 0);
        assert_eq!(picture(&drawn), Some(nth));
        assert_ne!(Some(&drawn), last.as_ref(), "each is drawn afresh");
        last = Some(drawn);
    }
    assert!(!sharpening.wants_more(), "the 48th is the last");
    // Asked again, as when the window is drawn for another reason, it gives the last
    // picture as it was, which is what is on the device: nothing is drawn.
    for _ in 0..10 {
        let again = sharpening.next(still.clone(), LAID_OUT, None, true);
        assert_eq!(Some(&again), last.as_ref());
        assert!(!sharpening.wants_more());
    }
}

/// Shows LT-07.
#[test]
fn any_change_starts_the_pictures_again_from_the_first() {
    let still = scene(Light::SHARPENED);
    let turned = SceneParams {
        camera: still.camera.orbited([4.0, 0.0]),
        ..still.clone()
    };
    let windowed = SceneParams {
        window: WindowLevel::new(0.4, 1.0),
        ..still.clone()
    };
    let cut = SceneParams {
        cuts: vec![CutPlane::facing(&still.camera)],
        ..still.clone()
    };
    let changes = [
        ("the view", turned, LAID_OUT, true),
        ("the window", windowed, LAID_OUT, true),
        ("a cut", cut, LAID_OUT, true),
        (
            "the size it is laid out at",
            still.clone(),
            ([80.0, 48.0], PIXELS),
            true,
        ),
        (
            "the picture's size",
            still.clone(),
            (VIEWPORT, [128, 96]),
            true,
        ),
        ("the picture on the device", still.clone(), LAID_OUT, false),
    ];
    for (what, changed, laid_out, has_picture) in changes {
        let mut sharpening = Sharpening::default();
        for _ in 0..LIT_PICTURES {
            let _ = sharpening.next(still.clone(), LAID_OUT, None, true);
        }
        assert!(!sharpening.wants_more());
        let drawn = sharpening.next(changed, laid_out, None, has_picture);
        assert_eq!(picture(&drawn), Some(0), "{what}");
        assert!(sharpening.wants_more(), "{what}");
        let next = sharpening.next(drawn, laid_out, None, true);
        assert_eq!(picture(&next), Some(1), "{what}: and on from there");
    }
}

/// Shows LT-07.
#[test]
fn a_change_part_way_starts_again_too() {
    let mut sharpening = Sharpening::default();
    let still = scene(Light::SHARPENED);
    for _ in 0..7 {
        let _ = sharpening.next(still.clone(), LAID_OUT, None, true);
    }
    let even = sharpening.next(scene(Light::Even), LAID_OUT, None, true);
    assert_eq!(even, scene(Light::Even), "an even view is left as it is");
    assert!(!sharpening.wants_more(), "and asks for nothing");
    let lit_again = sharpening.next(still, LAID_OUT, None, true);
    assert_eq!(picture(&lit_again), Some(0));
}

/// Shows LT-07.
#[test]
fn a_moving_view_is_the_first_picture_alone() {
    let mut sharpening = Sharpening::default();
    let still = scene(Light::SHARPENED);
    for _ in 0..5 {
        let _ = sharpening.next(still.clone(), LAID_OUT, None, true);
    }
    for rough in [false, true] {
        let moving = SceneParams {
            quality: 0.5,
            ..still.clone()
        };
        let drawn = sharpening.next(moving, LAID_OUT, Some(rough), true);
        let lit = drawn_lit(&drawn).expect("lit");
        assert_eq!((lit.picture, lit.rough, drawn.quality), (0, rough, 0.5));
        assert!(!sharpening.wants_more(), "a moving view is not sharpened");
    }
    let rested = sharpening.next(still, LAID_OUT, None, true);
    assert_eq!(
        picture(&rested),
        Some(0),
        "at rest it starts from the first"
    );
}

/// Shows LT-02.
#[test]
fn the_other_looks_are_not_sharpened() {
    let mut sharpening = Sharpening::default();
    for look in [Look::Vr, Look::Mip] {
        let scene = SceneParams {
            look,
            ..scene(Light::SHARPENED)
        };
        assert_eq!(sharpening.next(scene.clone(), LAID_OUT, None, true), scene);
        assert!(!sharpening.wants_more());
    }
}

/// Shows LT-06 and LT-09.
#[test]
fn the_device_draws_48_pictures_of_a_still_view_and_then_none_until_it_changes() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut view = holding(&render, &cube(8, 1.0));
    let gpu = view.gpu.as_mut().expect("a device");
    let mut sharpening = Sharpening::default();
    let still = scene(Light::SHARPENED);
    let mut frame = |sharpening: &mut Sharpening, scene: &SceneParams| {
        // The time between a window's frames lets the device finish what it has in hand and
        // say how long a picture it was timing took: nothing here waits for that, so a
        // picture drawn before the device had said would be drawn once more to be timed.
        let _ = render
            .device
            .poll(egui_wgpu::wgpu::PollType::wait_indefinitely());
        let drawn = sharpening.next(scene.clone(), LAID_OUT, None, gpu.has_picture());
        let _ = gpu.draw(&render, &drawn, VIEWPORT, PIXELS);
        gpu.drawn_and_averaged()
    };
    for nth in 1..=LIT_PICTURES {
        let (drawn, bytes) = frame(&mut sharpening, &still);
        assert_eq!(drawn, nth, "one picture a frame");
        assert_eq!(bytes, 64 * 48 * 8, "and no memory but the one average");
    }
    for _ in 0..30 {
        let (drawn, _) = frame(&mut sharpening, &still);
        assert_eq!(
            drawn, LIT_PICTURES,
            "nothing is drawn while nothing changes"
        );
    }
    let turned = SceneParams {
        camera: still.camera.orbited([10.0, 0.0]),
        ..still.clone()
    };
    for nth in 1..=LIT_PICTURES + 5 {
        let (drawn, _) = frame(&mut sharpening, &turned);
        assert_eq!(drawn, LIT_PICTURES + nth.min(LIT_PICTURES));
    }
    // In even light one picture is drawn, and the average's memory is given back.
    let even = scene(Light::Even);
    for _ in 0..5 {
        let (drawn, bytes) = frame(&mut sharpening, &even);
        assert_eq!((drawn, bytes), (2 * LIT_PICTURES + 1, 0));
    }
}

/// A ball of value 1 and 5 mm radius in the middle of 16 voxels of 1 mm each way, held as a
/// series' volume is: a surface the lines of sight meet at every slant.
fn ball() -> std::sync::Arc<volsa_core::HeldVolume> {
    let middle = 7.5_f64;
    let mut values = Vec::new();
    for slice in 0..16_u8 {
        for row in 0..16_u8 {
            for col in 0..16_u8 {
                let from = [col, row, slice].map(|at| (f64::from(at) - middle).powi(2));
                let inside = from.into_iter().sum::<f64>().sqrt() <= 5.0;
                values.push(if inside { 1.0 } else { 0.0 });
            }
        }
    }
    let placement = volsa_core::Affine::from_columns(
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [-4.0; 3],
    );
    let volume = volsa_core::Volume::new([16; 3], values, placement).expect("adds up");
    std::sync::Arc::new(crate::testing::held_of(&volume))
}

/// Shows LT-14.
#[test]
fn a_lit_picture_drawn_for_saving_is_the_sharpened_one() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut view = holding(&render, &ball());
    let mut saved = |light| {
        let drawn = view.snapshot(Some(&render), &scene(light), VIEWPORT, PIXELS);
        drawn.expect("a device").expect("drawn")
    };
    // How unlike the mean of its neighbours to the left and right each pixel of the ball's
    // face is, on the whole, which leaves out how the face darkens from one side to the
    // other: one picture alone is speckled, each line of sight starting a different share of
    // a step in, and the average of them all is smooth.
    let rough = |rgba: &[u8]| {
        let face = (16..32_usize).flat_map(|y| (24..40_usize).map(move |x| (y * 64 + x) * 4));
        let grey = |at: usize| i32::from(rgba[at]);
        let apart = face.map(|at| (2 * grey(at) - grey(at - 4) - grey(at + 4)).unsigned_abs());
        apart.sum::<u32>()
    };
    let (one, sharpened) = (saved(Light::FIRST), saved(Light::SHARPENED));
    assert!(
        sharpened.iter().any(|byte| *byte > 100),
        "the ball is drawn"
    );
    assert!(
        2 * rough(&one) > 3 * rough(&sharpened),
        "{} in one picture, {} sharpened",
        rough(&one),
        rough(&sharpened)
    );
}

/// Draw frames until one neither asks for another at once nor has drawn a picture, and
/// give how many pictures had been drawn by then: `at_most`, or the test fails. The device
/// is never waited for, so a time it has not yet given is taken in by a frame asked for at
/// once, and a picture it was too busy to time is drawn again to be timed, a few times at
/// most. On a quiet machine that is one frame; on a busy one it is a few more.
fn until_quiet(mut frame: impl FnMut() -> (std::time::Duration, u32), at_most: u32) -> u32 {
    let mut before = None;
    for _ in 0..2000 {
        let (again, drawn) = frame();
        assert!(
            drawn <= at_most,
            "{drawn} pictures drawn, {at_most} at most"
        );
        if !again.is_zero() && before == Some(drawn) {
            return drawn;
        }
        before = Some(drawn);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("frames were asked for at once without end");
}

/// Shows LT-06.
#[test]
fn the_window_is_asked_to_draw_again_while_a_still_view_sharpens_and_not_once_it_has() {
    use std::time::Duration;

    use crate::ui::scene::show;
    let Some(render) = a_render_state() else {
        return;
    };
    // A ready scene, lit as Volsa starts, and a volume to draw in it.
    let state = crate::testing::thick_scan_ready();
    assert!(state.scene.lit);
    let (ctx, volume) = (egui::Context::default(), ball());
    let mut view = SceneView::new(Some(&render));
    let area = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(64.0, 48.0));
    // One frame of the window: how soon it asks to be drawn again, and how many pictures
    // of the scene have been drawn so far.
    let frame = |view: &mut SceneView| {
        let mut actions = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let sources = (Some(&volume), None);
            show(ui, area, &state, sources, view, Some(&render), &mut actions);
        });
        output.textures_delta.clear();
        let again = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        let (drawn, _) = view.gpu.as_ref().expect("a device").drawn_and_averaged();
        (again, drawn)
    };
    // The volume goes to the device, over as many frames as that takes, and the view, just
    // changed, is drawn as a moving one.
    let started = std::time::Instant::now();
    while !view.has_picture() {
        assert!(
            started.elapsed() < PATIENCE,
            "the volume is on the device and drawn"
        );
        let _ = frame(&mut view);
    }
    std::thread::sleep(Duration::from_millis(250));
    let (_, before) = frame(&mut view);
    // Still: that frame drew the first of its 48 pictures, and each but the last asks for
    // the next at once. (The interface itself draws one frame more after any frame that
    // asked for another, so the frame of the last picture is still followed by one.)
    for nth in 2..=LIT_PICTURES {
        let (again, drawn) = frame(&mut view);
        assert_eq!(drawn, before + nth - 1, "picture {nth}");
        assert!(
            again.is_zero() || nth == LIT_PICTURES,
            "after picture {nth}: {again:?}"
        );
    }
    // Sharpened: the window is drawn again only if something else asks, and then no
    // picture of the scene is drawn: once the device has given its time for the last one.
    let most = before + LIT_PICTURES - 1 + crate::ui::scene::pace::TIMING_TRIES;
    let sharpened = until_quiet(|| frame(&mut view), most);
    for _ in 0..20 {
        let (again, drawn) = frame(&mut view);
        assert!(
            !again.is_zero(),
            "nothing asks for another frame: {again:?}"
        );
        assert_eq!(drawn, sharpened);
    }
}

/// Shows LT-06.
#[test]
fn a_lit_view_is_unfinished_from_when_it_moves_until_its_last_picture() {
    let mut sharpening = Sharpening::default();
    assert!(!sharpening.is_unfinished(), "nothing has been drawn");
    let still = scene(Light::SHARPENED);
    let _ = sharpening.next(still.clone(), LAID_OUT, Some(false), true);
    assert!(
        sharpening.is_unfinished(),
        "moving: its sharpening is to come"
    );
    for nth in 1..=LIT_PICTURES {
        let _ = sharpening.next(still.clone(), LAID_OUT, None, true);
        assert_eq!(sharpening.is_unfinished(), nth < LIT_PICTURES, "{nth}");
    }
    let _ = sharpening.next(scene(Light::Even), LAID_OUT, Some(false), true);
    assert!(
        !sharpening.is_unfinished(),
        "an even view has nothing to sharpen"
    );
}
