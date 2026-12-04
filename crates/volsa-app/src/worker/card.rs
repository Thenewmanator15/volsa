//! A smaller copy of the kept volume for a graphics card that turned down what it was offered:
//! made here, on a worker, never on the window's thread, which draws what the card already
//! holds meanwhile.

use std::sync::{Arc, Mutex, Weak};

use volsa_core::{Grid, HeldVolume, SeriesId};
use volsa_volume::halved_held;

use super::{Shared, Workers, lock};
use crate::action::Action;
use crate::state::{Notice, NoticeKind};

/// The key of the notice about what the graphics card holds of the 3D view.
const CARD: &str = "card";
/// What is said once a smaller copy is there for a card that turned the volume down.
pub(crate) const REDUCED: &str =
    "The graphics device had no room for the whole 3D view, so it is drawn at reduced detail.";
/// What is said when no smaller copy can be made.
pub(crate) const NO_SMALLER: &str =
    "The 3D view cannot be drawn on this computer's graphics device: there is no room for it.";

/// The smaller copy last asked for: of which volume, and what the card had turned down, so
/// that the window asking again each frame starts the work once.
pub(super) type Asked = Mutex<Option<(Weak<HeldVolume>, u32)>>;

impl Workers {
    /// The window's graphics card turned down what it was offered of `volume`, the volume
    /// kept for `series`, halved `refused` times: make a copy halved once more, keep it with
    /// the volume for the window to offer, and say so. Asked again for the same, nothing more
    /// is done.
    pub fn smaller_for_card(&self, series: &SeriesId, volume: &Arc<HeldVolume>, refused: u32) {
        let mut asked = lock(&self.shared.smaller);
        let again = |(of, was): &(Weak<HeldVolume>, u32)| {
            Weak::ptr_eq(of, &Arc::downgrade(volume)) && *was == refused
        };
        if asked.as_ref().is_some_and(again) {
            return;
        }
        *asked = Some((Arc::downgrade(volume), refused));
        drop(asked);
        let (shared, series, volume) =
            (Arc::clone(&self.shared), series.clone(), Arc::clone(volume));
        self.spawn(move || shared.make_smaller(&series, &volume, refused));
    }
}

impl Shared {
    /// Make the copy of `volume` halved once more than the card turned down, starting from
    /// that copy where it is the one kept, and keep it with the volume if the volume is still
    /// the one kept for `series`.
    fn make_smaller(&self, series: &SeriesId, volume: &Arc<HeldVolume>, refused: u32) {
        let made = lock(&self.volumes).for_card(series);
        let from = made.filter(|(_, halved)| *halved == refused);
        let (mut copy, mut halved) = from.unwrap_or_else(|| (Arc::clone(volume), 0));
        while halved <= refused {
            let smaller = halved_held(&copy).filter(|smaller| smaller.dims() != copy.dims());
            let Some(smaller) = smaller else {
                return self.report(Action::Post(notice(NoticeKind::Warning, NO_SMALLER)));
            };
            (copy, halved) = (Arc::new(smaller), halved + 1);
        }
        let mut store = lock(&self.volumes);
        let kept = store.get(series);
        if !kept.is_some_and(|kept| Arc::ptr_eq(&kept, volume)) {
            return;
        }
        store.put_for_card(series, (copy, halved));
        drop(store);
        self.share_the_budget();
        // Said so that the person knows, and so that the window draws again and offers it.
        self.report(Action::Post(notice(NoticeKind::Info, REDUCED)));
    }
}

fn notice(kind: NoticeKind, text: &str) -> Notice {
    Notice {
        kind,
        text: text.to_owned(),
        details: Vec::new(),
        key: Some(CARD),
    }
}

#[cfg(test)]
mod tests {
    use volsa_core::Grid;

    use super::*;
    use crate::testing::{THICK_SCAN, cube, id};
    use crate::worker::tests::Bench;

    /// Workers keeping a cube of 8 voxels a side as the volume of the 30-slice series.
    fn keeping_a_cube() -> (Bench, Arc<HeldVolume>) {
        let bench = Bench::with_budget(1 << 20);
        let volume = cube(8, 100.0);
        let mut store = lock(&bench.volumes);
        store.put(id(THICK_SCAN), Arc::clone(&volume));
        drop(store);
        (bench, volume)
    }

    fn for_card(bench: &Bench) -> Option<([u32; 3], u32)> {
        let copy = lock(&bench.volumes).for_card(&id(THICK_SCAN));
        copy.map(|(copy, halved)| (copy.dims(), halved))
    }

    fn said(bench: &Bench) -> String {
        match bench.next() {
            Action::Post(notice) => notice.text,
            other => panic!("{other:?}"),
        }
    }

    /// Shows NV-11.
    #[test]
    fn a_worker_makes_the_copy_halved_once_more_than_the_card_turned_down_and_says_so() {
        let (bench, volume) = keeping_a_cube();
        let series = id(THICK_SCAN);
        bench.workers.smaller_for_card(&series, &volume, 0);
        assert_eq!(said(&bench), REDUCED);
        assert_eq!(for_card(&bench), Some(([4, 4, 4], 1)));
        // Asked again for the same, as the window asks each frame, nothing more is done.
        bench.workers.smaller_for_card(&series, &volume, 0);
        assert!(bench.is_quiet());
        // Turned down again, it is halved once more, from the copy already made.
        bench.workers.smaller_for_card(&series, &volume, 1);
        assert_eq!(said(&bench), REDUCED);
        assert_eq!(for_card(&bench), Some(([2, 2, 2], 2)));
        assert_eq!(volume.dims(), [8, 8, 8], "the volume itself is as it was");
    }

    /// Shows NV-11.
    #[test]
    fn what_cannot_be_made_smaller_is_said_and_a_volume_no_longer_kept_gets_no_copy() {
        let (bench, volume) = keeping_a_cube();
        let series = id(THICK_SCAN);
        // Three halvings leave one voxel: a fourth cannot be made.
        bench.workers.smaller_for_card(&series, &volume, 3);
        assert_eq!(said(&bench), NO_SMALLER);
        assert_eq!(for_card(&bench), None);
        let other = cube(8, 50.0);
        bench.workers.smaller_for_card(&series, &other, 0);
        assert!(bench.is_quiet(), "it is not the volume kept");
        assert_eq!(for_card(&bench), None);
    }
}
