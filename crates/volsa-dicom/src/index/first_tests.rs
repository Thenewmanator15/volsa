//! The likely most detailed series of an export is found from a few files, read first and
//! named; every file is still read once, and the finished index is the one it always was.

use std::sync::{Arc, Mutex};

use volsa_core::{SeriesId, VolsaError};

use super::first::{MOST_EDGE_READS, MOST_SCOUTS};
use super::*;
use crate::source::Entry;
use crate::testkit::{
    EnhancedFrame, EnhancedOptions, MemorySource, SliceOptions, classic_slice, enhanced_series,
};

/// A source in memory that says its names and gives readers of its own, as a folder and a
/// zip do, and notes every file it hands over, whichever reader hands it. A name in `gone`
/// is said to be there and cannot be read.
#[derive(Clone)]
pub(super) struct Noting {
    files: Arc<Vec<(String, Vec<u8>)>>,
    handed: Arc<Mutex<Vec<String>>>,
    gone: Option<String>,
}

impl Noting {
    pub(super) fn new(mut files: Vec<(String, Vec<u8>)>) -> Self {
        files.sort();
        Self {
            files: Arc::new(files),
            handed: Arc::default(),
            gone: None,
        }
    }

    /// The names handed over so far, in the order they were.
    fn handed(&self) -> Vec<String> {
        self.handed.lock().expect("not poisoned").clone()
    }
}

impl SeriesSource for Noting {
    fn entries(&mut self) -> Box<dyn Iterator<Item = Result<Entry, VolsaError>> + '_> {
        Box::new(self.files.iter().map(|(name, bytes)| {
            self.handed.lock().expect("not poisoned").push(name.clone());
            Ok(Entry {
                name: name.clone(),
                bytes: bytes.clone(),
            })
        }))
    }

    fn read(&mut self, name: &str) -> Result<Vec<u8>, VolsaError> {
        let found = self.files.iter().find(|(known, _)| known == name);
        found
            .map(|(_, bytes)| bytes.clone())
            .ok_or_else(|| VolsaError::MissingEntry(name.to_owned()))
    }

    fn names(&mut self) -> Option<Vec<String>> {
        Some(self.files.iter().map(|(name, _)| name.clone()).collect())
    }

    fn visit_these(
        &mut self,
        names: &[String],
        visit: &mut dyn FnMut(&str, &mut dyn std::io::Read) -> Result<(), VolsaError>,
    ) -> Result<(), VolsaError> {
        for name in names {
            let found = self.files.iter().find(|(known, _)| known == name);
            let found = found.filter(|(name, _)| self.gone.as_ref() != Some(name));
            let (name, bytes) = found.ok_or_else(|| VolsaError::MissingEntry(name.clone()))?;
            self.handed.lock().expect("not poisoned").push(name.clone());
            visit(name, &mut bytes.as_slice())?;
        }
        Ok(())
    }

    fn another_reader(&self) -> Option<Box<dyn SeriesSource>> {
        Some(Box::new(self.clone()))
    }
}

/// The identifier of the made-up series numbered `number`.
fn uid(number: i32) -> String {
    format!("1.2.826.0.1.3680043.9.9999.5.{number}")
}

/// The files of a made-up series: `slices` images of `side` by `side`, 2 mm apart.
fn series(number: i32, slices: i32, side: u16) -> Vec<Vec<u8>> {
    let image = |place: i32| {
        classic_slice(&SliceOptions {
            series_uid: uid(number),
            series_number: number,
            instance_number: place + 1,
            rows: side,
            cols: side,
            stored: vec![0; usize::from(side) * usize::from(side)],
            position: Some([0.0, 0.0, f64::from(place) * 2.0]),
            ..SliceOptions::default()
        })
    };
    (0..slices).map(image).collect()
}

/// How a made-up export is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layout {
    /// A folder for each series.
    Folders,
    /// Every file in one folder, numbered through.
    Flat,
}

/// A made-up export of the series given as (number, slices, side), laid out one way.
fn export(of: &[(i32, i32, u16)], layout: Layout) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for (number, slices, side) in of {
        for (place, bytes) in series(*number, *slices, *side).into_iter().enumerate() {
            let name = match layout {
                Layout::Folders => format!("DICOM/S{number:03}/I{place:05}"),
                Layout::Flat => format!("DICOM/IM{:06}", files.len()),
            };
            files.push((name, bytes));
        }
    }
    files
}

/// Eleven small series and, among them, one plainly the most detailed: number 6.
fn a_disc() -> Vec<(i32, i32, u16)> {
    let mut of: Vec<(i32, i32, u16)> = (1..=12).map(|number| (number, 48, 8)).collect();
    of[5] = (6, 120, 16);
    of
}

/// The reports made while indexing `source`, and the finished index.
fn reports_of(source: &mut dyn SeriesSource) -> (Vec<Index>, Index) {
    let mut reports = Vec::new();
    let every = pace::Pace::every();
    let found = index_at(source, &mut |so_far| reports.push(so_far), every).expect("indexes");
    (reports, found)
}

/// Shows BL-01 and BL-02.
#[test]
fn the_most_detailed_series_is_read_first_and_named_once_it_is_whole() {
    for layout in [Layout::Folders, Layout::Flat] {
        let files = export(&a_disc(), layout);
        let in_turn = index(&mut MemorySource::new(files.clone()), &mut |_| {}).expect("indexes");
        let (reports, found) = reports_of(&mut Noting::new(files));
        assert_eq!(
            found, in_turn,
            "{layout:?}: the index reading in turn gives"
        );
        assert_eq!(
            found.read_first, None,
            "{layout:?}: not in the finished index"
        );
        assert_eq!(reports.last(), Some(&found), "{layout:?}");
        let first = reports.first().expect("a report");
        assert_eq!(first.read_first, Some(SeriesId(uid(6))), "{layout:?}");
        let naming = reports.iter().filter(|report| report.read_first.is_some());
        assert_eq!(naming.count(), 1, "{layout:?}: named once");
        // Named when all of it has been read: it is listed then as it is at the end.
        let listed = |index: &Index| {
            let it = index
                .series
                .iter()
                .find(|series| series.info.id.0 == uid(6));
            it.cloned().expect("listed")
        };
        assert_eq!(listed(first), listed(&found), "{layout:?}");
        assert_eq!(listed(first).info.slices, 120);
        // And every series a scout met is listed in that first report, if with one image.
        let met = if layout == Layout::Folders { 12 } else { 1 };
        assert!(
            first.series.len() >= met,
            "{layout:?}: {}",
            first.series.len()
        );
    }
}

/// Shows BL-03.
#[test]
fn few_files_are_read_before_the_series_read_first_however_large_the_export() {
    // Sixty series in one folder of 2,400 files, and the same in a folder each.
    let mut of: Vec<(i32, i32, u16)> = (1..=60).map(|number| (number, 38, 8)).collect();
    of[40] = (41, 158, 16);
    for layout in [Layout::Flat, Layout::Folders] {
        let files = export(&of, layout);
        assert_eq!(files.len(), 2400);
        let mut source = Noting::new(files);
        let watched = source.clone();
        let mut before_the_first = None;
        let mut note = |so_far: Index| {
            if so_far.read_first.is_some() {
                before_the_first = Some((watched.handed(), so_far));
            }
        };
        index_at(&mut source, &mut note, pace::Pace::every()).expect("indexes");
        let (handed, first) = before_the_first.expect("a series was read first");
        assert_eq!(first.read_first, Some(SeriesId(uid(41))), "{layout:?}");
        let of_it = first
            .series
            .iter()
            .find(|series| series.info.id.0 == uid(41));
        let listed = of_it.expect("listed");
        let its_files: Vec<&str> = listed.slices.iter().map(|s| s.entry.as_str()).collect();
        assert_eq!(its_files.len(), 158);
        let others = handed
            .iter()
            .filter(|name| !its_files.contains(&name.as_str()));
        let others = others.count();
        assert!(
            others <= MOST_SCOUTS + 2 * MOST_EDGE_READS,
            "{layout:?}: {others} other files read first"
        );
        assert!(others >= 1, "{layout:?}: it was found by looking");
    }
}

/// Shows BL-04.
#[test]
fn every_file_is_read_once_scouts_and_all() {
    for layout in [Layout::Folders, Layout::Flat] {
        let mut of = a_disc();
        // Enough files in one folder for it to be scouted through.
        of.extend((13..=24).map(|number| (number, 30, 8)));
        let files = export(&of, layout);
        let count = files.len();
        let mut source = Noting::new(files);
        let found = index(&mut source, &mut |_| {}).expect("indexes");
        let mut handed = source.handed();
        assert_eq!(handed.len(), count, "{layout:?}: as many reads as files");
        handed.sort();
        handed.dedup();
        assert_eq!(handed.len(), count, "{layout:?}: no file twice");
        let listed: usize = found.series.iter().map(|series| series.slices.len()).sum();
        assert_eq!(listed, count, "{layout:?}: every file is in the index");
    }
}

/// Shows BL-05.
#[test]
fn a_source_that_cannot_say_its_names_is_read_in_turn_and_names_no_series() {
    let files = export(&a_disc(), Layout::Folders);
    let (reports, found) = reports_of(&mut MemorySource::new(files));
    assert!(
        reports.len() > 12,
        "a report for each new series, as before"
    );
    assert!(reports.iter().all(|report| report.read_first.is_none()));
    // In name order: the first report holds the first file's series alone.
    let first = reports.first().expect("a report");
    assert_eq!(first.series.len(), 1);
    assert_eq!(first.series[0].info.id.0, uid(1));
    assert_eq!(found.series.len(), 12);
}

/// Shows BL-05.
#[test]
fn a_small_export_is_read_in_turn_as_before() {
    let files = export(&[(1, 20, 8), (2, 30, 16)], Layout::Folders);
    let mut source = Noting::new(files);
    let (reports, found) = reports_of(&mut source);
    assert!(reports.iter().all(|report| report.read_first.is_none()));
    assert_eq!(found.series.len(), 2);
    let handed = source.handed();
    let mut sorted = handed.clone();
    sorted.sort();
    assert_eq!(handed, sorted, "read in name order");
}

/// Shows BL-02.
#[test]
fn a_series_whose_files_do_not_lie_together_is_not_named() {
    // Two series of 300 dealt out file by file into one folder: no stretch is one series.
    let (a, b) = (series(1, 300, 16), series(2, 300, 8));
    let dealt = a.into_iter().zip(b).flat_map(|(a, b)| [a, b]);
    let files: Vec<(String, Vec<u8>)> = dealt
        .enumerate()
        .map(|(at, bytes)| (format!("DICOM/IM{at:06}"), bytes))
        .collect();
    let in_turn = index(&mut MemorySource::new(files.clone()), &mut |_| {}).expect("indexes");
    let (reports, found) = reports_of(&mut Noting::new(files));
    assert_eq!(found, in_turn);
    assert!(
        reports.iter().all(|report| report.read_first.is_none()),
        "a part of a series is never named as read whole"
    );
}

/// Shows BL-02.
#[test]
fn a_file_of_many_frames_found_by_a_scout_is_named_without_more_reading() {
    let frames = (0..90).map(|i| EnhancedFrame::at([0.0, 0.0, f64::from(i) * 1.5]));
    let whole = enhanced_series(&EnhancedOptions {
        common: SliceOptions {
            series_uid: uid(77),
            series_number: 77,
            rows: 32,
            cols: 32,
            ..SliceOptions::default()
        },
        frames: frames.collect(),
    });
    let mut files = export(&a_disc(), Layout::Folders);
    files.push(("DICOM/S077/WHOLE".to_owned(), whole));
    let (reports, found) = reports_of(&mut Noting::new(files));
    let first = reports.first().expect("a report");
    let named = first.read_first.clone().expect("named");
    assert!(named.0.starts_with(&uid(77)), "{named:?}");
    let listed = found.series.iter().find(|series| series.info.id == named);
    assert_eq!(listed.expect("in the finished index").info.slices, 90);
    assert!(first.series.len() <= 13, "only the scouts had been read");
}

/// Shows BL-06.
#[test]
fn a_file_that_cannot_be_read_ends_the_index_with_its_error() {
    let files = export(&a_disc(), Layout::Folders);
    for gone in [3, files.len() / 3, files.len() - 2] {
        let mut source = Noting::new(files.clone());
        source.gone = files.get(gone).map(|(name, _)| name.clone());
        let read = index(&mut source, &mut |_| {});
        assert!(matches!(read, Err(VolsaError::MissingEntry(_))), "{read:?}");
    }
}
