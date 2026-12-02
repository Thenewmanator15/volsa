//! A stand-in for the spill file that counts what is read back from it, and on which thread:
//! what the tests look at to show that the window's thread brings no slab back.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::ThreadId;

use volsa_core::{HeldVolume, SlabStore};

/// Slabs kept in memory as the spill file keeps them on disk, with every read from them noted.
#[derive(Default)]
pub struct CountedStore {
    slabs: Mutex<HashMap<usize, Vec<u8>>>,
    /// Each read asked of the store: the thread that asked, and how many bytes it asked for.
    reads: Mutex<Vec<(ThreadId, usize)>>,
    /// How many slabs have come back into memory.
    back: AtomicUsize,
}

impl CountedStore {
    /// The bytes of each read the calling thread has asked of the store, in order.
    pub fn read_here(&self) -> Vec<usize> {
        let here = std::thread::current().id();
        let reads = self.reads.lock().unwrap_or_else(PoisonError::into_inner);
        let mine = reads.iter().filter(|(thread, _)| *thread == here);
        mine.map(|(_, bytes)| *bytes).collect()
    }

    /// How many reads other threads have asked of the store.
    pub fn reads_elsewhere(&self) -> usize {
        let here = std::thread::current().id();
        let reads = self.reads.lock().unwrap_or_else(PoisonError::into_inner);
        reads.iter().filter(|(thread, _)| *thread != here).count()
    }

    /// How many slabs have been brought back into memory, by any thread.
    pub fn slabs_brought_back(&self) -> usize {
        self.back.load(Ordering::SeqCst)
    }
}

impl SlabStore for CountedStore {
    fn put_away(&self, slab: usize, at: usize, bytes: &[u8]) -> std::io::Result<()> {
        let mut slabs = self.slabs.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = slabs.entry(slab).or_default();
        kept.resize(kept.len().max(at + bytes.len()), 0);
        kept[at..at + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    fn bring_back(&self, slab: usize, at: usize, into: &mut [u8]) -> std::io::Result<()> {
        let asked = (std::thread::current().id(), into.len());
        self.reads
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(asked);
        let slabs = self.slabs.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = slabs
            .get(&slab)
            .and_then(|kept| kept.get(at..at + into.len()))
            .ok_or_else(|| std::io::Error::other("never put"))?;
        into.copy_from_slice(kept);
        Ok(())
    }

    fn brought_back(&self) {
        self.back.fetch_add(1, Ordering::SeqCst);
    }
}

/// Put every slab of `volume` away in a counting store, as a volume is once the graphics card
/// holds it, and give the store.
pub fn put_away(volume: &HeldVolume) -> Arc<CountedStore> {
    let store = Arc::new(CountedStore::default());
    volume.keep_away_in(Arc::clone(&store) as Arc<dyn SlabStore>);
    while volume.put_away_least_used().expect("the store takes it") > 0 {}
    assert!(all_away(volume), "every slab is away");
    store
}

/// Whether every slab of `volume` is away.
pub fn all_away(volume: &HeldVolume) -> bool {
    (0..volume.slab_count()).all(|slab| volume.is_away(slab))
}
