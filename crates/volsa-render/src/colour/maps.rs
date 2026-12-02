//! The entries of each map, worked out from a few numbers: where its lightness begins and
//! ends, the hues it passes through, and how strong its colours may be. Lightness is a
//! straight line along every even map, so that equal steps of a scan's values look equally
//! large and no step looks like an edge. Nothing is taken from any published table.

use super::oklab::Lch;
use super::{ColourMap, ENTRIES};

/// A map whose lightness rises evenly from its first entry to its last, while its hue turns
/// evenly from one to another.
struct Rising {
    /// The lightness of the first entry and of the last.
    lightness: [f64; 2],
    /// The hue of the first entry and of the last, in degrees. A hue past 360 is the hue 360
    /// less: it says which way round the wheel the map turns.
    hue: [f64; 2],
    /// The most chroma any entry has.
    chroma: f64,
    /// How the hue turns along the map: evenly at 1; above 1 it keeps near its first hue for
    /// longer and turns faster towards the end.
    bend: f64,
}

/// The share of the chroma a screen can show that an entry is given, so that no entry lies
/// on the very edge of what the screen shows.
const SHARE: f64 = 0.9;

/// Black, through red and yellow, to white.
const WARM: Rising = Rising {
    lightness: [0.0, 1.0],
    hue: [25.0, 105.0],
    chroma: 0.4,
    bend: 2.0,
};

/// A dark violet, through pink and orange, to a pale yellow.
const DUSK: Rising = Rising {
    lightness: [0.12, 0.98],
    hue: [285.0, 460.0],
    chroma: 0.2,
    bend: 1.0,
};

/// A dark purple, through blue and green, to a light yellow.
const SEA: Rising = Rising {
    lightness: [0.2, 0.95],
    hue: [300.0, 110.0],
    chroma: 0.14,
    bend: 1.0,
};

/// The lightness of the two ends of the two-ended map, and of its middle.
const ENDS: f64 = 0.42;
const MIDDLE: f64 = 0.94;
/// The hue of its lower half, a blue, and of its upper half, a red.
const BLUE: f64 = 255.0;
const RED: f64 = 28.0;
/// The most chroma its ends have.
const END_CHROMA: f64 = 0.2;

/// How far along a map entry `at` lies, from 0 at the first to 1 at the last.
fn along(at: usize) -> f64 {
    at as f64 / (ENTRIES - 1) as f64
}

impl Rising {
    /// Entry `at` of the map.
    fn entry(&self, at: usize) -> [f32; 3] {
        let along = along(at);
        let between = |[first, last]: [f64; 2]| first + (last - first) * along;
        let lightness = between(self.lightness);
        let [first, last] = self.hue;
        let hue = first + (last - first) * along.powf(self.bend);
        let chroma = self.chroma.min(SHARE * Lch::most_chroma(lightness, hue));
        Lch {
            lightness,
            chroma,
            hue,
        }
        .screen()
    }
}

/// Entry `at` of the grey map: the same share of red, green and blue, as a slice has always
/// been drawn.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a share between 0 and 1, kept as the device keeps it"
)]
fn grey(at: usize) -> [f32; 3] {
    [along(at) as f32; 3]
}

/// Entry `at` of the two-ended map: blue below its middle and red above, as light and as far
/// from grey at one distance from the middle as at the same distance on the other side.
fn two_ended(at: usize) -> [f32; 3] {
    let from_middle = (2.0 * along(at) - 1.0).abs();
    let lightness = MIDDLE + (ENDS - MIDDLE) * from_middle;
    // What both hues can show at this lightness, so that the two sides match.
    let both = Lch::most_chroma(lightness, BLUE).min(Lch::most_chroma(lightness, RED));
    let chroma = (END_CHROMA * from_middle).min(SHARE * both);
    let hue = if at < ENTRIES / 2 { BLUE } else { RED };
    Lch {
        lightness,
        chroma,
        hue,
    }
    .screen()
}

/// Every entry of a map, from the one for the dark end of the window to the one for the light.
pub(super) fn entries(map: ColourMap) -> [[f32; 3]; ENTRIES] {
    let entry = |at: usize| match map {
        ColourMap::Grey => grey(at),
        ColourMap::Warm => WARM.entry(at),
        ColourMap::Dusk => DUSK.entry(at),
        ColourMap::Sea => SEA.entry(at),
        ColourMap::BlueToRed => two_ended(at),
    };
    std::array::from_fn(entry)
}
