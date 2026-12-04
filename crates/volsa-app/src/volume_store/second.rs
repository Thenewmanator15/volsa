//! The second slot of the store: the volume of the scan compared with the one shown, kept
//! beside the first without taking its place, and counted as the first is.

use std::sync::Arc;

use volsa_core::{Grid, HeldVolume, SeriesId};

use super::VolumeStore;

/// The scan compared: its volume, and what the graphics card is to hold of it.
#[derive(Debug)]
pub(super) struct Second {
    series: SeriesId,
    volume: Arc<HeldVolume>,
    /// A copy halved to fit one texture and the card's room, with how often it was halved;
    /// `None` when the card holds the volume itself.
    for_card: Option<(Arc<HeldVolume>, u32)>,
}

impl Second {
    /// The bytes of values it holds in memory: the volume and any copy halved for the card.
    pub(super) fn bytes_held(&self) -> usize {
        let copy = self
            .for_card
            .as_ref()
            .map_or(0, |(copy, _)| copy.bytes_held());
        self.volume.bytes_held().saturating_add(copy)
    }
}

impl VolumeStore {
    /// Keep the volume of the scan compared, with what the card is to hold of it, in place of
    /// any scan compared kept before. The scan shown is left as it is.
    pub fn put_second(
        &mut self,
        series: SeriesId,
        volume: Arc<HeldVolume>,
        for_card: Option<(Arc<HeldVolume>, u32)>,
    ) {
        self.second = Some(Second {
            series,
            volume,
            for_card,
        });
    }

    /// Let go of the scan compared; whether one was kept.
    pub fn drop_second(&mut self) -> bool {
        self.second.take().is_some()
    }

    /// The volume of the scan compared, if `series` is the one kept: what reads its values.
    pub fn second(&self, series: &SeriesId) -> Option<Arc<HeldVolume>> {
        let second = self
            .second
            .as_ref()
            .filter(|second| second.series == *series)?;
        Some(Arc::clone(&second.volume))
    }

    /// What the card is to hold of the scan compared, if `series` is the one kept, and how
    /// often it was halved to fit.
    pub fn second_for_card(&self, series: &SeriesId) -> Option<(Arc<HeldVolume>, u32)> {
        let second = self
            .second
            .as_ref()
            .filter(|second| second.series == *series)?;
        Some(
            second
                .for_card
                .clone()
                .unwrap_or_else(|| (Arc::clone(&second.volume), 0)),
        )
    }

    /// The bytes the card holds of the scan compared: two a voxel of what it is given.
    pub(super) fn second_card_bytes(&self) -> usize {
        let Some(second) = &self.second else {
            return 0;
        };
        let given = second
            .for_card
            .as_ref()
            .map_or(&second.volume, |(copy, _)| copy);
        let voxels: usize = given.dims().iter().map(|&side| side as usize).product();
        voxels.saturating_mul(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FINE_SCAN, THICK_SCAN, cube, id};

    /// Shows WP-07.
    #[test]
    fn the_scan_compared_is_kept_beside_the_scan_shown_and_counted_with_it() {
        let mut store = VolumeStore::default();
        let shown = cube(8, 1.0);
        store.put(id(THICK_SCAN), Arc::clone(&shown));
        let alone = (store.bytes_held(), store.card_bytes());
        let compared = cube(8, 2.0);
        let halved = cube(4, 2.0);
        store.put_second(id(FINE_SCAN), compared, Some((halved, 1)));
        assert!(
            store.holds(&id(THICK_SCAN)),
            "the scan shown never gives way"
        );
        assert_eq!(
            store.bytes_held(),
            alone.0 + 8 * 8 * 8 * 4 + 4 * 4 * 4 * 4,
            "the volume and its halved copy"
        );
        assert_eq!(store.card_bytes(), alone.1 + 4 * 4 * 4 * 2);
        let (_, times) = store.second_for_card(&id(FINE_SCAN)).expect("kept");
        assert_eq!(times, 1);
        assert!(
            store.second(&id(THICK_SCAN)).is_none(),
            "it is another series'"
        );
        assert!(store.drop_second());
        assert_eq!((store.bytes_held(), store.card_bytes()), alone, "freed");
        store.put_second(id(FINE_SCAN), cube(8, 2.0), None);
        store.clear();
        assert!(
            store.second(&id(FINE_SCAN)).is_none(),
            "another export lets it go"
        );
    }
}
