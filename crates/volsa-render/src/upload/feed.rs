//! The slabs of a held volume made ready for the device away from the thread that draws: read
//! (from disk, where a slab has been put away), turned into the texels the texture stores,
//! and handed over one at a time, in order. The thread that draws only takes what is ready;
//! it never reads the volume, converts a value or looks for the smallest and largest.

use std::ops::Range;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};

use egui_wgpu::wgpu;
use volsa_core::{Grid, HeldVolume};

use super::{Mapping, as_block_value, mapping, texels};
use crate::on_device::BlockMaxima;

/// One slab of a held volume, ready for the device.
pub(crate) struct ReadySlab {
    /// The slices of the volume it holds.
    pub(crate) slices: Range<u32>,
    /// Its texels exactly as the texture stores them, slice after slice. None for a slab
    /// that was never put, or could not be read: the texture is left as it starts there.
    pub(crate) texels: Vec<u16>,
    /// How a texel stands for a value: the same for every slab of the volume.
    pub(crate) mapping: Mapping,
    /// With the last slab, for a device that cannot work them out itself: the largest value
    /// in each block of the volume and the blocks touching it, as the blocks' texture
    /// stores them.
    pub(crate) largest: Option<Vec<u16>>,
}

/// The feed ended before its last slab: the thread making the slabs ready stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ended;

/// The slabs of one volume on their way, made ready on a thread of their own. At most one
/// waits to be taken while the next is not begun, so that little memory is held meanwhile.
/// Letting go of the feed stops the thread once it has finished the slab it is on, and the
/// volume is let go with it.
pub(crate) struct Feed {
    slabs: Receiver<ReadySlab>,
}

impl Feed {
    /// Begin making the slabs of `held` ready as texels of `format`, in order, on a thread
    /// of their own. With `gather`, the largest value in each block is gathered too, and
    /// comes with the last slab.
    ///
    /// # Errors
    ///
    /// When the system has no thread to give.
    pub(crate) fn start(
        held: Arc<HeldVolume>,
        format: wgpu::TextureFormat,
        gather: bool,
    ) -> std::io::Result<Self> {
        // A slab is taken only when it is asked for: the thread waits with one in hand.
        let (ready, slabs) = sync_channel(0);
        std::thread::Builder::new()
            .name("volsa-upload".to_owned())
            .spawn(move || make_ready(&held, format, gather, &ready))?;
        Ok(Self { slabs })
    }

    /// The next slab, if it is ready: asking never waits. `Ok(None)` while it is being made.
    ///
    /// # Errors
    ///
    /// [`Ended`] when no more will come.
    pub(crate) fn ready(&self) -> Result<Option<ReadySlab>, Ended> {
        match self.slabs.try_recv() {
            Ok(slab) => Ok(Some(slab)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(Ended),
        }
    }

    /// The next slab, waited for: for a device with no window, which has nothing else to do.
    ///
    /// # Errors
    ///
    /// [`Ended`] when no more will come.
    pub(crate) fn wait(&self) -> Result<ReadySlab, Ended> {
        self.slabs.recv().map_err(|_| Ended)
    }
}

/// Make every slab of `held` ready in turn and hand each to `ready`, stopping when nobody
/// is there to take one. The smallest and largest values, where the format needs them, are
/// looked for first, here.
fn make_ready(
    held: &HeldVolume,
    format: wgpu::TextureFormat,
    gather: bool,
    ready: &SyncSender<ReadySlab>,
) {
    let mapping = mapping(held, format);
    let mut blocks = gather.then(|| BlockMaxima::new(held.dims()));
    let count = held.slab_count();
    for slab in 0..count {
        let slices = held.slab_slices(slab);
        let mut made = Vec::new();
        // A slab never put is left with no texels.
        held.with_slab(slab, |raw| texels(raw, held, (format, mapping), &mut made));
        if let Some(blocks) = &mut blocks {
            blocks.add(slices.start, &made);
        }
        let last = slab + 1 == count;
        let largest = blocks.take_if(|_| last).map(|blocks| {
            let stored = |texel| as_block_value(texel, format);
            blocks.finish().into_iter().map(stored).collect()
        });
        let slab = ReadySlab {
            slices,
            texels: made,
            mapping,
            largest,
        };
        if ready.send(slab).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests;
