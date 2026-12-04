//! The value under the pointer on a plane, of a volume that has been put away on disk: one
//! number is read where it lies, and no slab comes back on the thread that asks.

use volsa_core::{Affine, Point};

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
fn the_value_under_the_pointer_on_a_plane_brings_no_slab_back_from_disk() {
    let (state, scan) = scan_and_scene();
    assert_eq!(scan.slab_count(), 3);
    let store = put_away(&scan);
    let said = |x: f64, y: f64, z: f64| value_under(&state, Some(&scan), Some(Point::new(x, y, z)));
    // One voxel in each slab, as the pointer crosses the planes.
    assert_eq!(said(1.0, 2.0, 0.0).as_deref(), Some("Value -31 HU"));
    assert_eq!(said(3.0, 0.0, 3.0).as_deref(), Some("Value 11 HU"));
    assert_eq!(said(0.0, 3.0, 5.0).as_deref(), Some("Value 52 HU"));
    assert_eq!(said(9.0, 0.0, 0.0), None, "outside the volume");
    assert_eq!(store.slabs_brought_back(), 0, "no slab came back");
    assert!(all_away(&scan), "and every slab is still away");
    assert_eq!(
        store.read_here(),
        [2, 2, 2],
        "one 16-bit number read where it lies, for each value said"
    );
    assert_eq!(scan.bytes_held(), 0, "nothing of the volume is in memory");
}
