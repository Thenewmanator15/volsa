//! Shadows in the lit Surface look: a ball held before a wall darkens the wall behind it,
//! as the light goes, and nothing else; and a surface does not shade itself.

use volsa_core::Point;

use super::tests::at;
use super::*;
use crate::camera::NamedView;
use crate::light::{Light, directions};
use crate::scene::{CutPlane, Look};
use crate::testing::{
    BALL_AT, BALL_RADIUS, SIDE, STAGE_SIDE, WALL_FRONT, headless_scene, scene_of, stage_with,
};

/// How many pixels a millimetre is in a fitted picture of the stage.
const PX_A_MM: f64 = 0.9 * SIDE as f64 / STAGE_SIDE as f64;

/// The stage seen from the front in the Surface look, lit, with or without its ball and
/// its pit.
pub(super) fn stage_lit(gpu: &mut HeadlessScene, ball: bool, pit: bool) -> Vec<u8> {
    let volume = stage_with(ball, pit);
    gpu.upload(&volume).expect("uploads");
    let scene = SceneParams {
        light: Light::SHARPENED,
        skip_empty: true,
        ..scene_of(&volume, NamedView::Anterior, Look::Surface)
    };
    gpu.render(&scene, [SIDE, SIDE]).expect("renders")
}

/// Where a point of the stage is in a picture of it from the front, in pixels across and
/// down: the patient's left is on the right and the head at the top.
pub(super) fn in_picture(across_mm: f64, up_mm: f64) -> [f64; 2] {
    let middle = f64::from(SIDE) / 2.0;
    [middle + across_mm * PX_A_MM, middle - up_mm * PX_A_MM]
}

/// The pixel a place in the picture is in.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a place in a picture of 96 pixels a side"
)]
pub(super) fn pixel_of([across, down]: [f64; 2]) -> (u32, u32) {
    (across as u32, down as u32)
}

/// The pixel a point of the stage is in, in a picture of it from the front.
pub(super) fn pixel_at(across_mm: f64, up_mm: f64) -> (u32, u32) {
    pixel_of(in_picture(across_mm, up_mm))
}

/// Where the middle of the ball's shadow falls on the wall, in the picture.
fn shadow_middle() -> [f64; 2] {
    let volume = stage_with(true, false);
    let camera = scene_of(&volume, NamedView::Anterior, Look::Surface).camera;
    let ([x, y, z], _) = directions(&camera);
    // From the ball's middle straight away from the light, as far as the front of the wall.
    let [ball_x, ball_y, ball_z] = BALL_AT;
    let far = (WALL_FRONT - ball_y) / -y;
    in_picture(ball_x - far * x, ball_z - far * z)
}

/// How far a pixel's middle is from a place in the picture, in pixels.
fn apart((x, y): (u32, u32), [across, down]: [f64; 2]) -> f64 {
    (f64::from(x) + 0.5 - across).hypot(f64::from(y) + 0.5 - down)
}

/// Shows LT-04.
#[test]
fn a_ball_held_before_a_wall_darkens_the_wall_behind_it_and_not_elsewhere() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let with = stage_lit(&mut gpu, true, false);
    let without = stage_lit(&mut gpu, false, false);
    let shadow = shadow_middle();
    let [ball_across, _, ball_up] = BALL_AT;
    let ball = in_picture(ball_across, ball_up);
    let radius = BALL_RADIUS * PX_A_MM;
    let (mut darkened, mut compared) = (0, 0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (lit, bare) = (at(&with, (x, y)), at(&without, (x, y)));
            let from_shadow = apart((x, y), shadow);
            if from_shadow < radius * 0.5 {
                // Well inside the shadow, only the even light is left.
                assert!(
                    lit.saturating_add(50) < bare,
                    "at {x}, {y}: {lit} in the shadow, {bare} without the ball"
                );
                darkened += 1;
            } else if from_shadow > radius * 3.0 && apart((x, y), ball) > radius + 2.5 {
                assert!(
                    lit.abs_diff(bare) <= 2,
                    "at {x}, {y}: {lit} with the ball, {bare} without"
                );
                compared += 1;
            }
        }
    }
    assert!(darkened > 40, "the shadow is in the picture: {darkened}");
    assert!(
        compared > 5_000,
        "and most of the picture is not: {compared}"
    );
}

/// Shows LT-04.
#[test]
fn a_surface_does_not_shade_itself() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    // The wall alone: nothing stands between it and the light, so it is as bright all over
    // as it is beside the ball's shadow, with no speckle.
    let wall = stage_lit(&mut gpu, false, false);
    let with = stage_lit(&mut gpu, true, false);
    // Each line of sight starts a different share of a step in, which shows as a fine
    // pattern, so the wall is measured in tiles of 8 mm.
    let tile = |rgba: &[u8], across: i32, up: i32| {
        let greys = (0..8).flat_map(|x| (0..8).map(move |y| (x, y)));
        let greys =
            greys.map(|(x, y)| at(rgba, pixel_at(f64::from(across + x), f64::from(up + y))));
        greys.map(u32::from).sum::<u32>() / 64
    };
    let (mut least, mut most) = (u32::MAX, u32::MIN);
    for up in (-20..20).step_by(8) {
        for across in (-20..20).step_by(8) {
            let grey = tile(&wall, across, up);
            least = least.min(grey);
            most = most.max(grey);
        }
    }
    assert!(most - least <= 3, "the wall is from {least} to {most}");
    let (across, down) = pixel_of(shadow_middle());
    let shadowed = u32::from(at(&with, (across, down)));
    assert!(
        least > shadowed + 50,
        "the wall is {least}, and {shadowed} where the light is stopped"
    );
}

/// Shows LT-04.
#[test]
fn what_a_cut_removes_throws_no_shadow() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let volume = stage_with(true, false);
    gpu.upload(&volume).expect("uploads");
    // Everything in front of the wall is cut away, the ball with it.
    let cut = CutPlane {
        point: Point::new(0.0, WALL_FRONT - 4.0, 0.0),
        normal: [0.0, -1.0, 0.0],
    };
    let scene = SceneParams {
        light: Light::SHARPENED,
        cuts: vec![cut],
        ..scene_of(&volume, NamedView::Anterior, Look::Surface)
    };
    let cut_open = gpu.render(&scene, [SIDE, SIDE]).expect("renders");
    let wall = stage_lit(&mut gpu, false, false);
    let (across, down) = pixel_of(shadow_middle());
    let (found, bare) = (at(&cut_open, (across, down)), at(&wall, (across, down)));
    assert!(found.abs_diff(bare) <= 2, "{found} and {bare}");
}

/// Shows LT-04.
#[test]
fn stepping_over_empty_blocks_leaves_the_shadow_as_it_is() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let volume = stage_with(true, true);
    gpu.upload(&volume).expect("uploads");
    let every_step = SceneParams {
        light: Light::SHARPENED,
        ..scene_of(&volume, NamedView::Anterior, Look::Surface)
    };
    let walked = gpu.render(&every_step, [SIDE, SIDE]).expect("renders");
    let stepped_over = stage_lit(&mut gpu, true, true);
    let apart = crate::testing::mean_difference(&walked, &stepped_over);
    assert!(apart < 0.5, "a mean difference of {apart} grey levels");
}
