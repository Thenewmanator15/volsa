//! Hollows in the lit Surface look: the floor of a pit is darker than open surface of the
//! same value that faces the same way, where the light from the side reaches both.

use super::shadow_tests::{in_picture, pixel_of, stage_lit};
use super::tests::at;
use crate::testing::{PIT_AT, headless_scene};

/// The mean grey of the four by four pixels about a place in the picture: each line of
/// sight starts a different share of a step in, which shows as a fine pattern.
fn about(rgba: &[u8], [across, down]: [f64; 2]) -> f64 {
    let pixels = (0..4).flat_map(|x| (0..4).map(move |y| [f64::from(x), f64::from(y)]));
    let greys = pixels.map(|[x, y]| at(rgba, pixel_of([across - 2.0 + x, down - 2.0 + y])));
    greys.map(f64::from).sum::<f64>() / 16.0
}

/// A place on the floor of the pit, a little to the side of its middle away from the light:
/// the light from the side falls on the floor there, clear of the shadow of the pit's edge,
/// the pit's wall stands all round within reach, and the floor is far enough from the wall
/// to face as the open wall does. And a place on the open wall beside the pit, well clear of
/// it and of the wall's own edges.
fn floor_and_open() -> ([f64; 2], [f64; 2]) {
    let [across, up] = PIT_AT;
    let along = |mm: f64| in_picture(across + mm * 0.707, up - mm * 0.707);
    (along(1.0), in_picture(across + 14.0, up + 6.0))
}

/// Shows LT-05.
#[test]
fn the_floor_of_a_pit_is_darker_than_open_surface_of_the_same_value() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let lit = stage_lit(&mut gpu, false, true);
    let (floor, open) = floor_and_open();
    let (in_the_pit, in_the_open) = (about(&lit, floor), about(&lit, open));
    assert!(
        in_the_pit + 3.0 < in_the_open,
        "{in_the_pit} on the floor of the pit, {in_the_open} on the open wall"
    );
    // Not by a shadow: the light from the side reaches both, so with no wall close by the
    // two would be alike, as they are in a stage with no pit.
    let flat = stage_lit(&mut gpu, false, false);
    let (here, there) = (about(&flat, floor), about(&flat, open));
    assert!((here - there).abs() < 3.0, "{here} and {there} with no pit");
    assert!(
        (in_the_open - there).abs() < 3.0,
        "the open wall is as it was: {in_the_open} and {there}"
    );
}

/// Shows LT-05.
#[test]
fn a_hollow_is_darker_but_not_black() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let lit = stage_lit(&mut gpu, false, true);
    let (floor, _) = floor_and_open();
    assert!(about(&lit, floor) > 40.0, "{}", about(&lit, floor));
}
