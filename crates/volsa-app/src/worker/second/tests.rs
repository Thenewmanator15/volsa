//! The scan compared, built beside the scan shown: the first is never given up, the second is
//! counted and halved to fit, and letting it go frees it.

use volsa_core::Grid;

use super::*;
use crate::action::Effect;
use crate::testing::{FINE_SCAN, THICK_SCAN, cube, id, series_files};
use crate::worker::tests::{Bench, folder_of};
use crate::worker::volume_tests::{build, stored, until_the_volume_ends};

/// Workers with both made-up series indexed and the 30-slice one built as the scan shown.
fn showing_one() -> (Bench, Index, tempfile::TempDir) {
    let bench = Bench::with_budget(64 << 20);
    let files = [
        series_files(THICK_SCAN, 1, 30, 4),
        series_files(FINE_SCAN, 2, 64, 8),
    ]
    .concat();
    let folder = folder_of(&files);
    let index = bench.index(folder.path()).expect("indexes");
    build(&bench, &index, THICK_SCAN);
    until_the_volume_ends(&bench);
    (bench, index, folder)
}

/// Build the scan compared and take the reports up to the one that says how it ended.
fn compare(bench: &Bench, index: &Index) -> Vec<Action> {
    let series = id(FINE_SCAN);
    bench
        .workers
        .run(Effect::BuildSecond { series }, Some(index));
    let mut reports = Vec::new();
    loop {
        let report = bench.next();
        let ended = matches!(
            report,
            Action::Compare(CompareAction::Ready { .. } | CompareAction::Failed { .. })
        );
        reports.push(report);
        if ended {
            return reports;
        }
    }
}

/// Shows WP-07.
#[test]
fn the_scan_compared_is_built_beside_the_scan_shown_which_is_never_given_up() {
    let (bench, index, _folder) = showing_one();
    let shown = stored(&bench, THICK_SCAN).expect("kept");
    let before = lock(&bench.volumes).bytes_held();
    let reports = compare(&bench, &index);
    let ready = Action::Compare(CompareAction::Ready {
        series: id(FINE_SCAN),
        halved: 0,
    });
    assert_eq!(reports.last(), Some(&ready), "{reports:?}");
    let scene_said = reports.iter().any(|said| {
        matches!(
            said,
            Action::VolumeProgress { .. } | Action::VolumeReady { .. }
        )
    });
    assert!(!scene_said, "nothing is said to the scene: {reports:?}");
    let store = lock(&bench.volumes);
    let kept = stored_second(&store);
    assert_eq!(kept.dims(), [8, 8, 64]);
    assert!(Arc::ptr_eq(
        &store.get(&id(THICK_SCAN)).expect("kept"),
        &shown
    ));
    assert_eq!(
        store.bytes_held(),
        before + kept.bytes_held(),
        "counted with the first"
    );
    drop(store);
    bench.workers.run(Effect::DropSecond, None);
    assert_eq!(lock(&bench.volumes).bytes_held(), before, "let go");
}

fn stored_second(store: &crate::volume_store::VolumeStore) -> Arc<HeldVolume> {
    store
        .second(&id(FINE_SCAN))
        .expect("the scan compared is kept")
}

/// Shows WP-07.
#[test]
fn a_scan_compared_too_large_for_the_room_left_is_halved_and_one_too_large_to_halve_is_refused() {
    let held = cube(16, 1.0);
    let room = CardRoom::default();
    let (whole, none) = second_for_card(&held, &room, None).expect("fits");
    assert_eq!((whole.dims(), none), ([16; 3], 0));
    // Room for an eighth of it: halved once.
    let eighth = Some(8 * 8 * 8 * 2);
    let (copy, once) = second_for_card(&held, &room, eighth).expect("fits halved");
    assert_eq!((copy.dims(), once), ([8; 3], 1));
    // One texture of so few bytes: halved twice.
    let small = CardRoom {
        texture_bytes: 4 * 4 * 4 * 2,
        ..room
    };
    let (_, twice) = second_for_card(&held, &small, None).expect("fits halved");
    assert_eq!(twice, 2);
    assert!(
        second_for_card(&held, &room, Some(1)).is_none(),
        "not even one voxel fits"
    );
}

/// Shows WP-08.
#[test]
fn a_scan_compared_let_go_of_before_it_is_built_is_not_kept() {
    let (bench, index, _folder) = showing_one();
    bench.workers.run(
        Effect::BuildSecond {
            series: id(FINE_SCAN),
        },
        Some(&index),
    );
    bench.workers.run(Effect::DropSecond, None);
    let reports = bench.drain();
    let ready = reports
        .iter()
        .any(|said| matches!(said, Action::Compare(CompareAction::Ready { .. })));
    assert!(!ready, "{reports:?}");
    assert!(lock(&bench.volumes).second(&id(FINE_SCAN)).is_none());
    assert!(stored(&bench, THICK_SCAN).is_some());
}
