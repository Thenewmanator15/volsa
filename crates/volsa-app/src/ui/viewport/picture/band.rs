//! The band beneath a slice saved in colour: the map's bar from the low end of the window to
//! the high, the values at its two ends as the window's own numbers, and the map's name, with
//! "inverted" when it is. It is part of the picture's pixels, so wherever the picture goes
//! its colours can be read back as values, and it is never taken for the scan's own greys.
//! A slice saved in plain grey has no band: its file is its pixels alone, as before.

use super::Picture;
use super::letters::{HIGH, STEP, inked, width};
use crate::ui::legend::Legend;

/// The grey the band's words and the line round its bar are written in.
const INK: [u8; 3] = [230; 3];
/// A picture this many pixels wide has letters at their own size; one twice as wide has them
/// twice as large, and so on up to [`LARGEST`].
const WIDTH_PER_SIZE: usize = 320;
const LARGEST: usize = 4;
/// In letter pixels: the margin round the band, how thick its bar is, and the room between
/// its rows.
const MARGIN: usize = 4;
const BAR: usize = 8;
const BETWEEN: usize = 3;

/// A picture being put together: its pixels, four bytes each, and its width and height.
struct Canvas {
    rgba: Vec<u8>,
    wide: usize,
    high: usize,
}

impl Canvas {
    /// A black, opaque picture.
    fn black(wide: usize, high: usize) -> Self {
        let rgba = [0, 0, 0, u8::MAX].repeat(wide * high);
        Self { rgba, wide, high }
    }

    /// Give the pixel at `x`, `y` a colour. A place outside the picture is passed over.
    fn set(&mut self, [x, y]: [usize; 2], colour: [u8; 3]) {
        if x >= self.wide || y >= self.high {
            return;
        }
        let start = (y * self.wide + x) * 4;
        if let Some(pixel) = self.rgba.get_mut(start..start + 3) {
            pixel.copy_from_slice(&colour);
        }
    }

    /// Write `text` with its top left corner at `at`, each letter pixel `size` pixels.
    fn write(&mut self, [left, top]: [usize; 2], text: &str, size: usize) {
        for [x, y] in inked(text, size) {
            self.set([left + x, top + y], INK);
        }
    }
}

/// How large the band's letters are for a picture `wide` pixels across.
fn size_for(wide: usize) -> usize {
    (wide / WIDTH_PER_SIZE).clamp(1, LARGEST)
}

/// How many rows the band adds beneath a picture `wide` pixels across.
pub(super) fn height(wide: usize) -> usize {
    (2 * MARGIN + BAR + 2 * BETWEEN + 2 * HIGH) * size_for(wide)
}

/// `picture` with the legend of its colours beneath it: the bar across the band with a line
/// round it, under its left end the value at the low end of the window and under its right
/// end the value at the high end, and beneath them what the map is. A picture too narrow for
/// the words is widened with black at its right, never the words cut.
pub(super) fn under((rgba, [wide, high]): Picture, legend: &Legend) -> Picture {
    let (slice_wide, slice_high) = (to_index(wide), to_index(high));
    let size = size_for(slice_wide);
    let (margin, between) = (MARGIN * size, BETWEEN * size);
    let ends = width(&legend.low, size) + 2 * STEP * size + width(&legend.high, size);
    let needed = 2 * margin + ends.max(width(&legend.says, size));
    let wide = slice_wide.max(needed);
    let mut canvas = Canvas::black(wide, slice_high + height(slice_wide));
    for (row, pixels) in rgba.chunks_exact(slice_wide.max(1) * 4).enumerate() {
        let start = row * wide * 4;
        if let Some(place) = canvas.rgba.get_mut(start..start + pixels.len()) {
            place.copy_from_slice(pixels);
        }
    }
    let (left, right) = (margin, wide - margin);
    let top = slice_high + margin;
    let bottom = top + BAR * size;
    for x in left..right {
        let share = (x - left) as f32 + 0.5;
        let colour = legend.colour.bytes(share / (right - left) as f32);
        for y in top..bottom {
            canvas.set([x, y], colour);
        }
    }
    // A line round the bar, so that its dark end shows on the black of the band.
    for x in left.saturating_sub(1)..=right {
        canvas.set([x, top - 1], INK);
        canvas.set([x, bottom], INK);
    }
    for y in top..bottom {
        canvas.set([left - 1, y], INK);
        canvas.set([right, y], INK);
    }
    let values = bottom + between;
    canvas.write([left, values], &legend.low, size);
    let high_left = right - width(&legend.high, size);
    canvas.write([high_left, values], &legend.high, size);
    canvas.write([left, values + HIGH * size + between], &legend.says, size);
    (canvas.rgba, [to_count(canvas.wide), to_count(canvas.high)])
}

/// A count of pixels as an index.
fn to_index(count: u32) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// An index as a count of pixels.
fn to_count(index: usize) -> u32 {
    u32::try_from(index).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
