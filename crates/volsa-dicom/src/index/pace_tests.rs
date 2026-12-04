//! Indexing a made-up export of a few thousand files says its progress by the clock, about ten
//! times a second, and ends on the index it always gave.

use std::time::{Duration, Instant};

use super::tests::stack;
use super::*;
use crate::testkit::{MemorySource, SliceOptions};

/// Three made-up series of a thousand slices each.
fn three_thousand_files() -> Vec<(String, Vec<u8>)> {
    let series = |number: i32| {
        let base = SliceOptions {
            series_uid: format!("1.2.826.0.1.3680043.9.9999.3.{number}"),
            series_number: number,
            ..SliceOptions::default()
        };
        stack(1000, 1.5, &base)
    };
    [series(31), series(32), series(33)].concat()
}

/// Shows NV-09.
#[test]
fn a_few_thousand_headers_are_reported_by_the_clock_and_indexed_as_before() {
    let files = three_thousand_files();
    // As it was: a report for each new series and for every 32nd file.
    let mut before = 0_usize;
    let mut count = |_: Index| before += 1;
    let every = pace::Pace::every();
    let as_before =
        index_at(&mut MemorySource::new(files.clone()), &mut count, every).expect("indexes");
    assert!(before >= 3000 / REPORT_EVERY, "{before} reports before");

    let (mut reports, mut last) = (0_u128, None);
    let mut keep = |so_far: Index| {
        reports += 1;
        last = Some(so_far);
    };
    let started = Instant::now();
    let paced = index(&mut MemorySource::new(files), &mut keep).expect("indexes");
    let took = started.elapsed();
    assert_eq!(paced, as_before, "the same index");
    assert_eq!(
        last.as_ref(),
        Some(&paced),
        "and the last report is the index"
    );
    // The first at once, the last at the end, and between them one a tenth of a second at
    // most: however long this machine took, no more than that.
    let most = 2 + took.as_millis() / REPORT_APART.as_millis();
    assert!(reports <= most, "{reports} reports in {took:?}");
    assert!(reports >= 2, "the first and the last");
    assert_eq!(REPORT_APART, Duration::from_millis(100));
}
