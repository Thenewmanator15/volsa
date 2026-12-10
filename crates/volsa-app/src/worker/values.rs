//! The value under the pointer of a volume whose slab is not in memory. The window's thread
//! reads no disk and never waits: it reads a voxel from memory where it can, and otherwise asks
//! here, getting the value a worker has read from disk for it, or nothing while the worker
//! reads it. The worker then says so, and the window looks again.

use std::sync::{Arc, Weak};

use volsa_core::HeldVolume;

use super::{Workers, lock};
use crate::action::Action;

/// How many voxels read from disk are remembered: the pointer resting on, or going back over,
/// one of them is answered at once.
const REMEMBERED: usize = 64;

/// The voxels asked for, and the values read of those a worker has got to.
#[derive(Default)]
pub(super) struct Kit {
    asked: std::sync::Mutex<Vec<Asked>>,
}

/// One voxel asked for: of which volume, where, and whether a worker has read it.
struct Asked {
    volume: Weak<HeldVolume>,
    at: [u32; 3],
    read: Read,
}

/// How far a worker has got with a voxel asked for.
#[derive(Clone, Copy)]
enum Read {
    /// It is being read.
    Asked,
    /// It has been read: its value, or none where it could not be.
    Got(Option<f32>),
}

impl Asked {
    fn is(&self, volume: &Arc<HeldVolume>, at: [u32; 3]) -> bool {
        // A volume let go of is no other, whatever its place in memory was.
        self.at == at
            && self.volume.strong_count() > 0
            && std::ptr::eq(self.volume.as_ptr(), Arc::as_ptr(volume))
    }
}

impl Workers {
    /// The value of the voxel `at` (column, row, slice) of `volume`, for the window's thread,
    /// which reads no disk and never waits: from memory where its slab is there; otherwise the
    /// value a worker read from disk when it was asked before, or `None` while one reads it,
    /// after which [`Action::ValueRead`] is reported. `None` outside the volume.
    pub fn value_of(&self, volume: &Arc<HeldVolume>, at: [u32; 3]) -> Option<f32> {
        let [col, row, slice] = at;
        if let Ok(value) = volume.value_in_memory(col, row, slice) {
            return value;
        }
        let mut asked = lock(&self.shared.values.asked);
        if let Some(before) = asked.iter().find(|before| before.is(volume, at)) {
            return match before.read {
                Read::Got(value) => value,
                Read::Asked => None,
            };
        }
        asked.retain(|before| before.volume.strong_count() > 0);
        if asked.len() >= REMEMBERED {
            asked.remove(0);
        }
        asked.push(Asked {
            volume: Arc::downgrade(volume),
            at,
            read: Read::Asked,
        });
        drop(asked);
        let (shared, volume) = (Arc::clone(&self.shared), Arc::clone(volume));
        self.spawn(move || {
            // One number, read where it lies: the slab stays on disk.
            let value = volume.value_in_place(col, row, slice);
            let mut asked = lock(&shared.values.asked);
            if let Some(read) = asked.iter_mut().find(|asked| asked.is(&volume, at)) {
                read.read = Read::Got(value);
            }
            drop(asked);
            shared.report(Action::ValueRead);
        });
        None
    }
}
