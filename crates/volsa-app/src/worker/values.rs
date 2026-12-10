//! The value under the pointer of a volume whose slab is not in memory. The window's thread
//! reads no disk and never waits: it reads a voxel from memory where it can, and otherwise asks
//! here, getting the value a worker has read from disk for it, or nothing while the worker
//! reads it. The worker then says so, and the window looks again.
//!
//! One worker reads at a time, the voxel asked for last: a pointer swept across a picture
//! queues no read of every voxel it passed behind the slices other workers decode.

use std::sync::{Arc, Mutex, Weak};

use volsa_core::HeldVolume;

use super::{Shared, Workers, lock};
use crate::action::Action;

/// How many voxels read from disk are remembered: the pointer resting on, or going back over,
/// one of them is answered at once.
const REMEMBERED: usize = 64;

/// The values read, and what is to be read next.
#[derive(Default)]
pub(super) struct Kit {
    asked: Mutex<Asked>,
}

#[derive(Default)]
struct Asked {
    /// The voxels read, with their values, the oldest first.
    read: Vec<(Weak<HeldVolume>, [u32; 3], f32)>,
    /// The voxel asked for last and not read yet.
    next: Option<(Arc<HeldVolume>, [u32; 3])>,
    /// Whether a worker is reading.
    reading: bool,
}

/// Whether a voxel remembered is of this very volume. A volume let go of is no other, whatever
/// its place in memory was.
fn is(of: &Weak<HeldVolume>, volume: &Arc<HeldVolume>) -> bool {
    of.strong_count() > 0 && std::ptr::eq(of.as_ptr(), Arc::as_ptr(volume))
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
        let known = (asked.read.iter()).find(|(of, place, _)| *place == at && is(of, volume));
        if let Some((_, _, value)) = known {
            return Some(*value);
        }
        asked.next = Some((Arc::clone(volume), at));
        if !std::mem::replace(&mut asked.reading, true) {
            let shared = Arc::clone(&self.shared);
            self.spawn(move || read_until_none_left(&shared));
        }
        None
    }
}

/// Read the voxel asked for last, one number where it lies (its slab stays on disk), and again
/// while another has been asked for meanwhile. A value that could not be read is not
/// remembered, so that it is asked for again.
fn read_until_none_left(shared: &Shared) {
    loop {
        let mut asked = lock(&shared.values.asked);
        let Some((volume, at)) = asked.next.take() else {
            asked.reading = false;
            return;
        };
        drop(asked);
        let [col, row, slice] = at;
        let value = volume.value_in_place(col, row, slice);
        let mut asked = lock(&shared.values.asked);
        if let Some(value) = value {
            asked.read.retain(|(of, _, _)| of.strong_count() > 0);
            if asked.read.len() >= REMEMBERED {
                asked.read.remove(0);
            }
            asked.read.push((Arc::downgrade(&volume), at, value));
        }
        drop(asked);
        shared.report(Action::ValueRead);
    }
}
