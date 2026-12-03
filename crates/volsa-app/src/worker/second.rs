//! The volume of the scan compared with the one shown, built on the workers beside the first
//! without giving it up, halved until the graphics card can hold it in one texture beside
//! the scan shown, and kept in the store's second slot.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use volsa_core::{Grid, HeldVolume, SeriesId};
use volsa_dicom::{Index, IndexedSeries};
use volsa_render::{CardRoom, fits_one_texture};
use volsa_volume::halved_held;

use super::held::Built;
use super::volume::{Build, READER_STOPPED};
use super::{Shared, Workers, lock, shielded};
use crate::action::Action;
use crate::compare::CompareAction;

/// What is said when the scan compared cannot be made small enough for the graphics card.
pub(crate) const TOO_LARGE: &str =
    "This scan is too large to be held on this graphics card beside the one shown.";

/// What the workers keep of the scan compared.
#[derive(Default)]
pub(super) struct Kit {
    /// How many scans to compare have been asked for or let go of: a build for an earlier
    /// one stops.
    pub(super) number: AtomicU64,
    /// The most bytes the card has for the scan compared, as the window's ledger says; `None`
    /// where the card does not say.
    room: Mutex<Option<u64>>,
}

impl Workers {
    /// Build the volume of the scan compared, `series` of `index`, on the workers that build
    /// volumes. The scan shown is not given up.
    pub(super) fn build_second(&self, index: Option<&Index>, series: &SeriesId) {
        let listed = index.and_then(|index| index.series.iter().find(|s| s.info.id == *series));
        let Some(listed) = listed.cloned() else {
            return;
        };
        let shared = Arc::clone(&self.shared);
        let build = Build {
            opened: shared.opened.load(Ordering::SeqCst),
            number: shared.second.number.fetch_add(1, Ordering::SeqCst) + 1,
            second: true,
        };
        self.spawn_build(move || {
            let finished = shielded(|| shared.build_second(&listed, &build));
            if !finished && shared.building(&build) {
                let (series, reason) = (listed.info.id.clone(), READER_STOPPED.to_owned());
                shared.report(Action::Compare(CompareAction::Failed { series, reason }));
            }
        });
    }

    /// Let go of the scan compared, and stop any build of it.
    pub(super) fn drop_second(&self) {
        self.shared.second.number.fetch_add(1, Ordering::SeqCst);
        lock(&self.shared.volumes).drop_second();
        self.shared.share_the_budget();
    }

    /// Say how many bytes the card has for the scan compared, as the window's ledger counts
    /// them: a scan compared built from now on is halved to fit.
    pub fn set_room_for_compared(&self, bytes: Option<u64>) {
        *lock(&self.shared.second.room) = bytes;
    }
}

impl Shared {
    /// Build the scan compared, make what the card is to hold of it, and keep both, unless
    /// another scan to compare has been asked for meanwhile.
    fn build_second(&self, listed: &IndexedSeries, build: &Build) {
        let series = listed.info.id.clone();
        let held = match self.build_held(listed, build) {
            Built::Whole(held) => held,
            Built::Failed(_, reason) => {
                if self.building(build) {
                    self.report(Action::Compare(CompareAction::Failed { series, reason }));
                }
                return;
            }
            Built::Overtaken(_) => return,
        };
        let room = *lock(&self.card_room);
        let most = *lock(&self.second.room);
        let Some((for_card, halved)) = second_for_card(&held, &room, most) else {
            let reason = TOO_LARGE.to_owned();
            self.report(Action::Compare(CompareAction::Failed { series, reason }));
            return;
        };
        let copy = (halved > 0).then_some((for_card, halved));
        let mut store = lock(&self.volumes);
        if !self.building(build) {
            return;
        }
        store.put_second(series.clone(), Arc::clone(&held), copy);
        drop(store);
        self.share_the_budget();
        self.keep_within(&held, false);
        self.report(Action::Compare(CompareAction::Ready { series, halved }));
    }
}

/// What the card is to hold of the scan compared: the volume itself, or a copy halved until it
/// fits one texture of a card with `room` and no more than `most` bytes; with how often it was
/// halved. `None` when no copy that small can be made.
pub(super) fn second_for_card(
    held: &Arc<HeldVolume>,
    room: &CardRoom,
    most: Option<u64>,
) -> Option<(Arc<HeldVolume>, u32)> {
    let fits = |volume: &HeldVolume| {
        let dims = volume.dims();
        let bytes = dims.iter().map(|side| u64::from(*side)).product::<u64>() * 2;
        fits_one_texture(dims, room, room.longest_side) && most.is_none_or(|most| bytes <= most)
    };
    let (mut copy, mut halved) = (Arc::clone(held), 0);
    while !fits(&copy) {
        let smaller = halved_held(&copy).filter(|smaller| smaller.dims() != copy.dims())?;
        (copy, halved) = (Arc::new(smaller), halved + 1);
    }
    Some((copy, halved))
}

#[cfg(test)]
mod tests;
