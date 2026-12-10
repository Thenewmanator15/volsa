//! Slabs put away past a budget come back the same when they are read.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::*;
use crate::grid::Grid;
use crate::space::Affine;

/// Slabs kept in memory, as a file would keep them; it can be told to fail.
#[derive(Default)]
struct Kept {
    slabs: Mutex<HashMap<usize, Vec<u8>>>,
    failing: std::sync::atomic::AtomicBool,
}

impl SlabStore for Kept {
    fn put_away(&self, slab: usize, at: usize, bytes: &[u8]) -> std::io::Result<()> {
        if self.failing.load(Ordering::SeqCst) {
            return Err(std::io::Error::other("full"));
        }
        let mut slabs = self.slabs.lock().expect("held");
        let kept = slabs.entry(slab).or_default();
        kept.resize(kept.len().max(at + bytes.len()), 0);
        kept[at..at + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    fn bring_back(&self, slab: usize, at: usize, into: &mut [u8]) -> std::io::Result<()> {
        if self.failing.load(Ordering::SeqCst) {
            return Err(std::io::Error::other("gone"));
        }
        let slabs = self.slabs.lock().expect("held");
        let kept = slabs
            .get(&slab)
            .and_then(|kept| kept.get(at..at + into.len()))
            .ok_or_else(|| std::io::Error::other("never put"))?;
        into.copy_from_slice(kept);
        Ok(())
    }
}

/// A 2 x 2 x 6 volume of signed numbers, two slices a slab: three slabs of 16 bytes.
fn three_slabs() -> HeldVolume {
    let placed = Affine::from_columns([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]);
    let held = HeldVolume::new([2, 2, 6], placed, Stored::Signed16, Rescale::default(), 16)
        .expect("a volume");
    for slice in 0..6_i16 {
        let values: Vec<i16> = (0..4).map(|i| -100 + slice * 10 + i).collect();
        held.put_slice(slice.cast_unsigned().into(), SliceIn::Signed(&values))
            .expect("fits");
    }
    held
}

fn every_value(held: &HeldVolume) -> Vec<Option<f32>> {
    (0..6)
        .flat_map(|s| (0..4).map(move |i| held.value(i % 2, i / 2, s)))
        .collect()
}

/// Shows LS-15.
#[test]
fn a_slab_put_away_comes_back_the_same() {
    let held = three_slabs();
    let before = every_value(&held);
    assert_eq!(
        held.put_away_least_used().expect("nothing to put"),
        0,
        "no store yet"
    );
    held.keep_away_in(Arc::new(Kept::default()));
    assert_eq!(held.bytes_held(), 48);
    assert_eq!(held.put_away_least_used().expect("put"), 16);
    assert_eq!(held.bytes_held(), 32);
    assert_eq!(every_value(&held), before, "read back as they were");
    assert_eq!(held.bytes_held(), 48, "and in memory again");
    assert_eq!(held.slice_values(1), Some(vec![-90.0, -89.0, -88.0, -87.0]));
}

/// Shows LS-15.
#[test]
fn the_slab_read_least_lately_is_put_away_first() {
    let held = three_slabs();
    held.keep_away_in(Arc::new(Kept::default()));
    let _ = held.value(0, 0, 4);
    let _ = held.value(0, 0, 0);
    held.put_away_least_used().expect("put");
    let away: Vec<bool> = (0..3).map(|slab| held.is_away(slab)).collect();
    assert_eq!(away, [false, true, false], "slab 1 was read least lately");
}

/// Shows LS-15.
#[test]
fn a_slab_not_yet_whole_is_not_put_away() {
    let placed = Affine::from_columns([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]);
    let held = HeldVolume::new([2, 2, 4], placed, Stored::Signed16, Rescale::default(), 16)
        .expect("a volume");
    held.put_slice(0, SliceIn::Signed(&[1, 2, 3, 4]))
        .expect("fits");
    held.keep_away_in(Arc::new(Kept::default()));
    assert_eq!(held.put_away_least_used().expect("nothing"), 0);
}

/// Shows LS-15.
#[test]
fn a_slab_that_cannot_come_back_reads_as_missing() {
    let held = three_slabs();
    let kept = Arc::new(Kept::default());
    held.keep_away_in(Arc::clone(&kept) as Arc<dyn SlabStore>);
    held.put_away_least_used().expect("put");
    let away = (0..3)
        .find(|slab| held.is_away(*slab))
        .expect("one is away");
    kept.failing.store(true, Ordering::SeqCst);
    let slice = u32::try_from(away * 2).expect("small");
    assert_eq!(held.slice_values(slice), None);
    assert_eq!(held.value(0, 0, slice), None);
    kept.failing.store(false, Ordering::SeqCst);
    assert!(
        held.slice_values(slice).is_some(),
        "and comes back when it can"
    );
}

/// Shows LS-15.
#[test]
fn a_store_that_cannot_take_a_slab_leaves_it_in_memory() {
    let held = three_slabs();
    let kept = Arc::new(Kept::default());
    kept.failing.store(true, Ordering::SeqCst);
    held.keep_away_in(kept);
    assert!(held.put_away_least_used().is_err());
    assert_eq!(held.bytes_held(), 48);
    assert_eq!(held.value(1, 1, 5), Some(-47.0));
}

/// A store that keeps a slab only once it is let go: so that a test can look at the volume
/// while a slab is on its way to the disk.
struct Slow {
    kept: Kept,
    going: std::sync::mpsc::SyncSender<()>,
    let_go: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl SlabStore for Slow {
    fn put_away(&self, slab: usize, at: usize, bytes: &[u8]) -> std::io::Result<()> {
        let _ = self.going.try_send(());
        let _ = self.let_go.lock().expect("held").recv();
        self.kept.put_away(slab, at, bytes)
    }

    fn bring_back(&self, slab: usize, at: usize, into: &mut [u8]) -> std::io::Result<()> {
        self.kept.bring_back(slab, at, into)
    }
}

/// Shows LS-15.
#[test]
fn counting_and_reading_never_wait_for_a_slab_going_to_disk() {
    let held = three_slabs();
    let (going, on_its_way) = std::sync::mpsc::sync_channel(1);
    let (let_go, waiting) = std::sync::mpsc::channel();
    held.keep_away_in(Arc::new(Slow {
        kept: Kept::default(),
        going,
        let_go: Mutex::new(waiting),
    }));
    let looked = std::thread::scope(|scope| {
        let putting = scope.spawn(|| held.put_away_least_used());
        on_its_way.recv().expect("a slab is on its way");
        let (seen, found) = std::sync::mpsc::channel();
        let held = &held;
        scope.spawn(move || {
            let _ = seen.send((held.bytes_held(), held.slice_values(0)));
        });
        let looked = found.recv_timeout(std::time::Duration::from_secs(2));
        // Let the slab go however the look went, so that the threads end.
        for _ in 0..4 {
            let _ = let_go.send(());
        }
        let _ = putting.join();
        looked
    });
    let (bytes, values) = looked.expect("neither waited for the disk");
    assert_eq!(bytes, 48);
    assert_eq!(values, Some(vec![-100.0, -99.0, -98.0, -97.0]));
}

/// Shows LS-15.
#[test]
fn reading_a_slice_or_a_slab_put_away_reads_the_disk_and_leaves_it_there() {
    let held = three_slabs();
    held.keep_away_in(Arc::new(Kept::default()));
    held.put_away_least_used().expect("put");
    let away = (0..3)
        .find(|slab| held.is_away(*slab))
        .expect("one is away");
    let slice = u32::try_from(away * 2 + 1).expect("small");
    let first = -100.0 + 10.0 * f32::from(u16::try_from(slice).expect("small"));
    assert_eq!(
        held.slice_values(slice),
        Some(vec![first, first + 1.0, first + 2.0, first + 3.0])
    );
    let numbers = held.with_slab(away, |raw| match raw {
        SlabRaw::Signed(numbers) => numbers.to_vec(),
        _ => Vec::new(),
    });
    assert_eq!(numbers.map(|numbers| numbers.len()), Some(8));
    assert!(held.is_away(away), "still on disk");
    assert_eq!(held.bytes_held(), 32, "and not in memory");
}

/// Shows LS-15.
#[test]
fn a_value_read_in_place_leaves_its_slab_away() {
    let held = three_slabs();
    let before = every_value(&held);
    held.keep_away_in(Arc::new(Kept::default()));
    assert_eq!(held.put_away_least_used().expect("put"), 16);
    let in_place: Vec<_> = (0..6)
        .flat_map(|s| (0..4).map(move |i| (i % 2, i / 2, s)))
        .map(|(col, row, slice)| held.value_in_place(col, row, slice))
        .collect();
    assert_eq!(in_place, before, "the same values");
    assert_eq!(held.bytes_held(), 32, "with the slab still away");
    assert_eq!(held.value_in_place(2, 0, 0), None, "and none outside");
}

/// Shows LS-15 and NV-01.
#[test]
fn a_volume_read_in_place_as_a_grid_gives_its_own_values_and_brings_nothing_back() {
    let held = three_slabs();
    let before = every_value(&held);
    held.keep_away_in(Arc::new(Kept::default()));
    while held.put_away_least_used().expect("put") > 0 {}
    let grid = held.in_place();
    assert_eq!(grid.dims(), held.dims());
    assert_eq!(grid.voxel_to_patient(), held.voxel_to_patient());
    assert_eq!(grid.patient_to_voxel(), held.patient_to_voxel());
    let read: Vec<_> = (0..6)
        .flat_map(|s| (0..4).map(move |i| (i % 2, i / 2, s)))
        .map(|(col, row, slice)| grid.value(col, row, slice))
        .collect();
    assert_eq!(read, before, "the same values");
    assert_eq!(held.bytes_held(), 0, "with every slab still away");
    assert_eq!(grid.value(0, 0, 6), None, "and none outside");
}

/// Shows NV-01.
#[test]
fn a_value_read_in_memory_alone_never_asks_the_store_and_says_when_its_slab_is_away() {
    let held = three_slabs();
    let store = Arc::new(Kept::default());
    held.keep_away_in(Arc::clone(&store) as Arc<dyn SlabStore>);
    assert_eq!(held.value_in_memory(1, 0, 2), Ok(Some(-79.0)), "in memory");
    assert_eq!(
        held.value_in_memory(2, 0, 0),
        Ok(None),
        "outside the volume"
    );
    while held.put_away_least_used().expect("put") > 0 {}
    // Were the store asked, it would fail: nothing is read from it.
    store.failing.store(true, Ordering::SeqCst);
    assert_eq!(held.value_in_memory(1, 0, 2), Err(NotInMemory));
    assert_eq!(held.bytes_held(), 0, "and nothing came back");
    // A slab another thread holds to write is not waited for.
    let empty = three_slabs();
    let cell = empty.slabs.first().expect("a slab");
    let writing = cell.write().expect("held");
    assert_eq!(empty.value_in_memory(0, 0, 0), Err(NotInMemory));
    drop(writing);
    assert_eq!(empty.value_in_memory(0, 0, 0), Ok(Some(-100.0)));
}
