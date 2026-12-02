//! Made-up held volumes for the tests of handing one to the device, somewhere to put their
//! slabs away that remembers which threads read them back, and the texels the hand-over made
//! of a slab when it was all done on the thread that draws.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::ThreadId;

use egui_wgpu::wgpu;
use volsa_core::{Affine, HeldVolume, Rescale, SlabStore, SliceIn, Stored};

use crate::upload::{Mapping, mapping, texels};

/// Columns, rows and slices of the made-up volume.
pub(crate) const DIMS: [u32; 3] = [16, 12, 20];
/// Slices in each of its slabs: five slabs.
pub(crate) const SLICES_A_SLAB: u32 = 4;
/// The bytes of one of its slices on the device.
pub(crate) const SLICE_BYTES: u64 = 16 * 12 * 2;

/// A whole number for each voxel that says where it is, from 0 to 499.
fn number_at(col: u32, row: u32, slice: u32) -> u16 {
    u16::try_from((col * 7 + row * 13 + slice * 29) % 500).expect("small")
}

/// A made-up volume of [`DIMS`] held as `stored`, in slabs of [`SLICES_A_SLAB`] slices, with
/// a rescale for whole numbers; a value that is not a number among those held as values.
pub(crate) fn made_up(stored: Stored) -> Arc<HeldVolume> {
    let [cols, rows, slices] = DIMS;
    let rescale = Rescale {
        slope: 0.5,
        intercept: -40.0,
    };
    let slab_bytes = (cols * rows * SLICES_A_SLAB) as usize * stored.bytes();
    let held = HeldVolume::new(DIMS, Affine::identity(), stored, rescale, slab_bytes);
    let held = held.expect("a volume");
    for slice in 0..slices {
        let numbers: Vec<u16> = (0..rows)
            .flat_map(|row| (0..cols).map(move |col| number_at(col, row, slice)))
            .collect();
        let put = match stored {
            Stored::Unsigned16 => held.put_slice(slice, SliceIn::Unsigned(&numbers)),
            Stored::Signed16 => {
                let signed: Vec<i16> = numbers
                    .iter()
                    .map(|n| i16::try_from(*n).expect("small") - 250)
                    .collect();
                held.put_slice(slice, SliceIn::Signed(&signed))
            }
            Stored::Float32 => {
                let mut values: Vec<f32> = numbers
                    .iter()
                    .map(|n| f32::from(*n) * 0.25 - 30.0)
                    .collect();
                values[0] = f32::NAN;
                held.put_slice(slice, SliceIn::Float(&values))
            }
        };
        put.expect("fits");
    }
    Arc::new(held)
}

/// Every texel of `held` in `format`, slab after slab, and how a texel stands for a value,
/// made here and now on this thread: what the hand-over made before its slabs were made
/// ready on a thread of their own.
pub(crate) fn texels_as_before(
    held: &HeldVolume,
    format: wgpu::TextureFormat,
) -> (Vec<u16>, Mapping) {
    let to = (format, mapping(held, format));
    let (mut all, mut one) = (Vec::new(), Vec::new());
    for slab in 0..held.slab_count() {
        held.with_slab(slab, |raw| texels(raw, held, to, &mut one));
        all.extend_from_slice(&one);
    }
    (all, to.1)
}

/// Somewhere slabs are put away, in memory, that remembers which threads read from it.
#[derive(Default)]
pub(crate) struct Shelf {
    slabs: Mutex<BTreeMap<usize, Vec<u8>>>,
    readers: Mutex<Vec<ThreadId>>,
}

impl Shelf {
    /// The threads that have read a slab back, once for each read.
    pub(crate) fn readers(&self) -> Vec<ThreadId> {
        let readers = self.readers.lock();
        readers.unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl SlabStore for Shelf {
    fn put_away(&self, slab: usize, at: usize, bytes: &[u8]) -> std::io::Result<()> {
        let mut slabs = self.slabs.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = slabs.entry(slab).or_default();
        kept.resize(kept.len().max(at + bytes.len()), 0);
        kept[at..at + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    fn bring_back(&self, slab: usize, at: usize, into: &mut [u8]) -> std::io::Result<()> {
        let readers = self.readers.lock();
        readers
            .unwrap_or_else(PoisonError::into_inner)
            .push(std::thread::current().id());
        let slabs = self.slabs.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = slabs
            .get(&slab)
            .and_then(|kept| kept.get(at..at + into.len()));
        let kept = kept.ok_or_else(|| std::io::Error::other("not kept"))?;
        into.copy_from_slice(kept);
        Ok(())
    }
}

/// `held` with every slab put away on a shelf, which is given.
pub(crate) fn put_away(held: &Arc<HeldVolume>) -> Arc<Shelf> {
    let shelf = Arc::new(Shelf::default());
    held.keep_away_in(Arc::clone(&shelf) as Arc<dyn SlabStore>);
    while held.put_away_least_used().expect("the shelf takes it") > 0 {}
    assert!((0..held.slab_count()).all(|slab| held.is_away(slab)));
    shelf
}
