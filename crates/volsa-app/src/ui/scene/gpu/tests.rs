use volsa_core::{Affine, Volume};
use volsa_render::MAX_VOLUME_BYTES;

use super::*;
use crate::testing::a_render_state;

#[test]
fn what_the_first_scan_needs_is_built_a_piece_a_frame_after_the_first_frame() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut gpu = SceneGpu::new(&render);
    let built = |gpu: &SceneGpu| (gpu.pipeline.is_built_ahead(), gpu.parts.is_built_ahead());
    assert_eq!(
        built(&gpu),
        (false, false),
        "nothing is built with the window"
    );
    assert!(gpu.build_ahead(&render), "the first frame");
    assert_eq!(
        built(&gpu),
        (false, false),
        "which builds nothing: it is drawn as soon as before"
    );
    assert!(gpu.build_ahead(&render) && gpu.build_ahead(&render));
    assert_eq!(
        built(&gpu),
        (true, false),
        "then what a volume needs, a piece a frame"
    );
    assert!(gpu.build_ahead(&render));
    assert_eq!(built(&gpu), (true, true), "then what labels need");
    assert!(!gpu.build_ahead(&render), "and nothing is left to build");
    assert!(!gpu.build_ahead(&render));
}

#[test]
fn what_a_lit_picture_needs_is_built_a_piece_at_a_time_apart_from_the_rest() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut gpu = SceneGpu::new(&render);
    assert!(
        !gpu.is_light_built_ahead(),
        "nothing is built with the window"
    );
    while gpu.build_ahead(&render) {}
    assert!(
        !gpu.is_light_built_ahead(),
        "nor with what every scan needs: even light needs none of it"
    );
    assert!(
        gpu.light_ahead(&render),
        "what draws a lit picture into its average"
    );
    assert!(!gpu.is_light_built_ahead(), "a piece at a time");
    assert!(
        gpu.light_ahead(&render),
        "then what copies the average into the picture"
    );
    assert!(gpu.is_light_built_ahead());
    assert!(!gpu.light_ahead(&render), "and nothing is left to build");
    let (_, averaged) = gpu.drawn_and_averaged();
    assert_eq!(averaged, 0, "none of it takes a picture's memory");
}

#[test]
fn a_preview_a_worker_made_ready_is_drawn_until_it_is_given_up() {
    let Some(render) = a_render_state() else {
        return;
    };
    let values = (0..8 * 8 * 8).map(|at| (at % 97) as f32).collect();
    let small = Volume::new([8; 3], values, Affine::identity()).expect("adds up");
    let longest = render.device.limits().max_texture_dimension_3d;
    // What a worker does: values as the card holds them, and the largest in each block.
    let ready = Prepared::of(&small, longest, MAX_VOLUME_BYTES);
    assert!(ready.has_blocks());
    let mut gpu = SceneGpu::new(&render);
    assert!(!gpu.preview(&render, None), "none has been offered");
    assert!(gpu.preview(&render, Some(ready)), "handed over as it came");
    assert!(gpu.has_volume() && !gpu.is_uploading());
    assert!(
        !gpu.pipeline.is_built_ahead(),
        "and nothing was built on the card for it"
    );
    assert!(gpu.preview(&render, None), "it stays until given up");
    gpu.drop_preview();
    assert!(!gpu.preview(&render, None) && !gpu.has_volume());
}

#[test]
fn the_bytes_of_a_preview_are_counted_with_what_is_handed_to_the_card() {
    let Some(render) = a_render_state() else {
        return;
    };
    let values = vec![1.0; 8 * 8 * 8];
    let small = Volume::new([8; 3], values, Affine::identity()).expect("adds up");
    let longest = render.device.limits().max_texture_dimension_3d;
    let ready = Prepared::of(&small, longest, MAX_VOLUME_BYTES);
    let mut gpu = SceneGpu::new(&render);
    let _ = crate::stopwatch::take_handed();
    assert!(!gpu.preview(&render, None), "none has been offered");
    let nothing = crate::stopwatch::take_handed();
    assert_eq!(
        nothing,
        Duration::ZERO,
        "nothing handed over, nothing counted"
    );
    assert!(gpu.preview(&render, Some(ready)));
    let took = crate::stopwatch::take_handed();
    assert!(took > Duration::ZERO, "the stopwatch counted the hand-over");
}
