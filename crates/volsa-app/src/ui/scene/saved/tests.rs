//! A picture of the scene drawn to be saved a frame's share at a time: a lit one is the same
//! picture as all 48 drawn at once, one that is not lit is drawn at once, and a picture
//! part-way drawn is finished before the next is begun.

use std::sync::Arc;

use volsa_core::{HeldVolume, Point, WindowLevel};
use volsa_render::{Camera, LIT_PICTURES, Light, Look, NamedView};

use super::*;
use crate::testing::{a_render_state, cube};

const VIEWPORT: [f32; 2] = [64.0, 48.0];
const PIXELS: [u32; 2] = [64, 48];

/// A scene of the cube the tests draw, in the light given.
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

/// Have the viewport's device hold the whole of `volume`: it is handed over a little each
/// frame and no frame waits for it, so this goes on for as many frames as it takes.
fn hold(view: &mut SceneView, render: &RenderState, volume: &Arc<HeldVolume>) {
    let ctx = egui::Context::default();
    let mut frames = 0;
    while view
        .keep_on_card(Some(render), Some(volume), &ctx)
        .is_none()
    {
        frames += 1;
        assert!(frames < 10_000, "the volume never reached the card");
        std::thread::yield_now();
    }
}

/// The picture drawn all at once, the device waited for over every one of its pictures.
fn at_once(view: &mut SceneView, render: &RenderState, scene: &SceneParams) -> Vec<u8> {
    let drawn = view.snapshot(Some(render), scene, VIEWPORT, PIXELS);
    drawn.expect("a device").expect("drawn")
}

/// Ask for the picture at frame after frame until it is drawn, at most `at_most` times if
/// that is given: the picture if it was drawn, and how many frames said it was still being
/// drawn.
fn in_frames(
    view: &mut SceneView,
    render: &RenderState,
    scene: &SceneParams,
    at_most: Option<u32>,
) -> (Option<Vec<u8>>, u32) {
    let mut frames = 0;
    while at_most.is_none_or(|most| frames < most) {
        let drawing = view.snapshot_in_frames(Some(render), scene, VIEWPORT, PIXELS);
        match drawing.expect("a device") {
            Snapshot::Drawing => frames += 1,
            Snapshot::Drawn(drawn) => return (Some(drawn.expect("drawn")), frames),
        }
        assert!(frames < 1_000, "the picture never came");
    }
    (None, frames)
}

/// Shows LT-14.
#[test]
fn a_lit_picture_is_drawn_for_saving_a_picture_a_frame_and_is_the_sharpened_one() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut view = SceneView::new(Some(&render));
    hold(&mut view, &render, &cube(8, 1.0));
    // Seen from a corner, so that the cube's faces lie at a slant and throw their speckle.
    let lit = scene(Light::SHARPENED);
    let lit = SceneParams {
        camera: lit.camera.orbited([40.0, 20.0]),
        ..lit
    };
    let whole = at_once(&mut view, &render, &lit);
    assert!(whole.iter().any(|&byte| byte > 0 && byte < 255), "lit");
    let (in_parts, frames) = in_frames(&mut view, &render, &lit, None);
    assert_eq!(
        frames,
        LIT_PICTURES - 1,
        "one of the 48 a frame, and read back with the last"
    );
    assert!(
        in_parts.expect("drawn") == whole,
        "the picture all 48 make, not one of them"
    );
    let first = SceneParams {
        light: Light::FIRST,
        ..lit
    };
    let one = at_once(&mut view, &render, &first);
    assert!(one != whole, "which one picture alone is not");
}

/// Shows LT-14.
#[test]
fn a_picture_that_is_not_lit_is_drawn_for_saving_at_once() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut view = SceneView::new(Some(&render));
    hold(&mut view, &render, &cube(8, 1.0));
    let see_through = SceneParams {
        look: Look::Vr,
        ..scene(Light::SHARPENED)
    };
    for unlit in [scene(Light::Even), see_through] {
        let whole = at_once(&mut view, &render, &unlit);
        let (drawn, frames) = in_frames(&mut view, &render, &unlit, None);
        assert_eq!(frames, 0, "{:?}: no frame is spent waiting", unlit.look);
        assert!(drawn.expect("drawn") == whole, "{:?}", unlit.look);
    }
}

/// Shows LT-14.
#[test]
fn another_picture_or_another_volume_part_way_starts_again_from_the_first() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut view = SceneView::new(Some(&render));
    hold(&mut view, &render, &cube(8, 1.0));
    let lit = scene(Light::SHARPENED);
    let turned = SceneParams {
        camera: lit.camera.orbited([40.0, 20.0]),
        ..lit.clone()
    };
    // Ten pictures of one view, and then the picture asked for is of another.
    let (none, frames) = in_frames(&mut view, &render, &lit, Some(10));
    assert_eq!((none, frames), (None, 10));
    let (drawn, frames) = in_frames(&mut view, &render, &turned, None);
    assert_eq!(frames, LIT_PICTURES - 1, "all 48 of the other view");
    let whole = at_once(&mut view, &render, &turned);
    assert!(drawn.expect("drawn") == whole, "and none of the first");
    // Ten pictures of that, and then the device holds another volume.
    let (_, frames) = in_frames(&mut view, &render, &turned, Some(10));
    assert_eq!(frames, 10);
    hold(&mut view, &render, &cube(8, 0.8));
    let (drawn, frames) = in_frames(&mut view, &render, &turned, None);
    assert_eq!(frames, LIT_PICTURES - 1, "all 48 of the other volume");
    let of_the_other = at_once(&mut view, &render, &turned);
    assert!(
        drawn.expect("drawn") == of_the_other,
        "and none of the first"
    );
    assert!(of_the_other != whole, "the two volumes are not alike");
}

/// Shows LT-14.
#[test]
fn a_picture_part_way_drawn_is_still_to_be_saved_and_is_finished_before_the_next() {
    let mut view = SceneView::new(None);
    assert!(!view.has_saving());
    view.draw_to_save(export::Picture {
        path: PathBuf::from("first.png"),
        scene: scene(Light::SHARPENED),
        viewport: VIEWPORT,
        pixels: PIXELS,
        series: None,
        said: true,
    });
    assert!(view.has_saving(), "a picture part-way drawn");
    view.save_when_held(export::Asked::Picture, PathBuf::from("second.png"));
    assert_eq!(view.take_saving(), None, "the next waits for it");
    let first = view.take_drawing().expect("the picture being drawn");
    assert_eq!(first.path, PathBuf::from("first.png"));
    assert!(view.has_saving(), "the next is still to come");
    let next = view.take_saving().expect("its time has come");
    assert_eq!(next, (export::Asked::Picture, PathBuf::from("second.png")));
    assert!(!view.has_saving());
}
