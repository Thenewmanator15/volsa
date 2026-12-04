//! The series an index names as read first can be decoded while the rest of its export is
//! still being read, it alone, and is let go of whole if it turns out to hold more.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use volsa_dicom::{Index, open_source};

use super::Reading;
use crate::action::{Action, Effect};
use crate::cache::FrameCache;
use crate::opening::OpeningAction;
use crate::testing::{FINE_SCAN, THICK_SCAN, id, indexed, series_files, three_series_files};
use crate::worker::tests::{Bench, ONE, folder_of};
use crate::worker::{Shared, Workers, lock};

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

/// Shows BL-07.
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

/// Shows BL-12.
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

/// Shows BL-12.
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

/// Shows BL-11.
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

/// Shows BL-07.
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

/// Shows BL-11.
#[test]
fn what_is_said_of_an_exports_index_carries_the_number_of_that_export() {
    let (sender, reports) = std::sync::mpsc::channel();
    let cache = Arc::new(Mutex::new(FrameCache::new(100 * ONE)));
    let workers = Workers::new(sender, cache, Arc::default(), None, None);
    // Two exports, one after the other: a few made-up files, then a folder that is not there.
    let folder = folder_of(&series_files(THICK_SCAN, 1, 4, 4));
    let missing = folder.path().join("not-there");
    for (export, path) in [(1, folder.path().to_owned()), (2, missing)] {
        workers.run(Effect::StartIndex(path), None);
        loop {
            let patience = std::time::Duration::from_secs(60);
            let report = reports.recv_timeout(patience).expect("a worker reports");
            let Action::Opening(OpeningAction::Of { opened, said }) = report else {
                panic!("not marked as an export's: {report:?}");
            };
            assert_eq!(opened, export);
            match *said {
                Action::IndexProgress(_) => {}
                Action::IndexDone => break assert_eq!(export, 1),
                Action::Opening(OpeningAction::Failed(_)) => break assert_eq!(export, 2),
                other => panic!("unexpected {other:?}"),
            }
        }
    }
}

/// Shows BL-07.
#[test]
fn a_file_of_the_series_read_first_can_be_read_at_every_moment_as_the_reading_ends() {
    use std::sync::atomic::{AtomicBool, AtomicU32};

    let folder = folder_of(&three_series_files());
    let bench = Bench::with_budget(100 * ONE);
    let shared = &bench.workers.shared;
    let fine = a_file_of(&fine_first(), FINE_SCAN);
    // Many times over: workers read the file again and again while the reading ends, as
    // the threads building a volume do. The source takes the place of what was read early
    // in one step, so the file is never found to be in neither.
    for round in 0..300 {
        let mut reading = being_read(&bench, folder.path());
        watched(shared, &fine_first(), &mut reading).expect("named as read first");
        let (reads, ended) = (AtomicU32::new(0), AtomicBool::new(false));
        let readable = || shared.can_read(&fine) && shared.read_entry(&fine).is_some();
        let read_on = || {
            let mut always = true;
            while always && !ended.load(Ordering::SeqCst) {
                always = readable();
                reads.fetch_add(1, Ordering::SeqCst);
            }
            always && readable()
        };
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..4).map(|_| scope.spawn(read_on)).collect();
            while reads.load(Ordering::SeqCst) < 8 + round % 5 {
                std::thread::yield_now();
            }
            let source = open_source(folder.path()).expect("opens");
            assert!(shared.end_reading(&reading, Some(source)));
            ended.store(true, Ordering::SeqCst);
            for worker in workers {
                assert!(worker.join().expect("it reads"), "round {round}");
            }
        });
    }
}
