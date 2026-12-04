//! The Surface look lit from the side: which side is bright, and that nothing is black.

use super::tests::at;
use super::*;
use crate::camera::NamedView;
use crate::light::Light;
use crate::scene::Look;
use crate::testing::{SIDE, ball, headless_scene, scene_of};

/// Pixels 12 mm up and to the left of the middle of a fitted picture of the ball, and as
/// far down and to the right: both on the shell, the first facing the light.
pub(super) const TOWARDS_THE_LIGHT: (u32, u32) = (30, 30);
pub(super) const AWAY_FROM_IT: (u32, u32) = (66, 66);

/// The ball seen from one side in the Surface look, in the light given.
pub(super) fn ball_in(gpu: &mut HeadlessScene, view: NamedView, light: Light) -> Vec<u8> {
    let volume = ball();
    gpu.upload(&volume).expect("uploads");
    let scene = SceneParams {
        light,
        ..scene_of(&volume, view, Look::Surface)
    };
    gpu.render(&scene, [SIDE, SIDE]).expect("renders")
}

/// Shows LT-03.
#[test]
fn the_side_towards_the_light_is_brighter_than_the_side_away() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    // The light is fixed to the camera, so it is so from every side.
    for view in [
        NamedView::Anterior,
        NamedView::Posterior,
        NamedView::Superior,
    ] {
        let lit = ball_in(&mut gpu, view, Light::FIRST);
        let (towards, away) = (at(&lit, TOWARDS_THE_LIGHT), at(&lit, AWAY_FROM_IT));
        assert!(
            towards > away.saturating_add(20),
            "{view:?}: {towards} towards the light, {away} away from it"
        );
        let even = ball_in(&mut gpu, view, Light::Even);
        let (one, other) = (at(&even, TOWARDS_THE_LIGHT), at(&even, AWAY_FROM_IT));
        assert!(
            one.abs_diff(other) <= 8,
            "{view:?}: in even light they are alike, {one} and {other}"
        );
    }
}

/// Shows LT-03.
#[test]
fn nothing_the_side_light_misses_is_black() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let lit = ball_in(&mut gpu, NamedView::Anterior, Light::FIRST);
    let even = ball_in(&mut gpu, NamedView::Anterior, Light::Even);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (lit, even) = (at(&lit, (x, y)), at(&even, (x, y)));
            // Whatever even light shows clearly, the side light shows too, if more darkly
            // in a hollow: never less than a twelfth as bright.
            assert!(
                even < 24 || lit > even / 12,
                "at {x}, {y}: {lit} lit, {even} even"
            );
        }
    }
    assert_eq!(
        lit[..4],
        [0, 0, 0, 255],
        "outside the volume is opaque black"
    );
}

/// Shows LT-02.
#[test]
fn a_point_picked_in_the_3d_view_is_the_same_in_either_light() {
    // Picking reads the scan on the processor, along the line of sight, and no light.
    let volume = crate::testing::stage();
    let viewport = [SIDE as f32; 2];
    let even = scene_of(&volume, NamedView::Anterior, Look::Surface);
    let lit = SceneParams {
        light: Light::SHARPENED,
        ..even.clone()
    };
    let mut picked = 0;
    for y in (2..SIDE).step_by(7) {
        for x in (2..SIDE).step_by(7) {
            let at = [x as f32 + 0.5, y as f32 + 0.5];
            let in_even = crate::pick::pick(&volume, &even, viewport, at);
            assert_eq!(crate::pick::pick(&volume, &lit, viewport, at), in_even);
            picked += usize::from(in_even.is_some());
        }
    }
    assert!(picked > 50, "points on the stage were picked: {picked}");
}
