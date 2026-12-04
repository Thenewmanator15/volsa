//! Planes in colour, drawn on a graphics device with no window: grey to the bit as it was
//! before there was colour, every map as the table has it, and the same colour for the same
//! value in a plane, in a slice drawn from the volume and in a slice drawn from its own image.

use volsa_core::{Volume, WindowLevel};
use volsa_volume::PlaneKind;

use super::plane_tests::view;
use super::tests::{MIDDLE, at};
use super::*;
use crate::colour::{Colour, ColourMap};
use crate::labels::{Overlay, PartLook};
use crate::offscreen::Headless;
use crate::plane_pipeline::PlaneShader;
use crate::testing::{MM, RED, SIDE, ball, ball_labels, ball_window, centred, headless_scene};
use crate::view::ViewTransform;

/// The values of the test ball's core and shell, and where a pixel of each lies in an axial
/// picture through its middle: 10 mm, 19 pixels, from the middle is in the shell.
const CORE_VALUE: f32 = 300.0;
const SHELL_VALUE: f32 = 100.0;
const IN_THE_SHELL: (u32, u32) = (67, 48);
/// A pixel of that picture in the air round the ball, inside the volume.
const IN_THE_AIR: (u32, u32) = (86, 48);

/// Every way of colouring: each map, the usual way round and inverted.
fn every_colour() -> impl Iterator<Item = Colour> {
    ColourMap::ALL
        .into_iter()
        .flat_map(|map| [false, true].map(|inverted| Colour { map, inverted }))
}

fn rgb(rgba: &[u8], (x, y): (u32, u32)) -> [u8; 3] {
    let at = ((y * SIDE + x) * 4) as usize;
    [rgba[at], rgba[at + 1], rgba[at + 2]]
}

/// Whether two colours are within one step of 255 of each other in every part.
fn near(found: [u8; 3], wanted: [u8; 3]) -> bool {
    found.iter().zip(wanted).all(|(a, b)| a.abs_diff(b) <= 1)
}

/// The share of the ball's window a value is.
fn share(value: f32) -> f32 {
    let window = ball_window();
    (value - window.low()) / window.width
}

/// A made-up volume of 24 voxels each way, 2 mm apart, its values scattered between -200
/// and 700, the same every time.
fn scattered() -> Volume {
    let mut seed = 54_321_u32;
    let next = |_| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0 * 900.0 - 200.0
    };
    let values = (0..24 * 24 * 24).map(next).collect();
    let steps = MM.map(|step| step.map(|part| part * 2.0));
    Volume::new([24; 3], values, centred([24; 3], steps)).expect("adds up")
}

fn axial(volume: &Volume) -> crate::PlaneView {
    view(volume, PlaneKind::Axial, [0.0; 3], true, 1.0)
}

/// Shows CM-02.
#[test]
fn grey_planes_are_drawn_to_the_bit_as_they_were_before_there_was_colour() {
    let (Some(mut gpu), Some(mut before)) = (headless_scene(), headless_scene()) else {
        return;
    };
    let (device, queue) = before.device();
    let colours = crate::ColourTable::new(&device, &queue);
    before.plane = PlanePipeline::of(&device, &PlaneShader::before_colour(&device, &colours));
    let volume = scattered();
    gpu.upload(&volume).expect("uploads");
    before.upload(&volume).expect("uploads");
    // Through a point off every voxel centre, magnified by an odd amount, through a window
    // of no round numbers: nearly every pixel is a blend of eight values.
    let window = WindowLevel::new(287.3, 733.3);
    for kind in PlaneKind::ALL {
        for zoom in [1.0, 1.37] {
            let view = view(&volume, kind, [3.3, -2.2, 1.1], true, zoom);
            let size = [SIDE, SIDE];
            let was = before.render_plane(&view, window, size).expect("renders");
            let unset = gpu.render_plane(&view, window, size).expect("renders");
            assert!(unset == was, "{kind:?} at {zoom}: grey, never set");
            gpu.colour_planes(Colour::default());
            let set = gpu.render_plane(&view, window, size).expect("renders");
            assert!(set == was, "{kind:?} at {zoom}: grey, chosen");
            let greys: std::collections::BTreeSet<u8> = was.iter().step_by(4).copied().collect();
            assert!(greys.len() > 200, "the picture holds {} greys", greys.len());
        }
    }
}

/// Shows CM-01.
#[test]
fn a_plane_in_a_map_shows_each_value_in_the_colour_of_its_share_of_the_window() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let volume = ball();
    gpu.upload(&volume).expect("uploads");
    let view = axial(&volume);
    for colour in every_colour() {
        gpu.colour_planes(colour);
        let rgba = gpu
            .render_plane(&view, ball_window(), [SIDE, SIDE])
            .expect("renders");
        let places = [
            (MIDDLE, CORE_VALUE),
            (IN_THE_SHELL, SHELL_VALUE),
            (IN_THE_AIR, 0.0),
        ];
        for (place, value) in places {
            let (found, wanted) = (rgb(&rgba, place), colour.bytes(share(value)));
            assert!(
                near(found, wanted),
                "{colour:?} at {place:?}: {found:?} for {wanted:?}"
            );
        }
        assert_eq!(rgba[3], 255, "every pixel is opaque");
    }
    // In grey the first part of a pixel is the grey the older tests read.
    gpu.colour_planes(Colour::default());
    let rgba = gpu
        .render_plane(&view, ball_window(), [SIDE, SIDE])
        .expect("renders");
    assert_eq!(rgb(&rgba, MIDDLE), [at(&rgba, MIDDLE); 3]);
}

/// Shows CM-04.
#[test]
fn beyond_the_volume_a_plane_is_black_in_every_colour() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let volume = ball();
    gpu.upload(&volume).expect("uploads");
    // Half the size: the 48 mm volume takes the middle half of the picture.
    let view = view(&volume, PlaneKind::Axial, [0.0; 3], true, 0.5);
    for colour in every_colour() {
        gpu.colour_planes(colour);
        let rgba = gpu
            .render_plane(&view, ball_window(), [SIDE, SIDE])
            .expect("renders");
        assert_eq!(
            rgb(&rgba, (4, 4)),
            [0, 0, 0],
            "{colour:?}: beyond the volume"
        );
        // The air inside the volume is the colour of the window's low end, which is not
        // black in every map, and never in an inverted one.
        let air = rgb(&rgba, (28, 28));
        assert!(near(air, colour.bytes(0.0)), "{colour:?}: air is {air:?}");
    }
}

/// Shows CM-05.
#[test]
fn a_value_is_the_same_colour_in_a_plane_a_slice_from_the_volume_and_a_slice_of_its_own() {
    let (Some(mut scene), Ok(mut slice)) = (headless_scene(), Headless::new()) else {
        return;
    };
    let volume = ball();
    scene.upload(&volume).expect("uploads");
    // A slice of its own: one image, all of the core's value.
    slice.upload(4, 4, &[CORE_VALUE; 16]).expect("uploads");
    let plane = axial(&volume);
    // The middle slice of the volume, a pixel to a voxel, as a viewport draws it from the card.
    let corner = volume
        .voxel_to_patient()
        .apply(volsa_core::Point::new(0.0, 0.0, 24.0));
    let sides = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for colour in every_colour() {
        scene.colour_planes(colour);
        slice.colour(colour);
        let wanted = colour.bytes(share(CORE_VALUE));
        let in_plane = scene
            .render_plane(&plane, ball_window(), [SIDE, SIDE])
            .expect("renders");
        let from_volume = scene
            .render_through((corner, sides), ball_window(), [48, 48])
            .expect("renders");
        let own = slice
            .render(ball_window(), &ViewTransform::fit(), [60, 60])
            .expect("renders");
        let seen = [
            rgb(&in_plane, MIDDLE),
            [0, 1, 2].map(|part| from_volume[(24 * 48 + 24) * 4 + part]),
            [0, 1, 2].map(|part| own[(30 * 60 + 30) * 4 + part]),
        ];
        for found in seen {
            assert!(near(found, wanted), "{colour:?}: {seen:?} for {wanted:?}");
        }
    }
}

/// Shows CM-11.
#[test]
fn labels_keep_their_own_colours_over_a_plane_in_every_map() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let (volume, set) = (ball(), ball_labels([0.0; 3]));
    gpu.upload(&volume).expect("uploads");
    assert!(gpu.label(Some(&set)), "there is room for them");
    let solid = |part: &volsa_labels::Part| PartLook {
        colour: part.colour,
        opacity: 1.0,
        through: false,
    };
    let looks: Vec<PartLook> = set.parts.iter().map(solid).collect();
    gpu.set_looks(&looks, None);
    gpu.overlay(Overlay::Outline);
    let view = axial(&volume);
    // Where the lines are, and in which of the labels' colours: as grey shows them.
    let grey = gpu
        .render_plane(&view, ball_window(), [SIDE, SIDE])
        .expect("renders");
    let lines: Vec<(u32, u32)> = (0..SIDE * SIDE)
        .map(|pixel| (pixel % SIDE, pixel / SIDE))
        .filter(|place| rgb(&grey, *place) == RED)
        .collect();
    assert!(lines.len() > 20, "{} pixels of red line", lines.len());
    for colour in every_colour() {
        gpu.colour_planes(colour);
        let rgba = gpu
            .render_plane(&view, ball_window(), [SIDE, SIDE])
            .expect("renders");
        for place in &lines {
            assert_eq!(rgb(&rgba, *place), RED, "{colour:?} at {place:?}");
        }
    }
}
