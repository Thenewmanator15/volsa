//! Joining the index of an added export to the one open.

use super::tests::{indexed, stack};
use crate::testkit::SliceOptions;

/// A made-up study on `date`, with one series of `count` slices numbered `number`.
fn study(uid: &str, date: &str, number: i32, count: i32) -> Vec<(String, Vec<u8>)> {
    let base = SliceOptions {
        study_uid: format!("1.2.826.0.1.3680043.9.9999.{uid}"),
        study_date: Some(date.to_owned()),
        series_uid: format!("1.2.826.0.1.3680043.9.9999.{uid}.{number}"),
        series_number: number,
        ..SliceOptions::default()
    };
    stack(count, 2.0, &base)
}

fn prefixed(files: Vec<(String, Vec<u8>)>, prefix: &str) -> Vec<(String, Vec<u8>)> {
    files
        .into_iter()
        .map(|(name, bytes)| (format!("{prefix}{name}"), bytes))
        .collect()
}

/// Shows WP-02.
#[test]
fn an_added_export_is_listed_as_one_export_of_both_would_be() {
    let later = study("20", "20240303", 1, 12);
    let earlier = prefixed(study("10", "20190202", 3, 11), "\u{0}2/");
    let joined = indexed(later.clone()).joined(&indexed(earlier.clone()));
    let mut both = later;
    both.extend(earlier);
    assert_eq!(joined, indexed(both), "as if one export held both");
    let dates: Vec<_> = joined.studies.iter().map(|s| s.date.as_deref()).collect();
    assert_eq!(dates, [Some("20190202"), Some("20240303")], "by date");
    assert_eq!(joined.read_first, None);
}

/// Shows WP-02.
#[test]
fn a_study_in_both_holds_the_series_of_both_and_a_series_is_never_listed_twice() {
    let first = indexed(study("30", "20210505", 2, 10));
    let mut more = study("30", "20210505", 1, 10);
    more.extend(study("30", "20210505", 2, 10));
    let added = indexed(prefixed(more, "\u{0}2/"));
    let joined = first.joined(&added);
    assert_eq!(joined.studies.len(), 1);
    let numbers: Vec<_> = joined.series.iter().map(|s| s.info.number).collect();
    assert_eq!(
        numbers,
        [1, 2],
        "series 2 is listed once, from the first export"
    );
    let entry = &joined.series[1].slices[0].entry;
    assert!(
        !entry.starts_with('\u{0}'),
        "the first export's own: {entry}"
    );
    let listed: Vec<_> = joined.studies[0].series.iter().map(|s| s.number).collect();
    assert_eq!(listed, [1, 2]);
    assert_eq!(
        first.joined(&first),
        first,
        "an export added twice adds nothing"
    );
}
