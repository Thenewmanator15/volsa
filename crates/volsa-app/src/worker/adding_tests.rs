//! Adding another export to the one open: its files are read under names of their own, the
//! first export's are read as before, and opening another export leaves an add behind.

use volsa_dicom::testkit::{SliceOptions, classic_slice};

use super::tests::{Bench, ONE, folder_of};
use super::*;
use crate::testing::{THICK_SCAN, id, series_files};

/// A made-up series of another study and date, stored under the same file names as the
/// thick scan's: an export that names its files as the first does.
fn later_files() -> Vec<(String, Vec<u8>)> {
    (0..30)
        .map(|place| {
            let options = SliceOptions {
                study_uid: "1.2.826.0.1.3680043.9.9999.2".to_owned(),
                study_date: Some("20230405".to_owned()),
                series_uid: "1.2.3.20".to_owned(),
                series_number: 1,
                instance_number: place + 1,
                position: Some([0.0, 0.0, f64::from(place) * 5.0]),
                ..SliceOptions::default()
            };
            (format!("S1/I{place:04}.dcm"), classic_slice(&options))
        })
        .collect()
}

/// Add the export at `path` and take the reports to its end: the last index said of it, or
/// why it failed.
fn add(bench: &Bench, path: &std::path::Path) -> Result<Index, String> {
    bench.workers.run(Effect::AddIndex(path.to_owned()), None);
    let mut latest = None;
    loop {
        match bench.next() {
            Action::Opening(OpeningAction::Added(so_far)) => latest = Some(*so_far),
            Action::Opening(OpeningAction::AddedAll) => {
                return Ok(latest.expect("progress comes before the end"));
            }
            Action::Opening(OpeningAction::Failed(why)) => return Err(why),
            other => panic!("unexpected {other:?}"),
        }
    }
}

/// Shows WP-03.
#[test]
fn an_added_exports_files_are_named_apart_and_both_exports_are_read() {
    let first = folder_of(&series_files(THICK_SCAN, 1, 30, 4));
    let later = folder_of(&later_files());
    let bench = Bench::with_budget(64 * ONE);
    let open = bench.index(first.path()).expect("indexes");
    let added = add(&bench, later.path()).expect("is added");
    let entry = &added.series[0].slices[0].entry;
    assert!(entry.starts_with('\u{0}'), "named apart: {entry:?}");
    assert!(entry.ends_with("S1/I0000.dcm"), "{entry:?}");
    let joined = open.joined(&added);
    assert_eq!(joined.series.len(), 2);
    assert_eq!(
        joined.series[0].slices[0].entry, open.series[0].slices[0].entry,
        "the first export's names do not change"
    );
    for series in [THICK_SCAN, "1.2.3.20"] {
        let wanted = Effect::RequestFrames {
            series: id(series),
            around: 3,
        };
        bench.workers.run(wanted, Some(&joined));
        bench.until(|bench| bench.cached(series, 3).is_some());
    }
    let failed = bench.drain();
    let failed = failed
        .iter()
        .filter(|said| matches!(said, Action::FrameFailed { .. }));
    assert_eq!(failed.count(), 0);
    let thick = bench.cached(THICK_SCAN, 3).expect("decoded");
    let other = bench.cached("1.2.3.20", 3).expect("decoded");
    assert!(!Arc::ptr_eq(&thick, &other));
}

/// Shows WP-04.
#[test]
fn opening_another_export_leaves_an_add_behind_and_nothing_of_it_is_read() {
    let first = folder_of(&series_files(THICK_SCAN, 1, 30, 4));
    let later = folder_of(&later_files());
    let bench = Bench::with_budget(64 * ONE);
    bench.index(first.path()).expect("indexes");
    let export = bench.workers.shared.early.exports.load(Ordering::SeqCst);
    // Another export is opened before the add has been read through.
    bench.workers.shared.begin_reading();
    bench
        .workers
        .shared
        .add_source(later.path(), export, added_prefix_of(1));
    assert!(
        bench.drain().is_empty(),
        "nothing is said of an add left behind"
    );
    assert!(
        lock(&bench.workers.shared.source).is_none(),
        "nothing was joined"
    );
}

/// Shows WP-04.
#[test]
fn an_export_that_cannot_be_added_says_why_and_the_open_one_is_read_as_before() {
    let first = folder_of(&series_files(THICK_SCAN, 1, 30, 4));
    let empty = tempfile::tempdir().expect("a folder");
    let bench = Bench::with_budget(64 * ONE);
    let open = bench.index(first.path()).expect("indexes");
    let why = add(&bench, empty.path()).expect_err("holds no images");
    assert!(why.starts_with("No images were found"), "{why}");
    let reports = bench.frames(&open, THICK_SCAN, 0, 1);
    assert!(
        matches!(&reports[..], [Action::FrameReady { .. }]),
        "{reports:?}"
    );
    assert_eq!(id(THICK_SCAN), open.series[0].info.id);
}

fn added_prefix_of(number: u64) -> String {
    volsa_dicom::added_prefix(number)
}
