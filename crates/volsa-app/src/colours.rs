//! The colours each scan is shown in: grey, until the person chooses a map or inverts it. The
//! choice belongs to the scan, not to a viewport, so that every picture of the scan that
//! draws its values, the slices and the three planes alike, is coloured the same way. A
//! picture stored in colour has no values to colour and no choice to make.

use std::collections::BTreeMap;

use volsa_core::SeriesId;
pub use volsa_render::{Colour, ColourMap};

use crate::state::AppState;

/// What is said in place of the maps for a picture stored in colour, and why its map and
/// Invert cannot be used.
pub const OWN_COLOURS: &str =
    "This picture is stored in its own colours, so no colour map fits it.";

/// What can be asked of a scan's colours. It is carried by
/// [`Action::Colour`](crate::Action::Colour).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColourAction {
    /// Show the scan in a viewport through this map.
    Map {
        /// Which viewport.
        viewport: usize,
        /// Which map.
        map: ColourMap,
    },
    /// Read the map of the scan in a viewport the other way round, or back again.
    Invert {
        /// Which viewport.
        viewport: usize,
    },
}

/// How each scan of the open export is coloured, where that has been chosen, by the person in
/// this run or as it was kept from the last.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Colours {
    chosen: BTreeMap<SeriesId, Colour>,
}

impl Colours {
    /// How a scan is coloured: grey, the usual way round, unless it was chosen otherwise.
    pub fn of(&self, series: &SeriesId) -> Colour {
        self.chosen.get(series).copied().unwrap_or_default()
    }

    /// Whether a scan's colours have been chosen, even if what was chosen is grey.
    pub(crate) fn is_chosen(&self, series: &SeriesId) -> bool {
        self.chosen.contains_key(series)
    }

    /// Colour a scan this way from now on.
    pub(crate) fn set(&mut self, series: SeriesId, colour: Colour) {
        self.chosen.insert(series, colour);
    }
}

impl AppState {
    /// The series a viewport shows, if its values can be coloured: not a picture stored in
    /// colour, and not nothing.
    pub fn coloured_series(&self, viewport: usize) -> Option<&SeriesId> {
        let series = self.viewports.get(viewport)?.series.as_ref()?;
        let in_colour = self.series(series)?.info.colour;
        (!in_colour).then_some(series)
    }

    /// How the scan a viewport shows is coloured. Grey for a viewport that shows nothing, and
    /// for a picture stored in colour, which is drawn in its own.
    pub fn colour_in(&self, viewport: usize) -> Colour {
        let series = self.coloured_series(viewport);
        series.map_or_else(Colour::default, |series| self.colours.of(series))
    }

    /// How the scan the planes are drawn from is coloured: the scene's series, as every
    /// viewport that shows it.
    pub fn colour_of_scene(&self) -> Colour {
        let series = self.scene.series.as_ref();
        series.map_or_else(Colour::default, |series| self.colours.of(series))
    }
}
