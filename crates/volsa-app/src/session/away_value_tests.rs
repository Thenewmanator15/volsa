//! The value under the pointer of a scan put away on disk, on either side of a wipe's line:
//! the window's thread reads nothing from disk for it; a worker reads the one number, and the
//! value is there to be read once it has.

use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant};

use volsa_core::{Affine, Grid, HeldVolume, Rescale, SliceIn, Stored};

use super::Session;
use super::tests::session;
use crate::testing::id;
use crate::testing::spill::{CountedStore, all_away, put_away};

/// A made-up volume of 4 by 4 by 6 voxels, each holding its own place counted from -40, in
/// three slabs of two slices.
fn made_up() -> Arc<HeldVolume> {
    let placed = Affine::from_columns([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]);
    let held = HeldVolume::new([4, 4, 6], placed, Stored::Signed16, Rescale::default(), 64)
        .expect("a volume");
    for slice in 0..6_i16 {
        let numbers: Vec<i16> = (0..16).map(|at| slice * 16 + at - 40).collect();
        let put = held.put_slice(slice.cast_unsigned().into(), SliceIn::Signed(&numbers));
        put.expect("fits");
    }
    Arc::new(held)
}

/// Ask for the value of `series` at a voxel as the window does each frame, taking in what the
/// workers report between askings, until it is there; and how many askings gave nothing.
fn asked_until_read(
    session: &mut Session,
    series: &str,
    at: (usize, (usize, usize)),
) -> (f32, usize) {
    let (series, (slice, pixel)) = (id(series), at);
    let (started, mut waited) = (Instant::now(), 0);
    loop {
        if let Some(value) = session.value_at(&series, slice, pixel) {
            return (value, waited);
        }
        waited += 1;
        assert!(started.elapsed().as_secs() < 60, "the value never came");
        let _ = session.wait(Duration::from_millis(50));
    }
}

/// The store of a volume put away, and that nothing of it is in memory.
fn away(volume: &HeldVolume) -> Arc<CountedStore> {
    let store = put_away(volume);
    assert!(all_away(volume));
    store
}

/// Shows NV-01 and WP-18.
#[test]
fn the_scan_compared_put_away_is_read_by_a_worker_and_never_on_the_windows_thread() {
    let mut session = session();
    let volume = made_up();
    // Worked out before it is put away: reading it so brings its slab back.
    let expected = volume.value(3, 2, 4).expect("in the volume");
    let store = away(&volume);
    {
        let mut volumes = session
            .volumes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        volumes.put_second(id("9.1"), Arc::clone(&volume), None);
    }
    let (value, waited) = asked_until_read(&mut session, "9.1", (4, (3, 2)));
    assert_eq!(value, expected);
    assert!(
        waited >= 1,
        "the first asking gave nothing: it went to a worker"
    );
    assert_eq!(
        store.read_here(),
        Vec::<usize>::new(),
        "nothing read on this thread"
    );
    assert!(store.reads_elsewhere() >= 1, "a worker read it");
    assert_eq!(store.slabs_brought_back(), 0, "and no slab came back");
    // Asked again, it is given at once, and nothing more is read.
    let reads = store.reads_elsewhere();
    assert_eq!(session.value_at(&id("9.1"), 4, (3, 2)), Some(expected));
    assert_eq!(store.reads_elsewhere(), reads);
    assert_eq!(
        session.value_at(&id("9.1"), 9, (0, 0)),
        None,
        "no such slice"
    );
}

/// Shows NV-01 and WP-18.
#[test]
fn the_scan_shown_put_away_is_read_the_same_way() {
    let mut session = session();
    let volume = made_up();
    // Worked out before it is put away: reading it so brings its slab back.
    let expected = volume.value(0, 3, 1).expect("in the volume");
    let store = away(&volume);
    {
        let mut volumes = session
            .volumes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let _ = volumes.put(id("9.2"), Arc::clone(&volume));
    }
    let (value, _) = asked_until_read(&mut session, "9.2", (1, (0, 3)));
    assert_eq!(value, expected);
    assert_eq!(
        store.read_here(),
        Vec::<usize>::new(),
        "nothing read on this thread"
    );
    assert_eq!(store.slabs_brought_back(), 0);
}
