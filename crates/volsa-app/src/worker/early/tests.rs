//! The series an index names as read first can be decoded while the rest of its export is
//! still being read, it alone, and is let go of whole if it turns out to hold more.

use std::sync::atomic::Ordering;

use volsa_dicom::{Index, open_source};

use super::Reading;
use crate::action::{Action, Effect};
use crate::opening::OpeningAction;
use crate::testing::{FINE_SCAN, THICK_SCAN, id, indexed, series_files, three_series_files};
use crate::worker::tests::{Bench, ONE, folder_of};
use crate::worker::{Shared, lock};

/// An export of the three made-up series being read, as its indexing thread knows it: with
/// a reader to spare, and no source kept yet.
fn being_read(bench: &Bench, folder: &std::path::Path) -> Reading {
    let shared = &bench.workers.shared;
    let mut reading = shared.begin_reading();
    reading.spare = open_source(folder).expect("opens").another_reader();
    assert!(reading.spare.is_some(), "a folder gives readers of its own");
    reading
}

/// What has been read when the 64-slice series was read first: it alone, and named.
fn fine_first() -> Index {
    let mut so_far = indexed(series_files(FINE_SCAN, 2, 64, 8));
    so_far.read_first = Some(id(FINE_SCAN));
    so_far
}

fn a_file_of(index: &Index, series: &str) -> String {
    let listed = index.series.iter().find(|s| s.info.id == id(series));
    listed.expect("listed").slices[0].entry.clone()
}

fn watched(shared: &Shared, so_far: &Index, reading: &mut Reading) -> Option<OpeningAction> {
    shared.watch(so_far, reading)
}

#[test]
fn the_series_read_first_can_be_read_before_the_export_is_read_through_and_no_other() {
    let files = three_series_files();
    let folder = folder_of(&files);
    let bench = Bench::with_budget(100 * ONE);
    let shared = &bench.workers.shared;
    let mut reading = being_read(&bench, folder.path());
    let whole = indexed(files);
    let (fine, thick) = (a_file_of(&whole, FINE_SCAN), a_file_of(&whole, THICK_SCAN));
    assert!(!shared.can_read(&fine), "nothing before a series is named");
    assert!(shared.read_entry(&fine).is_none());

    let so_far = fine_first();
    let said = watched(shared, &so_far, &mut reading);
    let (opened, series) = (reading.export, id(FINE_SCAN));
    assert_eq!(said, Some(OpeningAction::ReadFirst { opened, series }));
    assert!(lock(&shared.source).is_none(), "no source is kept yet");
    assert!(shared.can_read(&fine));
    let bytes = shared.read_entry(&fine).expect("readable").expect("reads");
    let on_disc = std::fs::read(folder.path().join(&fine)).expect("there");
    assert_eq!(bytes, on_disc);
    assert!(!shared.can_read(&thick), "a file of another series");
    assert!(shared.read_entry(&thick).is_none());

    // Its slices are decoded as any are, and a slice of another series is not.
    let reports = bench.frames(&so_far, FINE_SCAN, 32, 1);
    assert!(
        matches!(&reports[0], Action::FrameReady { series, slice: 32, .. } if *series == id(FINE_SCAN)),
        "{:?}",
        reports[0]
    );
    let other = Effect::RequestFrames {
        series: id(THICK_SCAN),
        around: 3,
    };
    bench.workers.run(other, Some(&whole));
    bench.until(|bench| bench.cached(FINE_SCAN, 33).is_some());
    assert!(bench.cached(THICK_SCAN, 3).is_none());
}

#[test]
fn a_report_that_lists_the_series_as_before_changes_nothing_and_names_nothing_again() {
    let files = three_series_files();
    let folder = folder_of(&files);
    let bench = Bench::with_budget(100 * ONE);
    let shared = &bench.workers.shared;
    let mut reading = being_read(&bench, folder.path());
    assert!(watched(shared, &fine_first(), &mut reading).is_some());
    let whole = indexed(files);
    let before = shared.opened.load(Ordering::SeqCst);
    assert_eq!(watched(shared, &whole, &mut reading), None);
    assert_eq!(shared.opened.load(Ordering::SeqCst), before);
    assert!(shared.can_read(&a_file_of(&whole, FINE_SCAN)));
    // A second naming, were there one, would not take the place of the first.
    assert_eq!(watched(shared, &fine_first(), &mut reading), None);
}

#[test]
fn a_series_that_turns_out_to_hold_more_is_let_go_of_with_all_that_was_made_of_it() {
    let files = three_series_files();
    let folder = folder_of(&files);
    let bench = Bench::with_budget(100 * ONE);
    let shared = &bench.workers.shared;
    let mut reading = being_read(&bench, folder.path());
    // Named when only its first forty slices had been read.
    let mut part = indexed(series_files(FINE_SCAN, 2, 40, 8));
    part.read_first = Some(id(FINE_SCAN));
    assert!(watched(shared, &part, &mut reading).is_some());
    let reports = bench.frames(&part, FINE_SCAN, 20, 1);
    assert!(
        matches!(reports[0], Action::FrameReady { .. }),
        "{reports:?}"
    );
    bench.until(|bench| bench.cached(FINE_SCAN, 21).is_some());

    let whole = indexed(files);
    let before = shared.opened.load(Ordering::SeqCst);
    let said = watched(shared, &whole, &mut reading);
    let opened = reading.export;
    assert_eq!(said, Some(OpeningAction::LetGo { opened }));
    assert_eq!(
        shared.opened.load(Ordering::SeqCst),
        before + 1,
        "work under way stops"
    );
    assert_eq!(reading.opened, before + 1, "and this reading goes on");
    assert!(shared.reading(&reading));
    assert!(shared.is_reading(reading.export));
    assert!(
        bench.cached(FINE_SCAN, 20).is_none(),
        "its slices are dropped"
    );
    let fine = a_file_of(&whole, FINE_SCAN);
    assert!(!shared.can_read(&fine), "and nothing more of it is read");
    // Nothing is named again for this export, and nothing asked for is decoded.
    assert_eq!(watched(shared, &fine_first(), &mut reading), None);
    // What was said of slices decoded before it was let go of is set aside first.
    let _ = bench.drain();
    let again = Effect::RequestFrames {
        series: id(FINE_SCAN),
        around: 20,
    };
    bench.workers.run(again, Some(&whole));
    assert!(bench.is_quiet());
    assert!(bench.cached(FINE_SCAN, 20).is_none());
}

#[test]
fn what_an_export_that_is_no_longer_being_read_names_is_not_made_readable() {
    let files = three_series_files();
    let folder = folder_of(&files);
    let bench = Bench::with_budget(100 * ONE);
    let shared = &bench.workers.shared;
    let mut first = being_read(&bench, folder.path());
    let second = being_read(&bench, folder.path());
    assert_eq!(watched(shared, &fine_first(), &mut first), None);
    assert!(!shared.can_read(&a_file_of(&fine_first(), FINE_SCAN)));
    assert!(!shared.is_reading(first.export) && shared.is_reading(second.export));
}

#[test]
fn an_export_opened_on_disc_names_its_most_detailed_series_before_it_is_done() {
    // 124 files in a folder each: enough for the series to be sought out and read first.
    let files = [
        series_files(THICK_SCAN, 1, 60, 4),
        series_files(FINE_SCAN, 2, 64, 8),
    ]
    .concat();
    let folder = folder_of(&files);
    let bench = Bench::with_budget(100 * ONE);
    let path = folder.path().to_owned();
    bench.workers.run(Effect::StartIndex(path), None);
    let mut said = Vec::new();
    loop {
        match bench.next() {
            Action::IndexDone => break,
            Action::IndexProgress(so_far) => said.push(so_far.read_first.map(|_| "named")),
            Action::Opening(OpeningAction::ReadFirst { opened, series }) => {
                assert_eq!((opened, series), (1, id(FINE_SCAN)));
                said.push(Some("readable"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(said[..2], [Some("named"), Some("readable")], "{said:?}");
    assert_eq!(said.iter().flatten().count(), 2, "{said:?}");
    assert!(
        lock(&bench.workers.shared.source).is_some(),
        "kept for decoding"
    );
    assert!(lock(&bench.workers.shared.early.held).is_none());
}
