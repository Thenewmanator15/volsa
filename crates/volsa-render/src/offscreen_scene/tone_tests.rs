//! The one pale tone of a lit surface: tissue that is dark in the scan is drawn pale where
//! the light falls on it, and the face of a cut and the slice drawn in the scene keep the
//! scan's own greys.

use volsa_core::{Point, WindowLevel};

use super::lit_tests::{AWAY_FROM_IT, TOWARDS_THE_LIGHT, ball_in};
use super::tests::{IN_THE_SHELL, SHELL, at};
use super::*;
use crate::camera::NamedView;
use crate::light::Light;
use crate::scene::{CutPlane, Look, SlicePlane};
use crate::testing::{SIDE, ball, headless_scene, scene_of};

/// The least grey that counts as pale: more than three quarters of the way to white.
const PALE: u8 = 200;
/// A pixel 2 mm up and to the left of the middle of a fitted picture of the ball: on the
/// core, where it faces the light.
const ON_THE_CORE: (u32, u32) = (44, 44);

/// The ball drawn in even light and lit, sharpened, the scene having been changed by
/// `change`.
fn in_both_lights(
    gpu: &mut HeadlessScene,
    view: NamedView,
    change: impl FnOnce(&mut SceneParams),
) -> [Vec<u8>; 2] {
    let volume = ball();
    gpu.upload(&volume).expect("uploads");
    let mut even = scene_of(&volume, view, Look::Surface);
    change(&mut even);
    let lit = SceneParams {
        light: Light::SHARPENED,
        ..even.clone()
    };
    [&even, &lit].map(|scene| gpu.render(scene, [SIDE, SIDE]).expect("renders"))
}

/// The pixels whose middles are from `from` to `to` pixels from the middle of the picture.
fn ring(from: f64, to: f64) -> impl Iterator<Item = (u32, u32)> {
    let middle = f64::from(SIDE) / 2.0;
    let away =
        move |(x, y): (u32, u32)| (f64::from(x) + 0.5 - middle).hypot(f64::from(y) + 0.5 - middle);
    let pixels = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y)));
    pixels.filter(move |&pixel| (from..=to).contains(&away(pixel)))
}

/// Shows LT-15.
#[test]
fn a_surface_that_is_dark_in_the_scan_is_drawn_pale_where_the_light_falls_on_it() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    // The ball's shell is a quarter of the way up its window: even light draws it dim.
    let even = ball_in(&mut gpu, NamedView::Anterior, Light::Even);
    let lit = ball_in(&mut gpu, NamedView::Anterior, Light::SHARPENED);
    let dim = at(&even, TOWARDS_THE_LIGHT);
    assert!(dim <= SHELL, "in even light, the scan's own grey: {dim}");
    let (towards, away) = (at(&lit, TOWARDS_THE_LIGHT), at(&lit, AWAY_FROM_IT));
    assert!(towards >= PALE, "towards the light it is pale: {towards}");
    // The tone is one, and the light still shows which way the surface faces.
    assert!(
        away.saturating_add(100) < towards,
        "{towards} towards the light, {away} away from it"
    );
}

/// Shows LT-15.
#[test]
fn the_face_of_a_cut_keeps_the_scans_own_greys_in_either_light() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    // A cut 10 mm in front of the middle goes through the shell in the middle of the picture
    // and through the air towards the ball's edge, where the surface behind it is seen.
    let shallow = CutPlane {
        point: Point::new(0.0, -10.0, 0.0),
        normal: [0.0, -1.0, 0.0],
    };
    let [even, lit] = in_both_lights(&mut gpu, NamedView::Anterior, |scene| {
        scene.cuts = vec![shallow];
    });
    let mut compared = 0;
    for pixel in ring(0.0, 18.0) {
        let (in_even, in_lit) = (at(&even, pixel), at(&lit, pixel));
        assert_eq!(in_lit, in_even, "the face at {pixel:?}");
        assert!(
            in_lit.abs_diff(SHELL) <= 3,
            "the shell at {pixel:?}: {in_lit}"
        );
        compared += 1;
    }
    assert!(compared > 900, "the face is in the picture: {compared}");
    // The same shell is pale where it is a surface and not a face.
    let behind = at(&lit, IN_THE_SHELL);
    assert!(behind >= PALE, "the surface behind the cut, lit: {behind}");
}

/// Shows LT-15.
#[test]
fn the_slice_drawn_in_the_scene_keeps_the_scans_own_greys_in_either_light() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    // Through a window three times as wide the shell is too faint to be a surface and the
    // core is one, dark in the scan. Seen from behind, a slice through the middle has only
    // the back of the core in front of it: around the core it shows the shell.
    let sheet = SlicePlane {
        point: Point::new(0.0, 0.0, 0.0),
        normal: [0.0, 1.0, 0.0],
    };
    let [even, lit] = in_both_lights(&mut gpu, NamedView::Posterior, |scene| {
        scene.window = WindowLevel::new(600.0, 1200.0);
        scene.slice = Some(sheet);
    });
    // The shell's value of 100 through a window of 0 to 1200.
    let faint = 21;
    let mut compared = 0;
    for pixel in ring(16.0, 24.0) {
        let (in_even, in_lit) = (at(&even, pixel), at(&lit, pixel));
        assert_eq!(in_lit, in_even, "the slice at {pixel:?}");
        assert!(
            in_lit.abs_diff(faint) <= 1,
            "the shell at {pixel:?}: {in_lit}"
        );
        compared += 1;
    }
    assert!(compared > 900, "the slice is in the picture: {compared}");
    // The core in front of the slice is a surface: pale where the light falls on it.
    let (dim, core) = (at(&even, ON_THE_CORE), at(&lit, ON_THE_CORE));
    assert!(
        dim <= SHELL && core >= PALE,
        "{dim} in even light, {core} lit"
    );
}
