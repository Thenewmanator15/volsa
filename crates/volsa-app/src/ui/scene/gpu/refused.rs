//! A volume the graphics device turned down. Nothing is made smaller here, on the window's
//! thread: a worker makes a copy halved once more, and what the device already holds, a
//! preview if there is one, is drawn meanwhile.

use std::sync::{Arc, Weak};

use volsa_core::{Grid, HeldVolume};

use super::SceneGpu;

/// What the device turned down.
pub(super) struct Refused {
    /// The volume it was of.
    of: Weak<HeldVolume>,
    /// How often what was offered of it had been halved.
    halved: u32,
    /// Whether it can be halved again: something of it is still more than one voxel across.
    can_shrink: bool,
}

impl SceneGpu {
    /// How often what the device was offered of `volume` had been halved when it turned it
    /// down, while a copy halved further is awaited and can be made. `None` when it turned
    /// nothing of this volume down, or nothing smaller can be made of it.
    pub fn refused(&self, volume: &Arc<HeldVolume>) -> Option<u32> {
        let refused = self.refused.as_ref().filter(|refused| refused.can_shrink)?;
        Weak::ptr_eq(&refused.of, &Arc::downgrade(volume)).then_some(refused.halved)
    }

    /// Whether a smaller copy of a volume still in use is awaited.
    pub fn is_reducing(&self) -> bool {
        let awaited = |refused: &Refused| refused.can_shrink && refused.of.strong_count() > 0;
        self.refused.as_ref().is_some_and(awaited)
    }

    /// Whether what is offered of `volume`, halved `halved` times, is no smaller than what
    /// the device has already turned down of it, and so is not to be offered again.
    pub(super) fn turned_down_before(&self, volume: &Arc<HeldVolume>, halved: u32) -> bool {
        let same = |refused: &&Refused| Weak::ptr_eq(&refused.of, &Arc::downgrade(volume));
        let refused = self.refused.as_ref().filter(same);
        refused.is_some_and(|refused| halved <= refused.halved)
    }

    /// Note that the device turned down what it was offered of `volume`, and hand nothing
    /// more of it over until a smaller copy is offered. Gives `None`: nothing is on the device.
    pub(super) fn turned_down(&mut self, volume: &Arc<HeldVolume>) -> Option<u32> {
        self.pipeline.give_up_upload();
        let across = |side: u32| side.checked_shr(self.halved).unwrap_or(0);
        self.refused = Some(Refused {
            of: Arc::downgrade(volume),
            halved: self.halved,
            can_shrink: volume.dims().into_iter().any(|side| across(side) > 1),
        });
        self.given = Weak::new();
        None
    }
}
