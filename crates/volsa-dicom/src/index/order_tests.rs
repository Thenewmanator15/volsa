//! The finished index is the same whatever order the files were read in.

use volsa_core::VolsaError;

use super::reading_tests::made_up_study;
use super::tests::stack;
use super::*;
use crate::source::Entry;
use crate::testkit::{ScanTags, SliceOptions, classic_slice};

/// A source that hands its files over in the order it was given them, whatever their names.
struct AsGiven(Vec<(String, Vec<u8>)>);

impl SeriesSource for AsGiven {
    fn entries(&mut self) -> Box<dyn Iterator<Item = Result<Entry, VolsaError>> + '_> {
        Box::new(self.0.iter().map(|(name, bytes)| {
            Ok(Entry {
                name: name.clone(),
                bytes: bytes.clone(),
            })
        }))
    }

    fn read(&mut self, name: &str) -> Result<Vec<u8>, VolsaError> {
        let found = self.0.iter().find(|(known, _)| known == name);
        found
            .map(|(_, bytes)| bytes.clone())
            .ok_or_else(|| VolsaError::MissingEntry(name.to_owned()))
    }
}

/// A made-up series of two echoes at each of twelve positions, each image described a little
/// differently, so that which header a series is described from shows.
fn two_echoes() -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for place in 0..12 {
        for (volume, echo_ms) in [(0, 12.5), (1, 80.0)] {
            let options = SliceOptions {
                series_uid: "1.2.826.0.1.3680043.9.9999.4.7".to_owned(),
                series_number: 7,
                series_description: format!("made up, image {place} of echo {volume}"),
                instance_number: place * 2 + volume + 1,
                position: Some([0.0, 0.0, f64::from(place) * 4.0]),
                scan: ScanTags {
                    echo_ms: Some(echo_ms),
                    ..ScanTags::default()
                },
                ..SliceOptions::default()
            };
            let name = format!("ECHOES/E{:03}", (place * 2 + volume) * 37 % 101);
            files.push((name, classic_slice(&options)));
        }
    }
    files
}

/// A made-up series with no positions, whose slices are ordered by their numbers and names.
fn unplaced() -> Vec<(String, Vec<u8>)> {
    let image = |number: i32| {
        let options = SliceOptions {
            series_uid: "1.2.826.0.1.3680043.9.9999.4.8".to_owned(),
            series_number: 8,
            series_description: format!("made up, unplaced {number}"),
            instance_number: number % 3,
            position: None,
            ..SliceOptions::default()
        };
        (format!("LOOSE/U{number:02}"), classic_slice(&options))
    };
    (0..9).map(image).collect()
}

/// A made-up export with every kind of thing an index holds.
fn export() -> Vec<(String, Vec<u8>)> {
    let second = SliceOptions {
        series_uid: "1.2.826.0.1.3680043.9.9999.4.2".to_owned(),
        series_number: 2,
        series_description: "made up, second".to_owned(),
        ..SliceOptions::default()
    };
    let mut files = made_up_study();
    files.extend(stack(25, 3.0, &second));
    files.extend(two_echoes());
    files.extend(unplaced());
    files.sort();
    files
}

/// `files` in an order that is neither that of their names nor its reverse, the same each
/// time.
fn shuffled(mut files: Vec<(String, Vec<u8>)>, mut seed: u64) -> Vec<(String, Vec<u8>)> {
    for last in (1..files.len()).rev() {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let other = usize::try_from(seed >> 33).expect("fits") % (last + 1);
        files.swap(last, other);
    }
    files
}

/// Shows BL-01.
#[test]
fn the_finished_index_does_not_depend_on_the_order_the_files_were_read_in() {
    let in_name_order = export();
    let expected = index(&mut AsGiven(in_name_order.clone()), &mut |_| {}).expect("indexes");
    assert!(expected.series.len() >= 6, "{}", expected.series.len());
    assert_eq!(expected.skipped.len(), 2);
    let reversed: Vec<_> = in_name_order.iter().rev().cloned().collect();
    let orders = [
        ("reversed", reversed),
        ("shuffled", shuffled(in_name_order.clone(), 7)),
        ("shuffled again", shuffled(in_name_order, 2026)),
    ];
    for (how, files) in orders {
        let found = index(&mut AsGiven(files), &mut |_| {}).expect("indexes");
        assert_eq!(found, expected, "read {how}");
    }
}
