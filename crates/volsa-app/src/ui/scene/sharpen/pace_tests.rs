//! How finely a lit scene is drawn, moving and still, and that a scene that is not lit is
//! paced exactly as it always was.

use std::time::Duration;

use volsa_core::{Point, WindowLevel};
use volsa_render::{Camera, Light, Look, NamedView, SceneParams};

use super::*;
use crate::ui::scene::pace::moving_quality;

fn scene(look: Look, light: Light) -> SceneParams {
    SceneParams {
        camera: Camera::looking(NamedView::Anterior, Point::new(0.0, 0.0, 0.0), 0.5),
        window: WindowLevel::new(200.0, 400.0),
        look,
        cuts: Vec::new(),
        slice: None,
        quality: 1.0,
        skip_empty: true,
        light,
    }
}

const MOVING: Duration = Duration::from_millis(40);
const STILL: Duration = Duration::from_secs(2);

/// The times a device may have taken over a picture in full: none yet, then from quick to
/// slow, in microseconds.
fn times() -> Vec<Option<Duration>> {
    let micros = [
        0, 3_000, 8_000, 8_100, 15_000, 16_000, 16_100, 31_000, 60_000,
    ];
    let timed = micros.into_iter().map(Duration::from_micros).map(Some);
    std::iter::once(None).chain(timed).collect()
}

/// Shows LT-10.
#[test]
fn a_scene_that_is_not_lit_is_paced_as_it_always_was() {
    let unlit = [
        scene(Look::Surface, Light::Even),
        scene(Look::Vr, Light::SHARPENED),
        scene(Look::Mip, Light::SHARPENED),
        scene(Look::Mip, Light::Even),
    ];
    for scene in &unlit {
        for took in times() {
            // Moving: whatever the pacing has always chosen for that time, and never rough.
            let chosen = moving_quality(took);
            assert_eq!(
                paced(scene, MOVING, took),
                (chosen, Some(false)),
                "{took:?}"
            );
            assert_eq!(paced(scene, Duration::ZERO, took), (chosen, Some(false)));
            // Still: in full.
            assert_eq!(paced(scene, STILL, took), (1.0, None), "{took:?}");
        }
    }
}

/// Shows LT-10.
#[test]
fn a_moving_lit_picture_gives_up_fine_shadows_before_it_is_drawn_smaller() {
    let lit = scene(Look::Surface, Light::SHARPENED);
    let moving = |micros| paced(&lit, MOVING, Some(Duration::from_micros(micros)));
    assert_eq!(
        moving(3_000),
        (1.0, Some(false)),
        "a fast device: as at rest"
    );
    assert_eq!(moving(8_000), (1.0, Some(false)), "up to the whole budget");
    assert_eq!(
        moving(8_100),
        (1.0, Some(true)),
        "then rough shadows, in full"
    );
    assert_eq!(moving(9_500), (1.0, Some(true)));
    assert_eq!(moving(12_000), (0.75, Some(true)), "then smaller as well");
    assert_eq!(
        moving(60_000),
        (0.5, Some(true)),
        "and never coarser than a half"
    );
    assert_eq!(
        paced(&lit, MOVING, None),
        (0.5, Some(true)),
        "a device not yet timed draws it at a half, roughly"
    );
    // However long the device takes, a picture is never drawn smaller with its shadows
    // still fine: the shadows give way first.
    for micros in (0..80_000).step_by(250) {
        let (quality, rough) = moving(micros);
        assert!(quality >= 1.0 || rough == Some(true), "{micros}: {quality}");
        assert!(rough.is_some(), "it is moving");
    }
}

/// Shows LT-10.
#[test]
fn a_still_lit_picture_is_drawn_as_finely_as_fits_a_sixtieth_of_a_second() {
    let lit = scene(Look::Surface, Light::SHARPENED);
    let still = |micros| paced(&lit, STILL, Some(Duration::from_micros(micros)));
    assert_eq!(still(6_000), (1.0, None));
    assert_eq!(still(16_000), (1.0, None), "up to the whole of its budget");
    assert_eq!(still(16_100), (0.75, None), "then smaller");
    assert_eq!(still(31_000), (0.75, None));
    assert_eq!(still(40_000), (0.5, None));
    assert_eq!(still(500_000), (0.5, None), "and never smaller than a half");
    assert_eq!(
        paced(&lit, STILL, None),
        (1.0, None),
        "one not yet timed is drawn in full, which times it"
    );
    assert_eq!(STILL_BUDGET, Duration::from_millis(16));
}
