//! Labels handed to the device a little each step: the device ends up holding exactly the
//! labels handed over at once, with the same blocks that hold no part and the same picture,
//! no step hands over more than it is allowed, and nothing is given to draw from before the
//! last slice is there.

use volsa_labels::LabelSet;

use super::*;
use crate::camera::NamedView;
use crate::labels::{LabelsUpload, LabelsUploadState};
use crate::scene::Look;
use crate::testing::{SIDE, ball, ball_labels, headless_scene, scene_of};

/// The bytes of one slice of the ball's labels: 30 by 30 part numbers.
const SLICE_BYTES: u64 = 30 * 30 * 2;
const SLICES: u64 = 30;

/// Hand `set` over with at most `at_most` bytes a step; the labels, and the bytes handed over
/// after each step before the last.
fn hand_over(gpu: &HeadlessScene, set: &LabelSet, at_most: u64) -> (LabelsOnDevice, Vec<u64>) {
    let (device, queue) = (&gpu.gpu.device, &gpu.gpu.queue);
    let mut upload = LabelsUpload::start(device, set).expect("room");
    let mut steps = Vec::new();
    loop {
        match upload.carry_on(device, queue, set, at_most) {
            LabelsUploadState::Going { done, of } => {
                assert_eq!(of, SLICES * SLICE_BYTES);
                steps.push(done);
            }
            LabelsUploadState::Done(labels) => return (labels, steps),
            LabelsUploadState::Failed => panic!("not handed over"),
        }
        assert!(steps.len() < 1000, "it never got there");
    }
}

/// Draw the solids from `labels`, and give the picture and the blocks that hold a part.
fn solids(gpu: &mut HeadlessScene, labels: LabelsOnDevice) -> (Vec<u8>, Vec<u16>) {
    let (device, queue) = (&gpu.gpu.device, &gpu.gpu.queue);
    gpu.parts.show(device, queue, Some(&labels));
    gpu.labels = Some(labels);
    let scene = SceneParams {
        skip_empty: true,
        ..scene_of(&ball(), NamedView::Anterior, Look::Parts)
    };
    let picture = gpu.render_parts(&scene, [SIDE, SIDE]).expect("draws");
    (picture, gpu.part_blocks_as_held().unwrap_or_default())
}

/// Shows NW-04.
#[test]
fn labels_handed_over_a_little_a_step_are_the_labels_handed_over_at_once() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let set = ball_labels([0.0; 3]);
    let at_once = LabelsOnDevice::put(&gpu.gpu.device, &gpu.gpu.queue, &set).expect("room");
    assert_eq!(gpu.gpu.halves_of(at_once.parts_texture()), set.numbers);
    let whole = solids(&mut gpu, at_once);
    assert!(whole.0.iter().any(|&byte| byte > 0 && byte < 255));
    for at_most in [1, 4 * SLICE_BYTES, 7 * SLICE_BYTES + 5, u64::MAX] {
        let (labels, _) = hand_over(&gpu, &set, at_most);
        let said = format!("{at_most} bytes a step");
        assert_eq!(
            gpu.gpu.halves_of(labels.parts_texture()),
            set.numbers,
            "{said}"
        );
        let paced = solids(&mut gpu, labels);
        assert!(paced.0 == whole.0, "{said}: another picture");
        assert_eq!(paced.1, whole.1, "{said}: other blocks that hold a part");
    }
}

/// Shows NW-02.
#[test]
fn no_step_of_labels_hands_over_more_than_it_is_allowed_and_one_slice_at_least() {
    let Some(gpu) = headless_scene() else {
        return;
    };
    let set = ball_labels([0.0; 3]);
    for at_most in [4 * SLICE_BYTES, 7 * SLICE_BYTES + 5] {
        let (_, steps) = hand_over(&gpu, &set, at_most);
        let whole_slices = at_most / SLICE_BYTES * SLICE_BYTES;
        let expected: Vec<u64> = (1..=SLICES)
            .map(|step| step * whole_slices)
            .take_while(|done| *done < SLICES * SLICE_BYTES)
            .collect();
        assert_eq!(steps, expected, "{at_most} bytes a step");
    }
    // Allowed less than a slice, a step still hands one over, so that it ends.
    let (_, steps) = hand_over(&gpu, &set, 1);
    let a_slice_a_step: Vec<u64> = (1..SLICES).map(|slice| slice * SLICE_BYTES).collect();
    assert_eq!(steps, a_slice_a_step);
}

/// Shows NW-04.
#[test]
fn labels_are_given_to_draw_from_only_with_their_last_slice() {
    let Some(gpu) = headless_scene() else {
        return;
    };
    let set = ball_labels([0.0; 3]);
    let (device, queue) = (&gpu.gpu.device, &gpu.gpu.queue);
    let mut upload = LabelsUpload::start(device, &set).expect("room");
    let half = SLICES / 2 * SLICE_BYTES;
    let first = upload.carry_on(device, queue, &set, half);
    assert!(
        matches!(first, LabelsUploadState::Going { done, .. } if done == half),
        "half of them is not labels to draw from"
    );
    // Another set than the one begun with is refused, and nothing is given.
    let mut other = ball_labels([0.0; 3]);
    other.dims = [30, 30, 29];
    other.numbers.truncate(30 * 30 * 29);
    let refused = upload.carry_on(device, queue, &other, half);
    assert!(matches!(refused, LabelsUploadState::Failed));
    let last = upload.carry_on(device, queue, &set, half);
    assert!(matches!(last, LabelsUploadState::Done(_)));
}
