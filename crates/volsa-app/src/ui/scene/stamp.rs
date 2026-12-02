//! Words written into a picture that is saved to a file. A saved picture of the scene is the
//! scene alone, with one exception: a lit picture says in its corner that it is lit, as it
//! does on the screen, since a shadow in a file could be taken for darker tissue as easily.

use egui::{Color32, vec2};
use volsa_render::{Light, SceneParams};

use super::LIT;
use crate::ui::pen::{INK, INSET};

/// A picture of the scene as it is saved: with the words of a lit picture in its top left
/// corner if `scene` is lit, and otherwise as it was drawn. `rgba` is `size` (width, height)
/// pixels of red, green, blue and alpha, row by row from the top.
pub fn noted(
    ctx: &egui::Context,
    scene: &SceneParams,
    mut rgba: Vec<u8>,
    size: [u32; 2],
) -> Vec<u8> {
    if scene.light != Light::Even {
        write(ctx, LIT, &mut rgba, size);
    }
    rgba
}

/// Write some words into the top left corner of a picture, as they are written over a
/// picture on the screen: in small type, a dark copy just behind so they can be read over
/// anything bright, broken into lines no longer than the picture is wide. What falls
/// outside the picture is left out.
pub fn write(ctx: &egui::Context, text: &str, rgba: &mut [u8], size: [u32; 2]) {
    let per_point = ctx.pixels_per_point();
    let [wide, _] = size.map(|side| side as f32 / per_point);
    let room = (wide - 2.0 * INSET).max(1.0);
    let font = egui::TextStyle::Small.resolve(&ctx.global_style());
    // The letters are taken from the picture the interface keeps of every letter it has
    // drawn, which holds these once they have been laid out.
    let (laid_out, letters) = ctx.fonts_mut(|fonts| {
        let laid_out = fonts.layout(text.to_owned(), font, Color32::WHITE, room);
        (laid_out, fonts.image())
    });
    for (behind, ink) in [(1.0, Color32::BLACK), (0.0, INK)] {
        let corner = vec2(INSET + behind, INSET + behind);
        for row in &laid_out.rows {
            for glyph in &row.row.glyphs {
                let from = glyph.uv_rect;
                let at =
                    (corner + row.pos.to_vec2() + glyph.pos.to_vec2() + from.offset) * per_point;
                let [left, top] = from.min.map(usize::from);
                let [right, bottom] = from.max.map(usize::from);
                for (down, y) in (top..bottom).enumerate() {
                    for (across, x) in (left..right).enumerate() {
                        let covered = letters[(x, y)].a();
                        let pixel = [at.x + across as f32, at.y + down as f32];
                        inked(rgba, size, pixel, ink, covered);
                    }
                }
            }
        }
    }
}

/// Lay `ink` over one pixel of a picture, as strongly as `covered` says, from 0, not at
/// all, to 255, wholly. A pixel outside the picture is left out.
fn inked(rgba: &mut [u8], [wide, high]: [u32; 2], [x, y]: [f32; 2], ink: Color32, covered: u8) {
    let (x, y) = (x.round(), y.round());
    let within = x >= 0.0 && y >= 0.0 && x < wide as f32 && y < high as f32;
    if !within || covered == 0 {
        return;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held within the picture just above"
    )]
    let at = (y as usize * wide as usize + x as usize) * 4;
    let Some(pixel) = rgba.get_mut(at..at + 3) else {
        return;
    };
    let share = u32::from(covered);
    for (part, ink) in pixel.iter_mut().zip([ink.r(), ink.g(), ink.b()]) {
        let mixed = (u32::from(*part) * (255 - share) + u32::from(ink) * share + 127) / 255;
        *part = u8::try_from(mixed).unwrap_or(u8::MAX);
    }
}

#[cfg(test)]
mod tests;
