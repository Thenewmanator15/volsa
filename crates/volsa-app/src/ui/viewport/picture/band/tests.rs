//! The band beneath a slice saved in colour: the bar as the map has it, and the values and the
//! map's name read back from the pixels letter by letter.

use volsa_core::WindowLevel;
use volsa_render::{Colour, ColourMap};

use super::super::letters::{WIDE, rows};
use super::*;
use crate::profile::Unit;
use crate::ui::legend::legend;

/// Every character the band's type has a letter for.
const KNOWN: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ -.,_/%+():^=";

/// A picture `wide` by `high`, every pixel the same dull green.
fn green(wide: u32, high: u32) -> Picture {
    let pixels = (wide * high) as usize;
    ([10, 90, 30, 255].repeat(pixels), [wide, high])
}

/// The colour of the pixel at `x`, `y` of a picture.
fn at((rgba, [wide, _]): &Picture, x: usize, y: usize) -> [u8; 3] {
    let start = (y * *wide as usize + x) * 4;
    [rgba[start], rgba[start + 1], rgba[start + 2]]
}

/// What is written in a picture with its top left corner at `left`, `top`: `count` letters,
/// each of their pixels `size` pixels of the picture, read back one by one.
fn read(picture: &Picture, [left, top]: [usize; 2], count: usize, size: usize) -> String {
    let letter = |which: usize| {
        let row = |row: usize| {
            (0..WIDE).fold(0_u8, |bits, col| {
                let x = left + (which * STEP + col) * size;
                let inked = at(picture, x, top + row * size) == INK;
                bits << 1 | u8::from(inked)
            })
        };
        let seen: [u8; HIGH] = std::array::from_fn(row);
        let known = KNOWN.chars().find(|known| rows(*known) == seen);
        known.unwrap_or('?')
    };
    (0..count).map(letter).collect()
}

/// The legend of a made-up window from -160 to 240 HU.
fn a_legend(map: ColourMap, inverted: bool) -> Legend {
    let wl = WindowLevel::new(40.0, 400.0);
    legend(Colour { map, inverted }, wl, &Unit::Hu).expect("in colour")
}

/// Shows CM-09.
#[test]
fn the_band_is_under_the_slice_which_is_left_as_it_was() {
    let slice = green(400, 300);
    let legend = a_legend(ColourMap::Warm, false);
    let saved = under(slice.clone(), &legend);
    assert_eq!(saved.1, [400, 300 + 36], "36 rows of band at this size");
    assert_eq!(height(400), 36);
    assert_eq!(
        saved.0[..slice.0.len()],
        slice.0[..],
        "the slice's own rows"
    );
    assert!(saved.0.chunks(4).all(|pixel| pixel[3] == 255), "opaque");
    // The band itself is black but for its bar and its words.
    assert_eq!(at(&saved, 0, 300), [0, 0, 0]);
    assert_eq!(at(&saved, 399, 335), [0, 0, 0]);
}

/// Shows CM-09.
#[test]
fn the_bar_runs_from_the_low_end_of_the_window_to_the_high_as_the_map_has_it() {
    for map in ColourMap::ALL {
        for inverted in [false, true] {
            let colour = Colour { map, inverted };
            if colour.is_plain_grey() {
                continue;
            }
            let saved = under(green(400, 300), &a_legend(map, inverted));
            // The bar is 392 pixels long, 4 in from either side, 8 high from row 304.
            for x in [0_usize, 1, 97, 196, 300, 391] {
                let share = (x as f32 + 0.5) / 392.0;
                for y in [304, 311] {
                    let found = at(&saved, 4 + x, y);
                    assert_eq!(found, colour.bytes(share), "{colour:?} at {x}, {y}");
                }
            }
            // A line round it, so that its dark end shows on the black of the band.
            for place in [[3, 304], [396, 311], [200, 303], [200, 312]] {
                assert_eq!(at(&saved, place[0], place[1]), INK, "{place:?}");
            }
        }
    }
    // Inverted, the low end of the window is the light end of the map.
    let inverted = under(green(400, 300), &a_legend(ColourMap::Warm, true));
    let (low, high) = (at(&inverted, 5, 306), at(&inverted, 394, 306));
    assert!(low[0] > 240 && high[0] < 15, "{low:?} to {high:?}");
}

/// Shows CM-09.
#[test]
fn the_values_at_the_ends_and_the_maps_name_are_written_in_the_pixels() {
    let legend = a_legend(ColourMap::Sea, true);
    assert_eq!(
        (
            legend.low.as_str(),
            legend.high.as_str(),
            legend.says.as_str()
        ),
        ("-160", "240 HU", "Sea, inverted")
    );
    let saved = under(green(400, 300), &legend);
    // Under the bar: the low end at the left, the high end against the right.
    let values = 300 + 4 + 8 + 3;
    assert_eq!(read(&saved, [4, values], 4, 1), "-160");
    let high_left = 400 - 4 - width("240 HU", 1);
    assert_eq!(read(&saved, [high_left, values], 6, 1), "240 HU");
    // And beneath them what the map is, in the capitals the band's type has.
    assert_eq!(read(&saved, [4, values + 7 + 3], 13, 1), "SEA, INVERTED");
}

/// Shows CM-09.
#[test]
fn a_slice_too_narrow_for_the_words_is_widened_and_the_words_are_whole() {
    let slice = green(20, 10);
    let legend = a_legend(ColourMap::Dusk, true);
    let saved = under(slice, &legend);
    let needed = 2 * 4 + width("Dusk, inverted", 1);
    assert_eq!(saved.1, [to_count(needed), 10 + 36]);
    assert_eq!(at(&saved, 19, 9), [10, 90, 30], "the slice, at the left");
    assert_eq!(at(&saved, 20, 9), [0, 0, 0], "black beside it");
    let values = 10 + 4 + 8 + 3;
    assert_eq!(read(&saved, [4, values], 4, 1), "-160");
    let high_left = needed - 4 - width("240 HU", 1);
    assert_eq!(read(&saved, [high_left, values], 6, 1), "240 HU");
    assert_eq!(read(&saved, [4, values + 10], 14, 1), "DUSK, INVERTED");
}

/// Shows CM-09.
#[test]
fn a_larger_slice_has_larger_letters() {
    assert_eq!((size_for(64), size_for(512), size_for(1024)), (1, 1, 3));
    assert_eq!(size_for(100_000), LARGEST);
    let saved = under(green(1024, 64), &a_legend(ColourMap::Warm, false));
    assert_eq!(saved.1, [1024, 64 + 36 * 3]);
    let values = 64 + (4 + 8 + 3) * 3;
    assert_eq!(read(&saved, [12, values], 4, 3), "-160");
    assert_eq!(read(&saved, [12, values + 30], 4, 3), "WARM");
}
