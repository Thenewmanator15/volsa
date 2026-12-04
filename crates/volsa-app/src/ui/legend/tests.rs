//! The legend of a picture in colour: what it says, where it stands, and that plain grey has
//! none.

use egui::{Color32, Rect, pos2, vec2};
use volsa_render::ColourMap;

use super::*;
use crate::ui::seen;

fn in_map(map: ColourMap, inverted: bool) -> Colour {
    Colour { map, inverted }
}

/// Shows CM-08.
#[test]
fn plain_grey_has_no_legend_and_everything_else_has_one() {
    let wl = WindowLevel::new(40.0, 400.0);
    assert_eq!(legend(Colour::default(), wl, &Unit::Hu), None);
    for map in ColourMap::ALL {
        for inverted in [false, true] {
            let colour = in_map(map, inverted);
            let has = legend(colour, wl, &Unit::Hu).is_some();
            assert_eq!(has, !colour.is_plain_grey(), "{colour:?}");
        }
    }
}

/// Shows CM-08.
#[test]
fn the_ends_are_the_ends_of_the_window_written_as_the_window_is_in_the_scans_unit() {
    let wl = WindowLevel::new(40.0, 400.0);
    let warm = in_map(ColourMap::Warm, false);
    let in_hu = legend(warm, wl, &Unit::Hu).expect("in colour");
    assert_eq!(
        (in_hu.low.as_str(), in_hu.high.as_str()),
        ("-160", "240 HU")
    );
    assert_eq!(in_hu.colour, warm);
    let no_unit = legend(warm, wl, &Unit::None).expect("in colour");
    assert_eq!(
        (no_unit.low.as_str(), no_unit.high.as_str()),
        ("-160", "240")
    );
    // Small values keep the figures that matter, as the window's own numbers do.
    let small = WindowLevel::new(0.0, 1.0);
    let named = legend(warm, small, &Unit::Named("ppb")).expect("in colour");
    assert_eq!(named.low, window_number(-0.5));
    assert_eq!(named.high, format!("{} ppb", window_number(0.5)));
    assert_eq!(named.low, "-0.500");
}

/// Shows CM-08.
#[test]
fn the_legend_names_the_map_and_says_when_it_is_inverted() {
    let wl = WindowLevel::new(0.0, 100.0);
    let said = |map, inverted| {
        let legend = legend(in_map(map, inverted), wl, &Unit::None);
        legend.expect("in colour").says
    };
    assert_eq!(said(ColourMap::Warm, false), "Warm");
    assert_eq!(said(ColourMap::Sea, true), "Sea, inverted");
    assert_eq!(said(ColourMap::Grey, true), "Grey, inverted");
    assert_eq!(said(ColourMap::BlueToRed, false), "Blue to red");
    // Inverting changes what is said, never the numbers: low is still the low end.
    let plain = legend(in_map(ColourMap::Dusk, false), wl, &Unit::None).expect("in colour");
    let inverted = legend(in_map(ColourMap::Dusk, true), wl, &Unit::None).expect("in colour");
    assert_eq!((&plain.low, &plain.high), (&inverted.low, &inverted.high));
}

/// Shows CM-08.
#[test]
fn the_legend_is_written_in_the_pictures_ink_inside_the_corner_it_is_given() {
    let wl = WindowLevel::new(40.0, 400.0);
    let legend = legend(in_map(ColourMap::Dusk, true), wl, &Unit::Hu).expect("in colour");
    let ctx = seen::context(1.0);
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 300.0));
    let corner = pos2(390.0, 280.0);
    let (stand, drawn) = seen::pass(&ctx, [400.0, 300.0], Vec::new(), |ui| {
        legend.draw(&Pen::over(ui, area), corner, None)
    });
    let ink = Color32::from_gray(230);
    for words in ["-160", "240 HU", "Dusk, inverted"] {
        let inks = drawn.inks.iter();
        let written = inks.filter(|(said, colour)| said == words && *colour == ink);
        assert_eq!(written.count(), 1, "{words:?} in ink: {:?}", drawn.inks);
        let places = drawn.words.iter().filter(|(said, _)| said == words);
        for (_, at) in places {
            assert!(stand.expand(2.0).contains_rect(*at), "{words:?} at {at:?}");
        }
    }
    assert!(stand.right() <= corner.x + 2.0 && stand.bottom() <= corner.y + 2.0);
    // In a picture 400 points across the bar is 72 long: 0.18 of the width.
    let length = 400.0 * SHARE;
    assert!(length > SHORTEST && length < LENGTH);
    assert!(stand.width() > length, "the bar is within it: {stand:?}");
    assert!(area.contains_rect(stand));
    // The low end is written left of the high end, with the bar between them.
    let place = |words: &str| {
        let found = drawn.words.iter().rev().find(|(said, _)| said == words);
        found.expect("written").1
    };
    assert!(place("-160").right() + length <= place("240 HU").left());
    assert!(place("Dusk, inverted").bottom() <= place("240 HU").top() + 2.0);
}
