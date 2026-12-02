//! The colours a scan's values can be shown in: grey, as always, and a few maps whose
//! lightness grows evenly from dark to light, so that colour adds no edge the values do not
//! have. A map is a row of [`ENTRIES`] colours, from the one for the dark end of the window to
//! the one for the light end; the rows are worked out here, once, and are what the graphics
//! device is given as its [`ColourTable`](crate::ColourTable), what a picture made on the
//! processor reads, and what the tests hold.

use std::sync::LazyLock;

mod maps;
mod oklab;

/// How many colours a map holds.
pub const ENTRIES: usize = 256;

/// A way of colouring values through the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum ColourMap {
    /// Black to white: how a scan is shown unless the person chooses otherwise.
    #[default]
    Grey,
    /// Black, through red and yellow, to white.
    Warm,
    /// A dark violet, through pink and orange, to a pale yellow.
    Dusk,
    /// A dark purple, through blue and green, to a light yellow.
    Sea,
    /// Blue, through a pale grey in the middle of the window, to red: for values with a
    /// sign, with the window's level on the value that separates them.
    BlueToRed,
}

impl ColourMap {
    /// Every map, in the order of their rows in the table.
    pub const ALL: [Self; 5] = [
        Self::Grey,
        Self::Warm,
        Self::Dusk,
        Self::Sea,
        Self::BlueToRed,
    ];

    /// What the map is called.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grey => "Grey",
            Self::Warm => "Warm",
            Self::Dusk => "Dusk",
            Self::Sea => "Sea",
            Self::BlueToRed => "Blue to red",
        }
    }

    /// The colours the map runs through, from the dark end of the window to the light end.
    pub const fn runs(self) -> &'static str {
        match self {
            Self::Grey => "Black to white",
            Self::Warm => "Black, through red and yellow, to white",
            Self::Dusk => "Dark violet, through pink and orange, to pale yellow",
            Self::Sea => "Dark purple, through blue and green, to light yellow",
            Self::BlueToRed => "Blue below the middle of the window, pale grey at it, red above",
        }
    }

    /// The row of the table that holds the map, counted from 0.
    pub const fn row(self) -> u32 {
        self as u32
    }

    /// Whether the map has two ends and a middle, not a dark end and a light one: its
    /// lightness rises to the middle of the window and falls again.
    pub const fn is_two_ended(self) -> bool {
        matches!(self, Self::BlueToRed)
    }

    /// The map's colours, each red, green and blue from 0 to 1 as a screen is given them.
    pub fn entries(self) -> &'static [[f32; 3]; ENTRIES] {
        static TABLE: LazyLock<[[[f32; 3]; ENTRIES]; ColourMap::ALL.len()]> =
            LazyLock::new(|| ColourMap::ALL.map(maps::entries));
        let [grey, warm, dusk, sea, blue_to_red] = &*TABLE;
        match self {
            Self::Grey => grey,
            Self::Warm => warm,
            Self::Dusk => dusk,
            Self::Sea => sea,
            Self::BlueToRed => blue_to_red,
        }
    }
}

/// How a scan's values are coloured: through which map, and whether the other way round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Colour {
    /// The map.
    pub map: ColourMap,
    /// Whether the map is read backwards: the low end of the window light, the high end dark.
    pub inverted: bool,
}

impl Colour {
    /// Whether this is grey the usual way round, as a scan is first shown.
    pub const fn is_plain_grey(self) -> bool {
        matches!(self.map, ColourMap::Grey) && !self.inverted
    }

    /// The colour of a share of the window, from 0 at its low end to 1 at its high end, as
    /// the shaders work it out: red, green and blue from 0 to 1. A share outside the window
    /// is held to its nearer end, and one that is not a number is the low end.
    pub fn of(self, share: f32) -> [f32; 3] {
        let share = if share.is_nan() {
            0.0
        } else {
            share.clamp(0.0, 1.0)
        };
        let share = if self.inverted { 1.0 - share } else { share };
        if self.map == ColourMap::Grey {
            return [share; 3];
        }
        let at = share * (ENTRIES - 1) as f32;
        let entries = self.map.entries();
        let entry = |at: usize| {
            entries
                .get(at.min(ENTRIES - 1))
                .copied()
                .unwrap_or_default()
        };
        let below = whole(at);
        let ([red, green, blue], [next_red, next_green, next_blue]) =
            (entry(below), entry(below + 1));
        let part = at - below as f32;
        let between = |low: f32, high: f32| low + (high - low) * part;
        [
            between(red, next_red),
            between(green, next_green),
            between(blue, next_blue),
        ]
    }

    /// The colour of a share of the window as three bytes, as a picture file holds it.
    pub fn bytes(self, share: f32) -> [u8; 3] {
        self.of(share).map(byte)
    }

    /// The map's row and whether it is read backwards, as the shaders are told them.
    pub(crate) fn numbers(self) -> [f32; 4] {
        let inverted = if self.inverted { 1.0 } else { 0.0 };
        [self.map.row() as f32, inverted, 0.0, 0.0]
    }
}

/// The whole entries below a place along a map.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held between 0 and the last entry first"
)]
fn whole(at: f32) -> usize {
    at.floor().clamp(0.0, (ENTRIES - 1) as f32) as usize
}

/// A share from 0 to 1 as one of 256 steps.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held between 0 and 255 first"
)]
fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests;
