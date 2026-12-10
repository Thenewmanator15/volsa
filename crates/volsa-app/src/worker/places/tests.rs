//! Keeping a locked line-up on this computer, off the window's thread. Every number is made up.

use volsa_core::FrameOfReference;
use volsa_volume::Rigid;

use crate::action::{Action, Effect};
use crate::compare::{ByHand, Who};
use crate::places::PlacesAction;
use crate::worker::tests::Bench;

/// Shows WP-H9.
#[test]
fn a_lock_kept_is_read_back_with_the_places() {
    let folder = tempfile::tempdir().expect("a folder");
    let bench = Bench::keeping_in(1 << 20, Some(folder.path()));
    let frames = (
        FrameOfReference::of("1.2.826.0.1.3680043.9.9999.41.900"),
        FrameOfReference::of("1.2.826.0.1.3680043.9.9999.42.900"),
    );
    let by_hand = ByHand {
        placement: Rigid::from_degrees([1.0, -2.0, 3.0], [0.0; 3], [4.0, 5.0, -6.0]),
        who: Who::FineTuned { fair: true },
    };
    let lock = Some(by_hand);
    bench.workers.run(Effect::KeepLock { frames, lock }, None);
    let load = Effect::LoadPlaces {
        opened: 3,
        series: Vec::new(),
        studies: Vec::new(),
    };
    bench.workers.run(load, None);
    let Action::Places(PlacesAction::Loaded { opened, locks, .. }) = bench.next() else {
        panic!("the places are reported");
    };
    assert_eq!(opened, 3);
    let [(read_frames, read)] = locks.as_slice() else {
        panic!("{locks:?}");
    };
    assert_eq!(*read_frames, frames);
    assert_eq!(read.who, by_hand.who);
    let p = volsa_core::Point::new(12.0, -30.0, 44.0);
    let (a, b) = (
        read.placement.first_to_second().apply(p),
        by_hand.placement.first_to_second().apply(p),
    );
    let apart = (a.x - b.x).hypot(a.y - b.y).hypot(a.z - b.z);
    assert!(apart < 1e-9, "{apart}");
}

/// The locks the places of no series say are kept, read as an export opening reads them.
fn locks_read(bench: &Bench) -> Vec<((FrameOfReference, FrameOfReference), ByHand)> {
    let load = Effect::LoadPlaces {
        opened: 1,
        series: Vec::new(),
        studies: Vec::new(),
    };
    bench.workers.run(load, None);
    let Action::Places(PlacesAction::Loaded { locks, .. }) = bench.next() else {
        panic!("the places are reported");
    };
    locks
}

/// Shows WP-H9.
#[test]
fn a_lock_that_would_not_be_read_back_is_not_written_and_forgets_the_one_before() {
    let folder = tempfile::tempdir().expect("a folder");
    let bench = Bench::keeping_in(1 << 20, Some(folder.path()));
    let frames = (
        FrameOfReference::from_digest(41),
        FrameOfReference::from_digest(42),
    );
    let moved = |mm: f64| ByHand {
        placement: Rigid::from_degrees([1.0, 0.0, 0.0], [0.0; 3], [mm, 0.0, 0.0]),
        who: Who::Hand,
    };
    assert!(
        crate::places::KeptLock::of(&moved(999.0)).is_some(),
        "within reach"
    );
    assert_eq!(
        crate::places::KeptLock::of(&moved(1001.0)),
        None,
        "past 1000 mm"
    );
    let keep = |mm: f64| Effect::KeepLock {
        frames,
        lock: Some(moved(mm)),
    };
    bench.workers.run(keep(999.0), None);
    assert_eq!(locks_read(&bench).len(), 1, "kept and read back");
    bench.workers.run(keep(1001.0), None);
    assert_eq!(
        locks_read(&bench),
        vec![],
        "the older lock never comes back in its place"
    );
}

/// Shows WP-H9.
#[test]
fn places_asked_for_while_a_write_is_under_way_wait_on_no_worker_and_come_once_it_lands() {
    let folder = tempfile::tempdir().expect("a folder");
    let bench = Bench::keeping_in(1 << 20, Some(folder.path()));
    let shared = &bench.workers.shared;
    let writing = super::Flying::start(shared);
    let load = Effect::LoadPlaces {
        opened: 2,
        series: Vec::new(),
        studies: Vec::new(),
    };
    bench.workers.run(load, None);
    assert!(
        !crate::worker::lock(&shared.places.after_writes).is_empty(),
        "left for the write to start, no worker waiting"
    );
    drop(writing);
    let Action::Places(PlacesAction::Loaded { opened, .. }) = bench.next() else {
        panic!("the places are reported once the write has landed");
    };
    assert_eq!(opened, 2);
}
