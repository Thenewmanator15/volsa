//! Reading the series an index names as read first, while the rest of its export is still
//! being read: so that it can be shown before the reading ends.
//!
//! Until an export has been read through, no source is kept for decoding. For that time the
//! one series that was read whole is read through a reader of its own, by the names of its
//! files and no others. Should a later report list the series differently, it held more than
//! was read: everything decoded or built from it is let go at once, as if the export were
//! opened afresh, and nothing more of it is read until the reading ends.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use volsa_core::SeriesId;
use volsa_dicom::{Index, SeriesSource, SliceRef};

use super::{Shared, lock};
use crate::action::Action;
use crate::opening::OpeningAction;

/// The series that can be read while its export is still being indexed.
pub(super) struct Early {
    series: SeriesId,
    /// Its slices, as the report that named it listed them.
    slices: Vec<SliceRef>,
    /// What its files are read through.
    reader: Box<dyn SeriesSource>,
}

/// What the workers keep of reading a series early.
#[derive(Default)]
pub(super) struct Kit {
    /// How many exports have been opened, as the state counts them.
    pub(super) exports: AtomicU64,
    /// The series that can be read now, while its export is being read.
    held: Mutex<Option<Early>>,
    /// How many exports have been added to one open: each added export's files are named
    /// with its number.
    pub(super) added: AtomicU64,
}

/// One export being indexed, as its indexing thread knows it.
pub(super) struct Reading {
    /// Which export it is, as the state counts them.
    pub(super) export: u64,
    /// The count of [`Shared::opened`] it works under, which letting go moves on.
    pub(super) opened: u64,
    /// A reader to read the series read first through, until it is handed over.
    pub(super) spare: Option<Box<dyn SeriesSource>>,
}

impl Shared {
    /// Begin on another export. Everything belonging to the one before is dropped at once;
    /// work still running for it finds itself out of date and stops.
    pub(super) fn begin_reading(&self) -> Reading {
        let opened = self.opened.fetch_add(1, Ordering::SeqCst) + 1;
        let export = self.early.exports.fetch_add(1, Ordering::SeqCst) + 1;
        *lock(&self.source) = None;
        self.end_early();
        self.forget_the_export();
        Reading {
            export,
            opened,
            spare: None,
        }
    }

    /// Whether the `export`th export opened is the one open, or being read, now.
    pub(super) fn is_reading(&self, export: u64) -> bool {
        self.early.exports.load(Ordering::SeqCst) == export
    }

    /// Whether an export is still the one being read.
    pub(super) fn reading(&self, reading: &Reading) -> bool {
        self.opened.load(Ordering::SeqCst) == reading.opened
    }

    /// Look at a report of the index so far, before it is handed on. The series it names as
    /// read first becomes readable; a series made readable earlier that it lists differently,
    /// or not at all, is let go of. What to say of it after the report.
    pub(super) fn watch(&self, so_far: &Index, reading: &mut Reading) -> Option<OpeningAction> {
        let listed = |series: &SeriesId| {
            let found = so_far.series.iter().find(|s| s.info.id == *series);
            found.map(|listed| &listed.slices)
        };
        let mut early = lock(&self.early.held);
        // Checked with the lock held, so that an export opened meanwhile is not given this.
        if !self.reading(reading) {
            return None;
        }
        if let Some(held) = early.as_ref() {
            if listed(&held.series) == Some(&held.slices) {
                return None;
            }
            *early = None;
            drop(early);
            return self.let_go(reading);
        }
        let series = so_far.read_first.clone()?;
        let slices = listed(&series)?.clone();
        let reader = reading.spare.take()?;
        *early = Some(Early {
            series: series.clone(),
            slices,
            reader,
        });
        let opened = reading.export;
        Some(OpeningAction::ReadFirst { opened, series })
    }

    /// Let go of everything read, decoded or built so far for the export being read, as
    /// opening another export does: work under way for it finds itself out of date.
    fn let_go(&self, reading: &mut Reading) -> Option<OpeningAction> {
        let (was, now) = (reading.opened, reading.opened + 1);
        let moved = self
            .opened
            .compare_exchange(was, now, Ordering::SeqCst, Ordering::SeqCst);
        // If that failed another export has been opened, and has let go of it all already.
        moved.ok()?;
        reading.opened = now;
        self.forget_the_export();
        let opened = reading.export;
        Some(OpeningAction::LetGo { opened })
    }

    /// Drop what is held of the export that was open: its decoded slices, its volume, the
    /// file kept open and the requests under way.
    pub(super) fn forget_the_export(&self) {
        self.kept.clear();
        lock(&self.newest).clear();
        lock(&self.cache).clear();
        lock(&self.volumes).clear();
        self.share_the_budget();
        *lock(&self.wanted_volume) = None;
    }

    /// The reading of an export has ended: what was read early is given up, and `source` is
    /// kept for decoding in its place if the export could be opened. Both with the source
    /// held, so that no worker reading a file comes between the two. False, with nothing
    /// changed, when another export has been opened meanwhile.
    pub(super) fn end_reading(
        &self,
        reading: &Reading,
        source: Option<Box<dyn SeriesSource>>,
    ) -> bool {
        let mut kept = lock(&self.source);
        if !self.reading(reading) {
            return false;
        }
        self.end_early();
        *kept = source;
        true
    }

    /// Nothing is read early any longer.
    pub(super) fn end_early(&self) {
        *lock(&self.early.held) = None;
    }

    /// Whether a file can be read now: an export is open, or the file is one of the series
    /// that was read first of the export being read.
    ///
    /// The source is held while the series read first is looked for. The end of a reading
    /// holds it too, while it takes that series away and puts the source in its place: so
    /// there is no moment between the two at which a file of that series cannot be read.
    /// Looked at one after the other, a volume being built as the reading ended found
    /// neither, and was never built.
    pub(super) fn can_read(&self, entry: &str) -> bool {
        let source = lock(&self.source);
        source.is_some() || self.early_reader(entry).is_some()
    }

    /// A reader for one file of the series that was read first; `None` when it is not one
    /// of them, or no series can be read early. A reader of its own, so that workers read at
    /// the same time. Asked for with the source held: see [`Shared::can_read`].
    pub(super) fn early_reader(&self, entry: &str) -> Option<Box<dyn SeriesSource>> {
        let early = lock(&self.early.held);
        let held = early.as_ref().filter(|early| early.holds(entry))?;
        held.reader.another_reader()
    }

    /// Say something of the `export`th export's index, marked as that export's: once another
    /// is being opened it changes nothing, however late it arrives.
    pub(super) fn say_of(&self, export: u64, said: Action) {
        let (opened, said) = (export, Box::new(said));
        self.report(Action::Opening(OpeningAction::Of { opened, said }));
    }

    /// Say what [`Shared::watch`] found, after the report it found it in.
    pub(super) fn say_of_the_opening(&self, found: Option<OpeningAction>) {
        if let Some(found) = found {
            self.report(Action::Opening(found));
        }
    }
}

impl Early {
    fn holds(&self, entry: &str) -> bool {
        self.slices.iter().any(|slice| slice.entry == entry)
    }
}

#[cfg(test)]
mod tests;
