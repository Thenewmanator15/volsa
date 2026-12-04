//! The light's numbers as the shader is given them.

use volsa_core::{Affine, Point, WindowLevel};

use super::*;
use crate::camera::NamedView;

/// A scene seen from the front in one look and one light.
fn scene(look: Look, light: Light) -> SceneParams {
    SceneParams {
        camera: Camera::looking(NamedView::Anterior, Point::new(0.0, 0.0, 0.0), 1.0),
        window: WindowLevel::new(200.0, 400.0),
        look,
        cuts: Vec::new(),
        slice: None,
        quality: 1.0,
        skip_empty: true,
        light,
    }
}

/// A volume of `dims` voxels, each `mm` along columns, rows and slices.
fn grid(mm: [f64; 3]) -> Affine<Patient, Voxel> {
    let [across, down, between] = mm;
    Affine::from_columns(
        [1.0 / across, 0.0, 0.0],
        [0.0, 1.0 / down, 0.0],
        [0.0, 0.0, 1.0 / between],
        [0.0; 3],
    )
}

fn numbers(look: Look, light: Light) -> LightNumbers {
    light_numbers(&scene(look, light), &grid([1.0; 3]), [400, 400, 400], 1.0)
}

/// Shows LT-03.
#[test]
fn even_light_gives_the_shader_nothing_but_zeros() {
    assert_eq!(numbers(Look::Surface, Light::Even), LightNumbers::default());
    assert_eq!(LightNumbers::default().light, [0.0; 4]);
    assert_eq!(Light::default(), Light::Even);
}

/// Shows LT-02.
#[test]
fn only_a_surface_is_lit() {
    assert_eq!(numbers(Look::Vr, Light::FIRST), LightNumbers::default());
    assert_eq!(numbers(Look::Mip, Light::FIRST), LightNumbers::default());
    assert_eq!(drawn_lit(&scene(Look::Vr, Light::SHARPENED)), None);
    assert_eq!(drawn_lit(&scene(Look::Surface, Light::Even)), None);
    let lit = drawn_lit(&scene(Look::Surface, Light::SHARPENED)).expect("lit");
    assert_eq!((lit.picture, lit.rough), (PICTURES - 1, false));
    // The volume pipeline, asked for the Parts look, draws a surface.
    assert!(drawn_lit(&scene(Look::Parts, Light::FIRST)).is_some());
}

/// Shows LT-03.
#[test]
fn the_light_stands_up_to_the_left_and_towards_the_viewer() {
    let camera = Camera::looking(NamedView::Anterior, Point::new(0.0, 0.0, 0.0), 1.0);
    let [right, down, forward] = camera.axes();
    let (towards, halfway) = directions(&camera);
    assert!(dot(towards, right) < -0.3, "to the left: {towards:?}");
    assert!(dot(towards, down) < -0.3, "up: {towards:?}");
    assert!(
        dot(towards, forward) < -0.3,
        "towards the viewer: {towards:?}"
    );
    let length = |of: [f64; 3]| dot(of, of).sqrt();
    assert!((length(towards) - 1.0).abs() < 1e-12);
    assert!((length(halfway) - 1.0).abs() < 1e-12);
    // Halfway lies between the light and the viewer, as near the one as the other.
    let to_viewer = forward.map(|part| -part);
    assert!((dot(halfway, towards) - dot(halfway, to_viewer)).abs() < 1e-12);
    assert!(dot(halfway, towards) > dot(towards, to_viewer));
}

/// Shows LT-03.
#[test]
fn the_light_turns_with_the_view() {
    let front = Camera::looking(NamedView::Anterior, Point::new(0.0, 0.0, 0.0), 1.0);
    for turned in [
        front,
        front.orbited([70.0, -30.0]),
        front.orbited([400.0, 90.0]),
    ] {
        let [right, down, forward] = turned.axes();
        let (towards, _) = directions(&turned);
        let seen = [
            dot(towards, right),
            dot(towards, down),
            dot(towards, forward),
        ];
        let (first, _) = directions(&front);
        let [right, down, forward] = front.axes();
        let was = [dot(first, right), dot(first, down), dot(first, forward)];
        for (seen, was) in seen.into_iter().zip(was) {
            assert!((seen - was).abs() < 1e-12, "{seen} and {was}");
        }
    }
}

/// Shows LT-04.
#[test]
fn a_lit_picture_says_which_it_is_and_how_far_its_lines_go() {
    let lit = numbers(
        Look::Surface,
        Light::Lit(Lit {
            picture: 7,
            rough: false,
        }),
    );
    assert_eq!(lit.light[3], 1.0, "lit");
    assert_eq!(lit.mirror[3], 7.0, "the eighth picture");
    let [first, growth, steps, disc] = lit.shadow;
    assert_eq!((first, steps, disc), (1.5, 24.0, DISC));
    // 400 voxels of 1 mm each way: 693 mm corner to corner, and the shadow's line goes four
    // tenths of that.
    let reach = f64::from(first) * steps_span(f64::from(growth), 24.0);
    assert!(
        (reach - 0.4 * 300.0_f64.sqrt() * 40.0).abs() < 0.01,
        "{reach}"
    );
    let [first, lines, steps, _] = lit.hollow;
    assert_eq!((lines, steps), (3.0, 3.0));
    let reach = f64::from(first) * steps_span(HOLLOW_GROWTH, 3.0);
    assert!(
        (reach - 0.035 * 300.0_f64.sqrt() * 40.0).abs() < 0.01,
        "{reach}"
    );
}

/// Shows LT-10.
#[test]
fn a_rough_picture_follows_fewer_steps_as_far() {
    let full = numbers(Look::Surface, Light::FIRST);
    let rough = numbers(
        Look::Surface,
        Light::Lit(Lit {
            picture: 0,
            rough: true,
        }),
    );
    assert_eq!(
        (rough.shadow[2], rough.hollow[1], rough.hollow[2]),
        (10.0, 2.0, 3.0)
    );
    let reach = |shadow: [f32; 4]| {
        f64::from(shadow[0]) * steps_span(f64::from(shadow[1]), f64::from(shadow[2]))
    };
    assert!((reach(full.shadow) - reach(rough.shadow)).abs() < 0.01);
    assert!(rough.shadow[1] > full.shadow[1], "in longer steps");
}

#[test]
fn steps_are_never_shorter_than_even_ones_nor_grow_past_doubling() {
    assert_eq!(growth(1.0, 10.0, 32.0), 1.0, "even steps already reach");
    assert_eq!(growth(1.0, f64::NAN, 32.0), 1.0);
    assert_eq!(growth(0.0, 10.0, 32.0), 1.0);
    let most = growth(1.0e-6, 1.0e9, 4.0);
    assert!((most - 2.0).abs() < 1e-9, "{most}");
    assert_eq!(steps_span(1.0, 5.0), 5.0);
    assert_eq!(steps_span(2.0, 3.0), 7.0);
}

#[test]
fn a_volume_of_thick_slices_is_measured_as_it_lies() {
    // 100 x 100 voxels of 1 mm in 20 slices 5 mm apart: 100 mm each way.
    let diagonal = diagonal_mm(&grid([1.0, 1.0, 5.0]), [100, 100, 20]);
    assert!((diagonal - 30_000.0_f64.sqrt()).abs() < 1e-9, "{diagonal}");
    let flat = Affine::from_columns([0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
    assert_eq!(diagonal_mm(&flat, [10, 10, 10]), 0.0);
}

/// Shows LT-05.
#[test]
fn in_a_small_volume_the_lines_that_look_for_hollows_still_go_some_voxels() {
    let small = light_numbers(
        &scene(Look::Surface, Light::FIRST),
        &grid([1.0; 3]),
        [64, 64, 64],
        1.0,
    );
    let reach = f64::from(small.hollow[0]) * steps_span(HOLLOW_GROWTH, 3.0);
    assert!((reach - 8.0).abs() < 1e-4, "{reach}");
}
