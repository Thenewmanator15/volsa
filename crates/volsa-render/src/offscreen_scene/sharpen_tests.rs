//! A still, lit view sharpening: its pictures averaged on the device, and the average
//! copied into the picture shown.

use egui_wgpu::wgpu;

use super::shadow_tests::{pixel_at, stage_lit};
use super::tests::at;
use super::*;
use crate::averaged::Averaged;
use crate::camera::NamedView;
use crate::gpu::TARGET;
use crate::light::{Light, Lit, PICTURES};
use crate::scene::Look;
use crate::testing::{SIDE, headless_scene, mean_difference, scene_of, stage};

/// The most the picture after all 48 may differ from the picture after 24, as the mean
/// over its pixels, in grey levels of 255: a person cannot see the second half arrive.
/// Three quarters of a level, and sixteen at the worst pixel, for a picture whose lit wall
/// is about grey 228. They were a half and twelve while that wall was about 140, before a
/// lit surface was drawn in one pale tone: the picture is 1.6 times as bright and what its
/// second half changes rose by less than that (0.46 to 0.61 on the whole, 9 to 14 at the
/// worst), so for its brightness it has settled further by the 24th picture, not less.
const SETTLED_WITHIN: f64 = 0.75;

/// The whole stage seen from the front, lit, as it stands after this many pictures.
fn stage_after(gpu: &mut HeadlessScene, pictures: u32) -> Vec<u8> {
    let volume = stage();
    gpu.upload(&volume).expect("uploads");
    let scene = SceneParams {
        light: Light::Lit(Lit {
            picture: pictures - 1,
            rough: false,
        }),
        skip_empty: true,
        ..scene_of(&volume, NamedView::Anterior, Look::Surface)
    };
    gpu.render(&scene, [SIDE, SIDE]).expect("renders")
}

/// The largest difference between two pictures at any pixel.
fn most_apart(one: &[u8], other: &[u8]) -> u8 {
    let pairs = one.iter().zip(other);
    pairs.map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0)
}

/// Shows LT-08.
#[test]
fn the_picture_after_48_differs_little_from_the_picture_after_24() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let (half, whole) = (stage_after(&mut gpu, 24), stage_after(&mut gpu, PICTURES));
    let apart = mean_difference(&half, &whole);
    assert!(apart < SETTLED_WITHIN, "a mean of {apart} grey levels");
    assert!(
        most_apart(&half, &whole) <= 16,
        "{} at the most",
        most_apart(&half, &whole)
    );
    // And it has changed a good deal since the first picture: there was something to sharpen.
    let first = stage_after(&mut gpu, 1);
    let since_first = mean_difference(&first, &whole);
    assert!(since_first > 4.0 * apart, "{since_first} since the first");
}

/// Shows LT-08.
#[test]
fn one_picture_is_speckled_and_the_average_is_smooth() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let range = |rgba: &[u8]| {
        let mut greys = Vec::new();
        for up in -20..=20 {
            for across in 4..=24 {
                greys.push(at(rgba, pixel_at(f64::from(across), f64::from(up))));
            }
        }
        let (least, most) = (greys.iter().min(), greys.iter().max());
        most.expect("pixels") - least.expect("pixels")
    };
    // The open wall with nothing before it: the same grey all over once it has sharpened.
    let first = {
        let volume = crate::testing::stage_with(false, false);
        gpu.upload(&volume).expect("uploads");
        let scene = SceneParams {
            light: Light::FIRST,
            ..scene_of(&volume, NamedView::Anterior, Look::Surface)
        };
        gpu.render(&scene, [SIDE, SIDE]).expect("renders")
    };
    let sharpened = stage_lit(&mut gpu, false, false);
    assert!(range(&first) > 5, "one picture: {}", range(&first));
    assert!(range(&sharpened) <= 3, "the average: {}", range(&sharpened));
}

/// Shows LT-04.
#[test]
fn a_shadow_has_a_soft_edge_once_it_has_sharpened() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let with = stage_lit(&mut gpu, true, false);
    let without = stage_lit(&mut gpu, false, false);
    // Every pixel of the wall by how much of its own grey is left: in the shadow little, in
    // the open all of it, and at the shadow's edge something between, over several pixels.
    let (mut dark, mut partly) = (0, 0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (lit, bare) = (at(&with, (x, y)), at(&without, (x, y)));
            if bare < 100 || lit > bare {
                continue;
            }
            let left = f64::from(lit) / f64::from(bare);
            dark += u32::from(left < 0.55);
            partly += u32::from((0.62..0.93).contains(&left));
        }
    }
    assert!(dark > 100, "the shadow's middle: {dark} pixels");
    assert!(
        partly * 4 > dark,
        "its edge: {partly} pixels to {dark} in the middle"
    );
}

/// Shows LT-08.
#[test]
fn drawn_straight_into_a_pass_the_volume_is_in_even_light_whatever_the_scene_says() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let volume = stage();
    gpu.upload(&volume).expect("uploads");
    let even = scene_of(&volume, NamedView::Anterior, Look::Surface);
    let lit = SceneParams {
        light: Light::FIRST,
        ..even.clone()
    };
    // Only the average draws a lit picture: a caller that draws into a pass of its own
    // gets the picture every look has always had.
    let viewport = [SIDE as f32; 2];
    gpu.pipeline.set_params(&gpu.gpu.queue, &lit, viewport);
    let straight = gpu
        .gpu
        .picture([SIDE, SIDE], |pass| gpu.pipeline.draw(pass))
        .expect("renders");
    let in_even = gpu.render(&even, [SIDE, SIDE]).expect("renders");
    assert_eq!(straight, in_even);
    let averaged = gpu.render(&lit, [SIDE, SIDE]).expect("renders");
    assert!(
        mean_difference(&averaged, &in_even) > 2.0,
        "which a lit one is not"
    );
}

/// Shows LT-09.
#[test]
fn the_average_takes_eight_bytes_a_pixel_and_nothing_until_a_lit_picture_is_drawn() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let volume = stage();
    gpu.upload(&volume).expect("uploads");
    let (device, queue) = (&gpu.gpu.device, &gpu.gpu.queue);
    let mut averaged = Averaged::new(TARGET);
    assert_eq!(averaged.bytes(), 0);
    let add = |averaged: &mut Averaged, picture, size| {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        averaged.add(device, &mut encoder, &gpu.pipeline, picture, size);
        queue.submit([encoder.finish()]);
    };
    for picture in 0..PICTURES {
        add(&mut averaged, picture, [320, 200]);
        assert_eq!(averaged.bytes(), 320 * 200 * 8, "picture {picture}");
    }
    // A picture of another size takes the place of the one before, and does not add to it.
    add(&mut averaged, 0, [640, 400]);
    assert_eq!(averaged.bytes(), 640 * 400 * 8);
    averaged.give_up();
    assert_eq!(averaged.bytes(), 0);
}

/// Shows LT-14.
#[test]
fn a_lit_picture_of_no_size_or_too_large_is_refused_as_any_other() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let volume = stage();
    gpu.upload(&volume).expect("uploads");
    let scene = SceneParams {
        light: Light::SHARPENED,
        ..scene_of(&volume, NamedView::Anterior, Look::Surface)
    };
    assert!(matches!(
        gpu.render(&scene, [0, 96]),
        Err(RenderError::EmptyTarget)
    ));
    assert!(matches!(
        gpu.render(&scene, [96, 1 << 20]),
        Err(RenderError::TooLarge { .. })
    ));
}

/// Shows LT-14.
#[test]
fn a_lit_picture_with_nothing_uploaded_is_black() {
    let Some(mut gpu) = headless_scene() else {
        return;
    };
    let scene = SceneParams {
        light: Light::SHARPENED,
        ..scene_of(&stage(), NamedView::Anterior, Look::Surface)
    };
    let rgba = gpu.render(&scene, [SIDE, SIDE]).expect("renders");
    assert!(
        rgba.as_chunks::<4>()
            .0
            .iter()
            .all(|px| *px == [0, 0, 0, 255])
    );
}

/// Shows LT-08.
#[test]
fn a_device_emulated_in_software_draws_the_lit_picture_too() {
    let (Some(mut own), Some(mut software)) = (headless_scene(), crate::testing::software_scene())
    else {
        return;
    };
    // Sixteen pictures are enough to tell: the two devices blend and round a little
    // differently, and no more than that.
    let (on_own, in_software) = (stage_after(&mut own, 16), stage_after(&mut software, 16));
    let apart = mean_difference(&on_own, &in_software);
    assert!(apart < 1.5, "a mean of {apart} grey levels between them");
    assert!(
        crate::testing::brightest(&in_software) > 100,
        "and it is lit"
    );
}
