//! The scan compared drawn beside the scan shown: left of the line the one, right of it the
//! other, each to the pixel as it is drawn alone, and a point of the patient at one pixel on
//! both sides when the two are placed alike.

use std::sync::Arc;

use volsa_core::{
    Affine, HeldVolume, Patient, Point, Rescale, SliceIn, Stored, Voxel, WindowLevel,
};

use super::*;
use crate::colour::{Colour, ColourMap};
use crate::plane_pipeline::SecondLayer;
use crate::testing::headless_scene;

/// Columns, rows and slices of the made-up scans.
const DIMS: [u32; 3] = [32, 32, 12];
/// The slice drawn.
const DEPTH: f64 = 6.0;

/// Where the made-up scans lie: 0.8 mm voxels, 2 mm slices, moved by `shift` mm.
fn placed(shift: [f64; 3]) -> Affine<Voxel, Patient> {
    Affine::from_columns([0.8, 0.0, 0.0], [0.0, 0.8, 0.0], [0.0, 0.0, 2.0], shift)
}

/// A made-up scan whose stored number at each voxel is `number(col, row, slice)`.
fn scan(shift: [f64; 3], number: impl Fn(u32, u32, u32) -> u16) -> Arc<HeldVolume> {
    let [cols, rows, slices] = DIMS;
    let rescale = Rescale {
        slope: 1.0,
        intercept: 0.0,
    };
    let held = HeldVolume::new(DIMS, placed(shift), Stored::Unsigned16, rescale, 1 << 20);
    let held = held.expect("a volume");
    for slice in 0..slices {
        let numbers: Vec<u16> = (0..rows)
            .flat_map(|row| (0..cols).map(move |col| (col, row)))
            .map(|(col, row)| number(col, row, slice))
            .collect();
        held.put_slice(slice, SliceIn::Unsigned(&numbers))
            .expect("fits");
    }
    Arc::new(held)
}

fn older() -> Arc<HeldVolume> {
    scan([0.0; 3], |col, row, slice| {
        u16::try_from(col * 11 + row * 3 + slice).expect("small")
    })
}

fn newer() -> Arc<HeldVolume> {
    scan([0.0; 3], |col, row, slice| {
        u16::try_from(400 - col * 5 + row * 7 + slice * 2).expect("small")
    })
}

fn window() -> WindowLevel {
    WindowLevel {
        center: 250.0,
        width: 500.0,
    }
}

/// The axial slice at [`DEPTH`], a pixel to a voxel, each pixel's centre on a voxel's.
fn slice(shift: [f64; 3]) -> (Point<Patient>, [[f64; 3]; 2]) {
    let corner = placed(shift).apply(Point::<Voxel>::new(-0.5, -0.5, DEPTH));
    (corner, [[0.8, 0.0, 0.0], [0.0, 0.8, 0.0]])
}

fn drawn(gpu: &mut HeadlessScene) -> Vec<u8> {
    let [cols, rows, _] = DIMS;
    gpu.render_through(slice([0.0; 3]), window(), [cols, rows])
        .expect("renders")
}

/// The scan drawn alone, as the scan shown.
fn alone(gpu: &mut HeadlessScene, held: &Arc<HeldVolume>) -> Vec<u8> {
    gpu.upload_held(held).expect("uploads");
    gpu.compare_planes(None);
    drawn(gpu)
}

fn layer(lined_up: Affine<Patient, Patient>, line: f32) -> SecondLayer {
    SecondLayer {
        lined_up,
        window: window(),
        colour: Colour::default(),
        line,
    }
}

/// Every column of `picture` left of `line` is the same in `left`, and every other in `right`.
fn split_at(picture: &[u8], line: u32, left: &[u8], right: &[u8]) {
    let [cols, rows, _] = DIMS;
    for row in 0..rows {
        for col in 0..cols {
            let at = ((row * cols + col) * 4) as usize;
            let wanted = if col < line { left } else { right };
            assert_eq!(
                picture[at..at + 4],
                wanted[at..at + 4],
                "column {col}, row {row}, line {line}"
            );
        }
    }
}

/// Shows WP-05 and WP-08.
#[test]
fn left_of_the_line_is_the_scan_shown_and_right_of_it_the_scan_compared_to_the_pixel() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let (first, second) = (older(), newer());
    let first_alone = alone(&mut gpu, &first);
    let second_alone = alone(&mut gpu, &second);
    assert_ne!(first_alone, second_alone, "the two scans look unlike");
    gpu.upload_held(&first).expect("uploads");
    gpu.compare_with(&second).expect("fits one texture");
    for (share, line) in [(0.5, 16), (0.25, 8), (0.0, 0), (1.0, 32)] {
        gpu.compare_planes(Some(layer(Affine::identity(), share)));
        split_at(&drawn(&mut gpu), line, &first_alone, &second_alone);
    }
    // Stopped, the scan shown is alone again and the device holds nothing of the other.
    assert_eq!(gpu.stop_comparing(), 0);
    assert_eq!(drawn(&mut gpu), first_alone);
}

/// Shows WP-05.
#[test]
fn a_scan_compared_with_itself_is_the_one_picture_on_both_sides() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let first = older();
    let first_alone = alone(&mut gpu, &first);
    gpu.compare_with(&first).expect("fits one texture");
    gpu.compare_planes(Some(layer(Affine::identity(), 0.5)));
    assert_eq!(
        drawn(&mut gpu),
        first_alone,
        "a point of the patient at one pixel"
    );
}

/// Shows WP-05.
#[test]
fn a_scan_placed_elsewhere_is_read_through_the_lining_up_at_the_same_point_of_the_patient() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let first = older();
    let first_alone = alone(&mut gpu, &first);
    // The same made-up head, lying 4 mm further along and 1.6 mm further back.
    let shift = [4.0, 1.6, 0.0];
    let moved = scan(shift, |col, row, slice| {
        u16::try_from(col * 11 + row * 3 + slice).expect("small")
    });
    gpu.compare_with(&moved).expect("fits one texture");
    // As scanned, the right half shows other voxels than the first scan does there.
    gpu.compare_planes(Some(layer(Affine::identity(), 0.0)));
    assert_ne!(drawn(&mut gpu), first_alone);
    // Lined up, a point of the first is read where the second has it.
    let lined_up = Affine::from_columns([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], shift);
    gpu.compare_planes(Some(layer(lined_up, 0.0)));
    assert_eq!(drawn(&mut gpu), first_alone);
}

/// Shows WP-11.
#[test]
fn the_scan_compared_has_its_own_window_and_colours() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let first = older();
    let first_alone = alone(&mut gpu, &first);
    gpu.compare_with(&first).expect("fits one texture");
    let warm = Colour {
        map: ColourMap::Warm,
        ..Colour::default()
    };
    let narrow = WindowLevel {
        center: 280.0,
        width: 200.0,
    };
    gpu.compare_planes(Some(SecondLayer {
        window: narrow,
        colour: warm,
        ..layer(Affine::identity(), 0.5)
    }));
    let both = drawn(&mut gpu);
    let [cols, _, _] = DIMS;
    let left = |row: u32| ((row * cols + 3) * 4) as usize;
    let right = |row: u32| ((row * cols + 20) * 4) as usize;
    assert_eq!(
        both[left(5)..left(5) + 4],
        first_alone[left(5)..left(5) + 4]
    );
    let coloured = (0..32).any(|row| {
        let at = right(row);
        both[at] != both[at + 1] || both[at + 1] != both[at + 2]
    });
    assert!(coloured, "the right side is in colour");
}

/// Shows WP-09.
#[test]
fn the_scan_compared_is_handed_over_in_pieces_and_draws_the_same() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let (first, second) = (older(), newer());
    let second_alone = alone(&mut gpu, &second);
    gpu.upload_held(&first).expect("uploads");
    let [cols, rows, slices] = DIMS;
    let one_slice = u64::from(cols * rows) * 2;
    let steps = gpu.compare_paced(&second, one_slice);
    assert!(steps >= slices as usize, "a slice a step at most: {steps}");
    gpu.compare_planes(Some(layer(Affine::identity(), 0.0)));
    assert_eq!(drawn(&mut gpu), second_alone);
}
