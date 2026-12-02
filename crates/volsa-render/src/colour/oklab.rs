//! The colour space the maps are worked out in: Oklab (Björn Ottosson, 2020), in which equal
//! steps of lightness look equally large, and its round form, lightness, chroma and hue. A
//! colour goes from there to the red, green and blue a screen is given through the space's own
//! two matrices and the sRGB curve.

/// A colour as lightness, from 0 at black to 1 at white, how far from grey it is (chroma), and
/// its hue in degrees round the colour wheel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lch {
    /// From 0 at black to 1 at white.
    pub(super) lightness: f64,
    /// How far from grey: 0 is a grey.
    pub(super) chroma: f64,
    /// In degrees: about 30 is red, 110 yellow, 145 green, 195 blue-green, 265 blue, 330 pink.
    pub(super) hue: f64,
}

/// How far outside a screen's range a part of a colour may fall and still be shown as it is:
/// what is left over when the sums are done, and far less than a screen can tell.
const SLACK: f64 = 1.0e-12;
/// The most chroma looked for: more than any colour a screen shows has.
const MOST_CHROMA: f64 = 0.5;
/// How many times the search for the most chroma halves its span: to a part in a million.
const HALVINGS: u32 = 24;

impl Lch {
    /// The colour as linear red, green and blue: light added up, not yet bent to the curve a
    /// screen is given. A part below 0 or above 1 is a colour no screen shows.
    fn linear(self) -> [f64; 3] {
        let turn = self.hue.to_radians();
        let (a, b) = (self.chroma * turn.cos(), self.chroma * turn.sin());
        let long = self.lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
        let middle = self.lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
        let short = self.lightness - 0.089_484_177_5 * a - 1.291_485_548_0 * b;
        let (long, middle, short) = (long.powi(3), middle.powi(3), short.powi(3));
        [
            4.076_741_662_1 * long - 3.307_711_591_3 * middle + 0.230_969_929_2 * short,
            -1.268_438_004_6 * long + 2.609_757_401_1 * middle - 0.341_319_396_5 * short,
            -0.004_196_086_3 * long - 0.703_418_614_7 * middle + 1.707_614_701_0 * short,
        ]
    }

    /// Whether a screen can show the colour.
    fn shown(self) -> bool {
        let within = |part: f64| (-SLACK..=1.0 + SLACK).contains(&part);
        self.linear().into_iter().all(within)
    }

    /// The most chroma a screen can show at this lightness and hue, found by halving.
    pub(super) fn most_chroma(lightness: f64, hue: f64) -> f64 {
        let (mut shown, mut not) = (0.0, MOST_CHROMA);
        for _ in 0..HALVINGS {
            let chroma = f64::midpoint(shown, not);
            let tried = Self {
                lightness,
                chroma,
                hue,
            };
            if tried.shown() {
                shown = chroma;
            } else {
                not = chroma;
            }
        }
        shown
    }

    /// The colour as the red, green and blue a screen is given, each from 0 to 1 on the sRGB
    /// curve. A part a hair outside the range is held to it.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a share between 0 and 1, kept as the device keeps it"
    )]
    pub(super) fn screen(self) -> [f32; 3] {
        self.linear()
            .map(|part| curved(part.clamp(0.0, 1.0)) as f32)
    }

    /// The colour a screen shows for red, green and blue given on the sRGB curve.
    #[cfg(test)]
    pub(super) fn of_screen(screen: [f32; 3]) -> Self {
        let [red, green, blue] = screen.map(|part| straight(f64::from(part)));
        let long = 0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue;
        let middle = 0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue;
        let short = 0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue;
        let (long, middle, short) = (long.cbrt(), middle.cbrt(), short.cbrt());
        let a = 1.977_998_495_1 * long - 2.428_592_205_0 * middle + 0.450_593_709_9 * short;
        let b = 0.025_904_037_1 * long + 0.782_771_766_2 * middle - 0.808_675_766_0 * short;
        Self {
            lightness: 0.210_454_255_3 * long + 0.793_617_785_0 * middle - 0.004_072_046_8 * short,
            chroma: a.hypot(b),
            hue: b.atan2(a).to_degrees().rem_euclid(360.0),
        }
    }
}

/// A share of light on the sRGB curve, as a screen is given it.
fn curved(light: f64) -> f64 {
    if light <= 0.003_130_8 {
        12.92 * light
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}

/// A part given on the sRGB curve as the share of light it stands for.
#[cfg(test)]
fn straight(given: f64) -> f64 {
    if given <= 0.040_45 {
        given / 12.92
    } else {
        ((given + 0.055) / 1.055).powf(2.4)
    }
}
