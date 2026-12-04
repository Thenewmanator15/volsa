//! Which frames' bytes are a volume's, and whether more of it is to come, on a real device taken
//! to have too little room for it: a volume the device turned down takes no frame until
//! something smaller of it is offered, and is waited for only while that is being made.

use super::*;
use crate::testing::{a_render_state, cube};

/// A viewport on a device taken to hold nothing more than `longest_side` voxels across.
fn with_room_for(render: &RenderState, longest_side: u32) -> SceneView {
    let mut view = SceneView::new(Some(render));
    view.room = CardRoom {
        longest_side,
        ..view.room
    };
    view
}

/// Go on handing `volume` over, a frame at a time, until the card holds what was offered of
/// it; how often that had been halved.
fn until_on_the_card(
    view: &mut SceneView,
    render: &RenderState,
    volume: &Arc<HeldVolume>,
) -> Option<u32> {
    let ctx = egui::Context::default();
    let mut frames = 0;
    loop {
        let done = view.keep_on_card(Some(render), Some(volume), &ctx);
        frames += 1;
        if done.is_some() || frames >= 10_000 {
            return done;
        }
        assert!(view.takes_the_frame(volume), "on its way: the frame is its");
        std::thread::yield_now();
    }
}

/// Shows NW-02.
#[test]
fn a_volume_the_device_turned_down_takes_no_frame_until_a_smaller_copy_is_offered() {
    let Some(render) = a_render_state() else {
        return;
    };
    let ctx = egui::Context::default();
    // A cube of 8 is too much for a device that holds 4 voxels across.
    let (mut view, volume) = (with_room_for(&render, 4), cube(8, 100.0));
    view.offer(Some((Arc::clone(&volume), 0)));
    assert!(
        view.takes_the_frame(&volume),
        "offered, and handed over as the frame is drawn"
    );
    assert_eq!(view.keep_on_card(Some(&render), Some(&volume), &ctx), None);
    assert_eq!(view.refused(&volume), Some(0), "turned down as it is");
    // Offered the same again, as it is each frame until a worker's copy is there.
    view.offer(Some((Arc::clone(&volume), 0)));
    assert!(
        !view.takes_the_frame(&volume),
        "nothing of it is handed over: the frame is free for labels"
    );
    // A copy halved once is what a worker makes, and it fits.
    let copy = Arc::new(volsa_volume::halved_held(&volume).expect("halves"));
    view.offer(Some((copy, 1)));
    assert!(view.takes_the_frame(&volume), "the copy has this frame");
    assert_eq!(until_on_the_card(&mut view, &render, &volume), Some(1));
    assert!(
        !view.takes_the_frame(&volume),
        "the whole of it is there, and the frames are free again"
    );
}

/// Shows NW-02.
#[test]
fn a_volume_turned_down_for_good_takes_no_frame() {
    let Some(render) = a_render_state() else {
        return;
    };
    let ctx = egui::Context::default();
    let (mut view, voxel) = (with_room_for(&render, 0), cube(1, 100.0));
    view.offer(Some((Arc::clone(&voxel), 0)));
    assert_eq!(view.keep_on_card(Some(&render), Some(&voxel), &ctx), None);
    assert_eq!(view.refused(&voxel), None, "nothing smaller to ask for");
    assert!(
        view.needs(&voxel),
        "it is not on the device, and will not be"
    );
    view.offer(Some((Arc::clone(&voxel), 0)));
    assert!(
        !view.takes_the_frame(&voxel),
        "labels are not kept waiting for it"
    );
}

/// Shows NW-08.
#[test]
fn a_volume_is_waited_for_while_it_or_a_smaller_copy_is_coming_and_not_when_none_can() {
    let Some(render) = a_render_state() else {
        return;
    };
    let ctx = egui::Context::default();
    let (mut view, volume) = (with_room_for(&render, 4), cube(8, 100.0));
    view.offer(Some((Arc::clone(&volume), 0)));
    assert_eq!(view.keep_on_card(Some(&render), Some(&volume), &ctx), None);
    assert!(
        view.awaits(&volume),
        "turned down: a smaller copy is being made"
    );
    let copy = Arc::new(volsa_volume::halved_held(&volume).expect("halves"));
    view.offer(Some((copy, 1)));
    assert_eq!(until_on_the_card(&mut view, &render, &volume), Some(1));
    assert!(!view.awaits(&volume), "the whole of the copy is there");
    // A single voxel on a device with no room at all: nothing smaller can be made of it.
    let (mut view, voxel) = (with_room_for(&render, 0), cube(1, 100.0));
    view.offer(Some((Arc::clone(&voxel), 0)));
    assert_eq!(view.keep_on_card(Some(&render), Some(&voxel), &ctx), None);
    assert!(view.needs(&voxel), "it is not on the device");
    assert!(
        !view.awaits(&voxel),
        "and a saved picture does not wait for it"
    );
}

/// Shows NW-07.
#[test]
fn building_ahead_asks_for_frames_until_all_is_built_and_for_the_light_only_while_lit() {
    let Some(render) = a_render_state() else {
        return;
    };
    let (mut view, ctx) = (SceneView::new(Some(&render)), egui::Context::default());
    // One frame of a window that does nothing but build ahead: whether it asks for another.
    let frame = |view: &mut SceneView, lit: bool| {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            view.build_ahead(Some(&render), ui.ctx(), lit);
        });
        output.textures_delta.clear();
        output.viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
            .is_zero()
    };
    // Frames until one asks for no other, and then that the window stays at rest.
    let until_at_rest = |view: &mut SceneView, lit: bool| {
        let mut frames = 0;
        while frame(view, lit) {
            frames += 1;
            assert!(frames < 100, "building ahead never came to an end");
        }
        for _ in 0..20 {
            assert!(!frame(view, lit), "at rest, it asks for no frame");
        }
        frames
    };
    let built = |view: &SceneView| {
        let gpu = view.gpu.as_ref().expect("a device");
        (
            gpu.volume_pipeline().is_built_ahead(),
            gpu.is_light_built_ahead(),
        )
    };
    assert!(until_at_rest(&mut view, false) >= 4, "a piece a frame");
    assert_eq!(
        built(&view),
        (true, false),
        "in even light what a lit picture needs is left alone"
    );
    assert!(until_at_rest(&mut view, true) >= 2, "a piece a frame");
    assert_eq!(built(&view), (true, true), "lit, it is built as well");
    assert_eq!(until_at_rest(&mut view, true), 0, "and then nothing is");
}
