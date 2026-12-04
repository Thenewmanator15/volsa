//! A volume the graphics device turns down, on a real device taken to have too little room for
//! it: nothing is halved on the thread that draws, the scene says a smaller copy is being
//! made, and the copy goes on the device once it is offered.

use std::sync::Arc;

use volsa_render::CardRoom;

use super::picture::REDUCING;
use super::*;
use crate::testing::{a_render_state, cube};

/// Shows NV-11.
#[test]
fn a_volume_the_device_turns_down_waits_for_a_smaller_copy_and_is_not_halved_here() {
    let Some(render) = a_render_state() else {
        return;
    };
    let ctx = egui::Context::default();
    let mut view = SceneView::new(Some(&render));
    // The device is taken to hold nothing more than 4 voxels across: a cube of 8 is too much.
    view.room = CardRoom {
        longest_side: 4,
        ..view.room
    };
    let volume = cube(8, 100.0);
    let offered = |view: &mut SceneView, card: (Arc<HeldVolume>, u32)| {
        view.offer(Some(card));
        view.keep_on_card(Some(&render), Some(&volume), &ctx)
    };
    assert_eq!(offered(&mut view, (Arc::clone(&volume), 0)), None);
    assert_eq!(view.refused(&volume), Some(0), "turned down as it is");
    assert!(!view.is_uploading(), "and nothing of it is on its way");
    assert_eq!(view.said_of_the_device(), Some(REDUCING));
    assert!(view.needs(&volume), "it has still to go on the device");
    // Offered the same again, as it is each frame until a worker's copy is there.
    assert_eq!(offered(&mut view, (Arc::clone(&volume), 0)), None);
    assert_eq!(view.refused(&volume), Some(0));
    // A copy halved once is what a worker makes, and it fits.
    let copy = Arc::new(volsa_volume::halved_held(&volume).expect("halves"));
    let mut done = offered(&mut view, (copy, 1));
    let mut frames = 0;
    // No frame waits for the copy's slabs to be made ready: a few frames, and it is there.
    while done.is_none() && frames < 10_000 {
        frames += 1;
        std::thread::yield_now();
        done = view.keep_on_card(Some(&render), Some(&volume), &ctx);
    }
    assert_eq!(done, Some(1), "on the device, halved once");
    assert_eq!(view.refused(&volume), None);
    assert!(!view.needs(&volume));
    assert_eq!(view.said_of_the_device(), None);
}

/// Shows NV-11.
#[test]
fn a_volume_that_cannot_be_made_smaller_is_not_said_to_be_on_its_way() {
    let Some(render) = a_render_state() else {
        return;
    };
    let ctx = egui::Context::default();
    let mut view = SceneView::new(Some(&render));
    view.room = CardRoom {
        longest_side: 0,
        ..view.room
    };
    let voxel = cube(1, 100.0);
    view.offer(Some((Arc::clone(&voxel), 0)));
    assert_eq!(view.keep_on_card(Some(&render), Some(&voxel), &ctx), None);
    assert_eq!(view.refused(&voxel), None, "nothing smaller to ask for");
    assert_eq!(
        view.said_of_the_device(),
        None,
        "the scene says it cannot draw"
    );
}
