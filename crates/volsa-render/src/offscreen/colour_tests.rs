//! Slices in colour and the colour bar, drawn on a graphics device with no window: grey to
//! the bit as it was before there was colour, every map as the table has it, the other way
//! round when inverted, and labels in their own colours over all of them.

use super::tests::{at, centre, drawn, headless, ramp, red_square};
use super::*;
use crate::colour::ColourMap;
use crate::colour_bar::{ColourBar, ColourBarShader};
use crate::slice_shader::SliceShader;

/// Every way of colouring: each map, the usual way round and inverted.
fn every_colour() -> impl Iterator<Item = Colour> {
    ColourMap::ALL
        .into_iter()
        .flat_map(|map| [false, true].map(|inverted| Colour { map, inverted }))
}

/// Whether two colours are within one step of 255 of each other in every part.
fn near(found: [u8; 3], wanted: [u8; 3]) -> bool {
    found.iter().zip(wanted).all(|(a, b)| a.abs_diff(b) <= 1)
}

/// The colour at the centre of the cell showing voxel (`col`, `row`) of a 4 × 4 image.
fn centre_colour(rgba: &[u8], col: usize, row: usize) -> [u8; 3] {
    at(rgba, col * 15 + 7, row * 15 + 7)
}

/// A made-up image of 37 × 29 values scattered between -200 and 700, the same every time.
fn scattered() -> Vec<f32> {
    let mut seed = 12_345_u32;
    let next = |_| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0 * 900.0 - 200.0
    };
    (0..37 * 29).map(next).collect()
}

/// Shows CM-02.
#[test]
fn grey_is_drawn_to_the_bit_as_it_was_before_there_was_colour() {
    let Some(mut gpu) = headless() else { return };
    let (device, queue) = (gpu.gpu.device.clone(), gpu.gpu.queue.clone());
    let colours = ColourTable::new(&device, &queue);
    let mut before = Headless {
        gpu: Gpu::on(&device, &queue),
        pipeline: SlicePipeline::of(&device, &SliceShader::before_colour(&device, &colours)),
    };
    gpu.upload(29, 37, &scattered()).expect("uploads");
    before.upload(29, 37, &scattered()).expect("uploads");
    // Zoomed, moved and turned, so that nearly every pixel is a blend of four values.
    let askew = ViewTransform::fit()
        .zoomed_about(1.7, [13.0, -8.0])
        .turned_clockwise();
    let pictures = [
        (WindowLevel::new(210.0, 613.0), askew, [233, 187]),
        (
            WindowLevel::new(90.0, 77.7),
            ViewTransform::fit(),
            [512, 400],
        ),
    ];
    for (wl, view, size) in pictures {
        let was = before.render(wl, &view, size).expect("renders");
        let unset = gpu.render(wl, &view, size).expect("renders");
        assert!(unset == was, "grey, never set, is not as it was");
        gpu.colour(Colour::default());
        let set = gpu.render(wl, &view, size).expect("renders");
        assert!(set == was, "grey, chosen, is not as it was");
        let greys: std::collections::BTreeSet<u8> = was.iter().step_by(4).copied().collect();
        assert!(greys.len() > 200, "the picture holds {} greys", greys.len());
    }
}

/// Shows CM-02.
#[test]
fn whole_shares_of_the_window_are_their_own_greys_exactly() {
    let Some(mut gpu) = headless() else { return };
    // 256 values, 0 to 255, through a window from 0 to 255, a screen pixel to each.
    let values: Vec<f32> = (0..=255_u8).map(f32::from).collect();
    gpu.upload(16, 16, &values).expect("uploads");
    let wl = WindowLevel::new(127.5, 255.0);
    let rgba = gpu
        .render(wl, &ViewTransform::fit(), [16, 16])
        .expect("renders");
    let wanted: Vec<u8> = (0..=255_u8)
        .flat_map(|grey| [grey, grey, grey, 255])
        .collect();
    assert_eq!(rgba, wanted);
}

/// Shows CM-01.
#[test]
fn a_slice_in_a_map_shows_each_value_in_the_colour_of_its_share_of_the_window() {
    let Some(mut gpu) = headless() else { return };
    gpu.upload(4, 4, &ramp()).expect("uploads");
    // Black at -0.5 and white at 15.5: voxel n is (n + 0.5) / 16 of the way.
    let wl = WindowLevel::new(7.5, 16.0);
    for colour in every_colour() {
        gpu.colour(colour);
        let rgba = drawn(&mut gpu, wl, &ViewTransform::fit());
        for voxel in 0..16_u8 {
            let share = (f32::from(voxel) + 0.5) / 16.0;
            let (col, row) = (usize::from(voxel % 4), usize::from(voxel / 4));
            let found = centre_colour(&rgba, col, row);
            assert!(
                near(found, colour.bytes(share)),
                "{colour:?} voxel {voxel}: {found:?} for {:?}",
                colour.bytes(share)
            );
        }
        assert!(rgba.iter().skip(3).step_by(4).all(|alpha| *alpha == 255));
    }
}

/// Shows CM-04.
#[test]
fn inverting_turns_grey_round_and_needs_no_new_upload() {
    let Some(mut gpu) = headless() else { return };
    gpu.upload(4, 4, &ramp()).expect("uploads");
    let (wl, fit) = (WindowLevel::new(7.5, 16.0), ViewTransform::fit());
    let plain = drawn(&mut gpu, wl, &fit);
    gpu.colour(Colour {
        map: ColourMap::Grey,
        inverted: true,
    });
    let inverted = drawn(&mut gpu, wl, &fit);
    for voxel in 0..16 {
        let (col, row) = (voxel % 4, voxel / 4);
        let (was, is) = (centre(&plain, col, row), centre(&inverted, col, row));
        assert!(is.abs_diff(255 - was) <= 1, "voxel {voxel}: {is} for {was}");
    }
    gpu.colour(Colour::default());
    assert_eq!(drawn(&mut gpu, wl, &fit), plain, "and back again");
}

/// Shows CM-04.
#[test]
fn outside_the_image_is_black_in_every_colour() {
    let Some(mut gpu) = headless() else { return };
    // Four columns by two rows leaves a band above and below in a square viewport.
    gpu.upload(2, 4, &[100.0; 8]).expect("uploads");
    for colour in every_colour() {
        gpu.colour(colour);
        let wl = WindowLevel::new(500.0, 100.0);
        let rgba = drawn(&mut gpu, wl, &ViewTransform::fit());
        assert_eq!(at(&rgba, 30, 2), [0, 0, 0], "{colour:?} above the image");
        assert_eq!(at(&rgba, 30, 57), [0, 0, 0], "{colour:?} below the image");
        // The image itself is below the window: the colour of its low end.
        assert!(near(at(&rgba, 30, 30), colour.bytes(0.0)), "{colour:?}");
    }
}

/// Shows CM-11.
#[test]
fn labels_keep_their_own_colours_over_every_map() {
    let Some(mut gpu) = headless() else { return };
    // Every value in the middle of the window, so that each map shows a colour of its own.
    gpu.upload(4, 4, &[50.0; 16]).expect("uploads");
    let (wl, fit) = (WindowLevel::new(50.0, 100.0), ViewTransform::fit());
    let place = Affine::identity();
    for colour in every_colour() {
        gpu.colour(colour);
        let under = colour.bytes(0.5);
        assert!(gpu.label(Some(&red_square()), Overlay::Outline, (&place, 0)));
        let outlined = drawn(&mut gpu, wl, &fit);
        assert_eq!(at(&outlined, 14, 22), [255, 0, 0], "{colour:?}: the line");
        assert!(near(at(&outlined, 22, 22), under), "{colour:?}: inside");
        assert!(near(at(&outlined, 52, 52), under), "{colour:?}: outside");
        assert!(gpu.label(Some(&red_square()), Overlay::Filled, (&place, 0)));
        let filled = drawn(&mut gpu, wl, &fit);
        let mixed = |from: u8, to: f32| f32::from(from) + (to - f32::from(from)) * crate::FILL;
        let found = at(&filled, 22, 22);
        let wanted = [
            mixed(under[0], 255.0),
            mixed(under[1], 0.0),
            mixed(under[2], 0.0),
        ];
        let close = found
            .iter()
            .zip(wanted)
            .all(|(found, wanted)| (f32::from(*found) - wanted).abs() <= 2.0);
        assert!(close, "{colour:?}: tinted {found:?} for {wanted:?}");
        assert_eq!(at(&filled, 14, 22), [255, 0, 0], "{colour:?}: its line");
    }
}

/// A bar of `colour` drawn 256 pixels long and 4 high, or `None` with no graphics adapter.
fn bar(colour: Option<Colour>) -> Option<Vec<u8>> {
    let gpu = headless()?.gpu;
    let colours = ColourTable::new(&gpu.device, &gpu.queue);
    let shader = ColourBarShader::new(&gpu.device, TARGET, &colours);
    let bar = ColourBar::of(&gpu.device, &shader);
    if let Some(colour) = colour {
        bar.set(&gpu.queue, colour);
        // The same again writes nothing, and changes nothing.
        bar.set(&gpu.queue, colour);
    }
    Some(gpu.picture([256, 4], |pass| bar.draw(pass)).expect("draws"))
}

/// Shows CM-01 and CM-08.
#[test]
fn the_bar_shows_a_map_from_the_low_end_of_the_window_to_the_high_as_the_table_has_it() {
    for colour in every_colour() {
        let Some(rgba) = bar(Some(colour)) else {
            return;
        };
        for x in 0..256_usize {
            let share = (x as f32 + 0.5) / 256.0;
            for y in [0, 3] {
                let start = (y * 256 + x) * 4;
                let found = [rgba[start], rgba[start + 1], rgba[start + 2]];
                assert!(
                    near(found, colour.bytes(share)),
                    "{colour:?} at {x}: {found:?} for {:?}",
                    colour.bytes(share)
                );
            }
        }
    }
}

/// Shows CM-01.
#[test]
fn a_bar_never_set_draws_nothing() {
    let Some(rgba) = bar(None) else { return };
    assert!(
        rgba.as_chunks::<4>()
            .0
            .iter()
            .all(|px| px[..3] == [0, 0, 0])
    );
}
