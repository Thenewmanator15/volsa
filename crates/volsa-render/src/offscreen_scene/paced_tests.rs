//! A held volume handed over from slabs made ready on a thread of their own: the device ends
//! up holding exactly what it held when the thread that draws made the texels itself, no
//! step hands over more than it is allowed, and that thread reads no slab.

use std::sync::Arc;

use volsa_core::{HeldVolume, Stored};

use super::*;
use crate::testing::headless_scene;
use crate::testing::held::{DIMS, SLICE_BYTES, made_up, put_away, texels_as_before};
use crate::upload::{CardRoom, UploadState};

const KINDS: [Stored; 3] = [Stored::Unsigned16, Stored::Signed16, Stored::Float32];

/// A device's room made so small that the made-up volume goes into three textures, of 9, 9
/// and 4 slices.
fn three_textures(gpu: &HeadlessScene) -> CardRoom {
    CardRoom {
        texture_bytes: 9 * SLICE_BYTES,
        ..CardRoom::of(&gpu.gpu.device, None)
    }
}

/// Hand `held` over with at most `at_most` bytes a step, each slab waited for as no window
/// does; the bytes each step handed over.
fn hand_over(
    gpu: &mut HeadlessScene,
    held: &Arc<HeldVolume>,
    room: CardRoom,
    at_most: u64,
) -> Vec<u64> {
    let (device, queue) = (&gpu.gpu.device, &gpu.gpu.queue);
    gpu.pipeline
        .start_upload(device, Arc::clone(held), room)
        .expect("room");
    let (mut steps, mut before) = (Vec::new(), 0);
    loop {
        gpu.pipeline.await_upload();
        match gpu.pipeline.continue_upload(device, queue, at_most) {
            UploadState::Going { done, .. } => {
                steps.push(done - before);
                before = done;
            }
            UploadState::Done => {
                let of: u64 = DIMS.into_iter().map(u64::from).product::<u64>() * 2;
                steps.push(of - before);
                return steps;
            }
            other => panic!("not handed over: {other:?}"),
        }
        assert!(steps.len() < 1000, "it never got there");
    }
}

/// What the device holds of the volume: the texels of each of its textures.
fn as_held(gpu: &HeadlessScene) -> Vec<Vec<u16>> {
    let (placed, _) = gpu.pipeline.placed().expect("a volume");
    let textures = placed.values().iter();
    textures.map(|texture| gpu.gpu.halves_of(texture)).collect()
}

/// The texels of each texture of a plan, cut from all the texels of the volume.
fn cut(all: &[u16], gpu: &HeadlessScene) -> Vec<Vec<u16>> {
    let (placed, _) = gpu.pipeline.placed().expect("a volume");
    let in_a_slice = (DIMS[0] * DIMS[1]) as usize;
    (0..placed.plan.count())
        .map(|slab| {
            let slices = placed.plan.slices(slab);
            all[slices.start as usize * in_a_slice..slices.end as usize * in_a_slice].to_vec()
        })
        .collect()
}

/// Shows NW-03.
#[test]
fn the_device_holds_the_texels_it_held_when_the_drawing_thread_made_them() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    for stored in KINDS {
        let held = made_up(stored);
        let whole = CardRoom::of(&gpu.gpu.device, None);
        let (before, mapped) = texels_as_before(&held, whole.format(stored));
        for room in [whole, three_textures(&gpu)] {
            for at_most in [1, 3 * SLICE_BYTES, 7 * SLICE_BYTES, u64::MAX] {
                hand_over(&mut gpu, &held, room, at_most);
                let said = format!("{stored:?}, {at_most} bytes a step");
                assert_eq!(as_held(&gpu), cut(&before, &gpu), "{said}");
                let (placed, _) = gpu.pipeline.placed().expect("a volume");
                assert_eq!((placed.smallest, placed.span), mapped, "{said}");
            }
        }
        let (placed, _) = gpu.pipeline.placed().expect("a volume");
        assert_eq!(placed.plan.depths, [9, 9, 4]);
    }
}

/// Shows NW-03.
#[test]
fn the_blocks_of_largest_values_do_not_depend_on_the_bytes_a_step() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    for stored in KINDS {
        let held = made_up(stored);
        let room = CardRoom::of(&gpu.gpu.device, None);
        hand_over(&mut gpu, &held, room, u64::MAX);
        let at_once = gpu.blocks_as_held().expect("blocks");
        assert!(at_once.iter().any(|block| *block > 0), "{stored:?}");
        for (room, at_most) in [(room, 1), (three_textures(&gpu), 3 * SLICE_BYTES)] {
            hand_over(&mut gpu, &held, room, at_most);
            assert_eq!(gpu.blocks_as_held().expect("blocks"), at_once, "{stored:?}");
        }
    }
}

/// Shows NW-02.
#[test]
fn no_step_hands_over_more_than_it_is_allowed_and_one_slice_at_least() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let held = made_up(Stored::Signed16);
    let room = three_textures(&gpu);
    let of = u64::from(DIMS[2]) * SLICE_BYTES;
    for at_most in [3 * SLICE_BYTES, 3 * SLICE_BYTES + 100, 5 * SLICE_BYTES] {
        let steps = hand_over(&mut gpu, &held, room, at_most);
        assert_eq!(steps.iter().sum::<u64>(), of);
        for step in &steps {
            assert!(*step <= at_most, "{step} bytes in a step of {at_most}");
            assert!(*step > 0 && step % SLICE_BYTES == 0, "whole slices: {step}");
        }
    }
    // Allowed less than a slice, a step still hands one over, so that it ends.
    let steps = hand_over(&mut gpu, &held, room, 1);
    assert_eq!(steps, vec![SLICE_BYTES; DIMS[2] as usize]);
}

/// Shows NW-01.
#[test]
fn the_thread_that_draws_reads_no_slab_that_has_been_put_away() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    for stored in KINDS {
        let here = made_up(stored);
        let room = CardRoom::of(&gpu.gpu.device, None);
        hand_over(&mut gpu, &here, room, 3 * SLICE_BYTES);
        let from_memory = as_held(&gpu);
        let away = made_up(stored);
        let shelf = put_away(&away);
        hand_over(&mut gpu, &away, room, 3 * SLICE_BYTES);
        assert_eq!(as_held(&gpu), from_memory, "{stored:?}");
        let me = std::thread::current().id();
        let readers = shelf.readers();
        assert!(!readers.is_empty(), "{stored:?}: the slabs were read back");
        assert!(
            readers.iter().all(|reader| *reader != me),
            "{stored:?}: this thread read a slab from where it was put away"
        );
    }
}

/// Shows NW-01.
#[test]
fn a_step_with_no_slab_ready_hands_nothing_over_and_does_not_wait() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let held = made_up(Stored::Float32);
    let (device, queue) = (&gpu.gpu.device, &gpu.gpu.queue);
    let room = CardRoom::of(device, None);
    gpu.pipeline
        .start_upload(device, Arc::clone(&held), room)
        .expect("room");
    // However often it is asked before the slabs are ready, it says how far it has got.
    let (mut steps, mut last) = (0_u32, 0);
    loop {
        match gpu.pipeline.continue_upload(device, queue, SLICE_BYTES) {
            UploadState::Going { done, .. } => {
                assert!(done == last || done == last + SLICE_BYTES);
                last = done;
            }
            UploadState::Done => break,
            other => panic!("not handed over: {other:?}"),
        }
        steps += 1;
        std::thread::yield_now();
    }
    assert!(
        steps >= DIMS[2] - 1,
        "a slice a step at most: {steps} steps"
    );
}
