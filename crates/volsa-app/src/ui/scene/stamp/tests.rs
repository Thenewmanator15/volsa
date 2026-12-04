//! A saved picture of a lit scene says in its corner that it is lit.

use volsa_core::{Point, WindowLevel};
use volsa_render::{Camera, Look, NamedView};

use super::*;

/// A context that has drawn a frame, and so has its letters.
fn a_context() -> egui::Context {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
    output.textures_delta.clear();
    ctx
}

fn scene(light: Light) -> SceneParams {
    SceneParams {
        camera: Camera::looking(NamedView::Anterior, Point::new(0.0, 0.0, 0.0), 0.5),
        window: WindowLevel::new(200.0, 400.0),
        look: Look::Surface,
        cuts: Vec::new(),
        slice: None,
        quality: 1.0,
        skip_empty: true,
        light,
    }
}

/// A picture of one grey all over.
fn grey(level: u8, [wide, high]: [u32; 2]) -> Vec<u8> {
    [level, level, level, 255].repeat((wide * high) as usize)
}

/// The rows and columns of a picture that hold a pixel unlike `level`, as their first and
/// one past their last: where something was written.
fn written(rgba: &[u8], level: u8, [wide, _]: [u32; 2]) -> Option<([usize; 2], [usize; 2])> {
    let pixels = rgba.as_chunks::<4>().0.iter().enumerate();
    let changed: Vec<(usize, usize)> = pixels
        .filter(|(_, pixel)| pixel[..3] != [level; 3])
        .map(|(at, _)| (at % wide as usize, at / wide as usize))
        .collect();
    let across = changed.iter().map(|(x, _)| *x);
    let down = changed.iter().map(|(_, y)| *y);
    let ends =
        |of: &dyn Fn() -> Box<dyn Iterator<Item = usize>>| Some([of().min()?, of().max()? + 1]);
    let across = ends(&|| Box::new(across.clone()))?;
    Some((across, ends(&|| Box::new(down.clone()))?))
}

/// Shows LT-13.
#[test]
fn a_lit_picture_says_so_in_its_top_left_corner_and_an_even_one_is_left_as_drawn() {
    let ctx = a_context();
    let size = [480, 200];
    let even = noted(&ctx, &scene(Light::Even), grey(90, size), size);
    assert_eq!(even, grey(90, size), "nothing is written into it");
    let lit = noted(&ctx, &scene(Light::SHARPENED), grey(90, size), size);
    let ([left, right], [top, bottom]) = written(&lit, 90, size).expect("words");
    assert!(
        left >= 8 && top >= 8,
        "inset from the corner: {left}, {top}"
    );
    assert!(bottom < 26, "one line of small type: down to {bottom}");
    assert!(right > 200 && right < 470, "a sentence wide: to {right}");
    // Bright words with a dark copy behind, to be read over anything.
    let greys = |of: &[u8]| -> Vec<u8> { of.as_chunks::<4>().0.iter().map(|px| px[0]).collect() };
    assert!(greys(&lit).contains(&230), "the words themselves");
    assert!(
        greys(&lit).iter().any(|grey| *grey < 30),
        "and their shadow"
    );
    assert!(lit.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
}

/// Shows LT-13.
#[test]
fn the_words_can_be_read_over_a_white_picture_too() {
    let ctx = a_context();
    let size = [480, 200];
    let lit = noted(&ctx, &scene(Light::SHARPENED), grey(255, size), size);
    let dark = lit.as_chunks::<4>().0.iter().filter(|px| px[0] < 60);
    assert!(dark.count() > 100, "their dark copy shows");
}

/// Shows LT-13.
#[test]
fn in_a_narrow_picture_the_words_are_broken_into_lines_and_nothing_falls_outside() {
    let ctx = a_context();
    for size in [[120, 160], [24, 24], [1, 1]] {
        let lit = noted(&ctx, &scene(Light::SHARPENED), grey(90, size), size);
        assert_eq!(lit.len(), grey(90, size).len());
        if size == [120, 160] {
            let (_, [_, bottom]) = written(&lit, 90, size).expect("words");
            assert!(bottom > 30, "more than one line: down to {bottom}");
        }
    }
}

/// Shows LT-13.
#[test]
fn the_words_are_whole_in_the_smallest_picture_the_scene_is_laid_out_at() {
    // In the smallest window, 640 by 480 pixels with the interface at twice its size, the
    // pictures keep 200 points across and have 136 down. The scene as one of four, beside
    // the planes, has 98 by 66 of them: 196 by 132 pixels, with letters twice as large.
    let ctx = a_context();
    ctx.set_pixels_per_point(2.0);
    let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
    output.textures_delta.clear();
    let [wide, high] = [196, 132];
    // Written into a picture as wide and far higher, to see how far down the words go.
    let room = [wide, 4 * high];
    let lit = noted(&ctx, &scene(Light::SHARPENED), grey(90, room), room);
    let ([_, right], [_, bottom]) = written(&lit, 90, room).expect("words");
    assert!(
        right <= wide as usize,
        "no line runs past the edge: {right}"
    );
    assert!(
        bottom <= high as usize,
        "the last line ends {bottom} pixels down, in a picture of {high}"
    );
}
