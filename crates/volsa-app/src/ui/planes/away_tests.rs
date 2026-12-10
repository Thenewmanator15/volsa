//! The value under the pointer on a plane, of a volume that has been put away on disk: the
//! thread that asks reads nothing from disk; a worker reads the one number where it lies, no
//! slab comes back, and the value is there once the worker has said so.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use volsa_core::{Affine, Point};

use super::Scan;
use super::overlay::value_under;
use crate::testing::spill::{all_away, put_away};

/// A state whose scene shows a made-up CT slice, and a volume of 4 by 4 by 6 voxels of 1 mm,
/// each holding its own place counted from -40, held in three slabs of two slices.
fn scan_and_scene() -> (crate::state::AppState, volsa_core::HeldVolume) {
    use volsa_core::{HeldVolume, Rescale, SliceIn, Stored};
    let mut state = crate::testing::showing_a_scan_of("CT", None);
    state.scene.series = Some(crate::testing::id(crate::testing::KIND_SCAN));
    let placed = Affine::from_columns([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]);
    let held = HeldVolume::new([4, 4, 6], placed, Stored::Signed16, Rescale::default(), 64)
        .expect("a volume");
    for slice in 0..6_i16 {
        let numbers: Vec<i16> = (0..16).map(|at| slice * 16 + at - 40).collect();
        let put = held.put_slice(slice.cast_unsigned().into(), SliceIn::Signed(&numbers));
        put.expect("fits");
    }
    (state, held)
}

/// Shows NV-01.
#[test]
fn the_value_under_the_pointer_on_a_plane_is_read_by_a_worker_and_brings_no_slab_back() {
    let (state, scan) = scan_and_scene();
    assert_eq!(scan.slab_count(), 3);
    let scan = Arc::new(scan);
    let store = put_away(&scan);
    let (sender, reports) = std::sync::mpsc::channel();
    let workers = crate::worker::Workers::new(sender, cache(), volumes(), None, None);
    let read = |at: [u32; 3]| workers.value_of(&scan, at);
    let said = |[x, y, z]: [f64; 3]| {
        let scan = Scan {
            volume: &scan,
            value: &read,
        };
        value_under(&state, Some(scan), Some(Point::new(x, y, z)))
    };
    // One voxel in each slab, as the pointer crosses the planes.
    let points = [[1.0, 2.0, 0.0], [3.0, 0.0, 3.0], [0.0, 3.0, 5.0]];
    // As the pointer rests on each: nothing at first, while a worker reads it, then the value.
    for at in points {
        assert_eq!(said(at), None, "asked of a worker: nothing yet");
        let report = reports.recv_timeout(Duration::from_secs(60));
        assert_eq!(report.ok(), Some(crate::action::Action::ValueRead));
    }
    let values = points.map(&said);
    let values = values.each_ref().map(|said| said.as_deref());
    let expected = ["Value -31 HU", "Value 11 HU", "Value 52 HU"].map(Some);
    assert_eq!(values, expected);
    assert_eq!(said([9.0, 0.0, 0.0]), None, "outside the volume");
    assert_eq!(store.slabs_brought_back(), 0, "no slab came back");
    assert!(all_away(&scan), "and every slab is still away");
    assert_eq!(store.read_here(), Vec::<usize>::new(), "nothing read here");
    assert_eq!(
        store.reads_elsewhere(),
        3,
        "one number for each value, on a worker"
    );
    assert_eq!(scan.bytes_held(), 0, "nothing of the volume is in memory");
}

/// An empty frame cache.
fn cache() -> Arc<Mutex<crate::cache::FrameCache>> {
    Arc::new(Mutex::new(crate::cache::FrameCache::new(1 << 20)))
}

/// An empty store of volumes.
fn volumes() -> Arc<Mutex<crate::volume_store::VolumeStore>> {
    Arc::new(Mutex::new(crate::volume_store::VolumeStore::default()))
}

/// Shows NV-01.
#[test]
fn a_pointer_swept_across_a_plane_has_the_last_voxel_it_rested_on_read() {
    let (_, scan) = scan_and_scene();
    let scan = Arc::new(scan);
    let store = put_away(&scan);
    let (sender, reports) = std::sync::mpsc::channel();
    let workers = crate::worker::Workers::new(sender, cache(), volumes(), None, None);
    // Sixteen voxels asked for in a row, faster than a worker reads one.
    for col in 0..4 {
        for row in 0..4 {
            let _ = workers.value_of(&scan, [col, row, 5]);
        }
    }
    let last = [3, 3, 5];
    let started = std::time::Instant::now();
    while workers.value_of(&scan, last).is_none() {
        assert!(
            started.elapsed().as_secs() < 60,
            "the last voxel was never read"
        );
        let _ = reports.recv_timeout(Duration::from_millis(50));
    }
    // How many of the others were read depends on how soon a worker began: not held here.
    assert_eq!(store.read_here(), Vec::<usize>::new());
}
