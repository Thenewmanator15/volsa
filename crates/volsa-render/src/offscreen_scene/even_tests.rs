//! Even light is the Surface look as it was before there was a choice of light, to the
//! pixel: the shader as it stood then is kept beside this file and drawn with on the same
//! device, from the same numbers.

use volsa_core::{Point, Volume};

use super::*;
use crate::camera::NamedView;
use crate::gpu::TARGET;
use crate::light::Light;
use crate::scene::{CutPlane, Look, SlicePlane};
use crate::testing::{SIDE, ball, headless_scene, scene_of, software_scene, stage};

/// The pictures compared: each a name, the volume drawn and what it is drawn from. Between
/// them they take every path through the Surface look: each side, a turned view, coarse
/// steps, empty blocks stepped over, a cut, the slice drawn in the scene, and the other two
/// looks of the scan, which the light leaves alone.
pub(super) fn pictures() -> Vec<(String, Volume, SceneParams)> {
    let mut pictures = Vec::new();
    let sides = [
        NamedView::Anterior,
        NamedView::Posterior,
        NamedView::Left,
        NamedView::Right,
        NamedView::Superior,
        NamedView::Inferior,
    ];
    for (volume, name) in [(ball(), "ball"), (stage(), "stage")] {
        for side in sides {
            let scene = scene_of(&volume, side, Look::Surface);
            pictures.push((format!("{name} {side:?}"), volume.clone(), scene));
        }
        for (what, scene) in turned(&volume) {
            pictures.push((format!("{name} {what}"), volume.clone(), scene));
        }
    }
    pictures
}

/// A volume seen from the front and turned a little, drawn each way the shader can.
fn turned(volume: &Volume) -> [(&'static str, SceneParams); 7] {
    let turned = scene_of(volume, NamedView::Anterior, Look::Surface);
    let turned = SceneParams {
        camera: turned.camera.orbited([50.0, 25.0]),
        ..turned
    };
    let skipping = SceneParams {
        skip_empty: true,
        ..turned.clone()
    };
    let coarse = SceneParams {
        quality: 0.5,
        ..skipping.clone()
    };
    let cut = SceneParams {
        cuts: vec![CutPlane {
            point: Point::new(2.0, 0.0, 0.0),
            normal: [-0.8, -0.6, 0.0],
        }],
        ..skipping.clone()
    };
    let sliced = SceneParams {
        slice: Some(SlicePlane {
            point: Point::new(0.0, 0.0, -3.0),
            normal: [0.0, 0.0, 1.0],
        }),
        ..turned.clone()
    };
    let see_through = SceneParams {
        look: Look::Vr,
        ..skipping.clone()
    };
    let brightest = SceneParams {
        look: Look::Mip,
        ..skipping.clone()
    };
    [
        ("turned", turned),
        ("skipping", skipping),
        ("coarse", coarse),
        ("cut", cut),
        ("sliced", sliced),
        ("see-through", see_through),
        ("brightest", brightest),
    ]
}

/// The volume shader as it stood before there was a choice of light.
const BEFORE: &str = include_str!("even_tests/surface_before_light.wgsl");

/// A device that draws the volume with that shader, of the kind `like` is.
fn before_light(mut like: HeadlessScene) -> HeadlessScene {
    like.pipeline = VolumePipeline::with_shader(&like.gpu.device, TARGET, BEFORE);
    like
}

/// How many pixels of each picture differ between the shader as it is, in the light given,
/// and the shader as it was: each picture's name with its count, for those that differ.
fn differing(
    now: &mut HeadlessScene,
    before: &mut HeadlessScene,
    light: impl Fn(&SceneParams) -> Light,
) -> Vec<(String, usize)> {
    let mut differing = Vec::new();
    for (name, volume, scene) in pictures() {
        now.upload(&volume).expect("uploads");
        before.upload(&volume).expect("uploads");
        let scene = SceneParams {
            light: light(&scene),
            ..scene
        };
        let drawn = now.render(&scene, [SIDE, SIDE]).expect("renders");
        let as_it_was = before.render(&scene, [SIDE, SIDE]).expect("renders");
        let apart = drawn
            .iter()
            .zip(&as_it_was)
            .filter(|(now, was)| now != was)
            .count();
        if apart > 0 || drawn.len() != as_it_was.len() {
            differing.push((name, apart));
        }
    }
    differing
}

/// Shows LT-01.
#[test]
fn even_light_is_the_surface_look_as_it_was_to_the_pixel() {
    let (Some(mut now), Some(before)) = (headless_scene(), headless_scene()) else {
        return;
    };
    let mut before = before_light(before);
    let differing = differing(&mut now, &mut before, |_| Light::Even);
    assert_eq!(differing, [], "pictures that differ, and by how many bytes");
}

/// Shows LT-01.
#[test]
fn even_light_is_the_surface_look_as_it_was_on_a_device_emulated_in_software() {
    let (Some(mut now), Some(before)) = (software_scene(), software_scene()) else {
        return;
    };
    let mut before = before_light(before);
    let differing = differing(&mut now, &mut before, |_| Light::Even);
    assert_eq!(differing, [], "pictures that differ, and by how many bytes");
}

/// Shows LT-02.
#[test]
fn the_see_through_and_brightest_value_looks_are_as_they_were_whatever_the_light() {
    let (Some(mut now), Some(before)) = (headless_scene(), headless_scene()) else {
        return;
    };
    let mut before = before_light(before);
    // Lit where the look is one the light leaves alone, and even in the Surface look.
    let lit_elsewhere = |scene: &SceneParams| match scene.look {
        Look::Vr | Look::Mip => Light::SHARPENED,
        Look::Surface | Look::Parts => Light::Even,
    };
    let differing = differing(&mut now, &mut before, lit_elsewhere);
    assert_eq!(differing, [], "pictures that differ, and by how many bytes");
}

/// Shows LT-01.
#[test]
fn the_function_that_draws_every_picture_but_a_lit_one_is_word_for_word_what_it_was() {
    // From its `@fragment` to the end of the file, the shader as it stood is the function
    // that drew every picture. The shader as it is has the same function, to the letter;
    // what a lit picture needs is in a function of its own, in light.wgsl.
    let function = |shader: &'static str| {
        let from = shader.find("@fragment").expect("a fragment function");
        shader[from..].replace("\r\n", "\n")
    };
    let now = include_str!("../volume.wgsl");
    assert_eq!(function(now), function(BEFORE));
    assert!(function(BEFORE).contains("fn fragment(corner: Corner)"));
    assert_eq!(now.matches("@fragment").count(), 1, "and it has no other");
}
