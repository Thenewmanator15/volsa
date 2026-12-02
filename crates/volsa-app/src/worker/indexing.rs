//! Indexing the source that is opened: its headers read and grouped, with progress said on
//! the way, and the source kept for decoding.

use std::path::Path;
use std::sync::atomic::Ordering;

use volsa_dicom::{Index, index, open_source};

use super::{Shared, lock, post};
use crate::action::Action;

impl Shared {
    /// Index the source at `path`, reporting progress, and keep the source for decoding.
    pub(super) fn index_source(&self, path: &Path, opened: u64) {
        let current = || self.opened.load(Ordering::SeqCst) == opened;
        let outcome = open_source(path).and_then(|mut source| {
            // Each report is handed over whole, to be kept as the state's index: no copy.
            let mut report = |so_far: Index| {
                if current() {
                    self.report(Action::IndexProgress(so_far));
                }
            };
            let found = index(source.as_mut(), &mut report)?;
            Ok((source, found))
        });
        // Checked with the source locked, so another source opened meanwhile is not overwritten.
        let mut kept = lock(&self.source);
        if !current() {
            return;
        }
        match outcome {
            Ok((source, found)) if !found.series.is_empty() || !found.documents.is_empty() => {
                *kept = Some(source);
                self.report(Action::IndexDone);
            }
            Ok((_, found)) => self.report(Action::IndexFailed(post::nothing_found(path, &found))),
            Err(error) => self.could_not_open(&error),
        }
    }
}
