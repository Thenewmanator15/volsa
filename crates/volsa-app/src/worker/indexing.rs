//! Indexing the source that is opened: its headers read and grouped, with progress said on
//! the way, and the source kept for decoding.

use std::path::Path;

use volsa_dicom::{Index, index, open_source};

use super::early::Reading;
use super::{Shared, lock, post};
use crate::action::Action;
use crate::opening::OpeningAction;

impl Shared {
    /// Index the source at `path`, reporting progress, and keep the source for decoding. The
    /// series the index names as read first can be decoded from then on, before the rest
    /// has been read.
    pub(super) fn index_source(&self, path: &Path, mut reading: Reading) {
        let outcome = open_source(path).and_then(|mut source| {
            reading.spare = source.another_reader();
            // Each report is handed over whole, to be kept as the state's index: no copy.
            let mut report = |so_far: Index| {
                let found = self.watch(&so_far, &mut reading);
                if !self.reading(&reading) {
                    return;
                }
                // That a series is let go of is said before the index that lists it anew.
                let letting_go = matches!(found, Some(OpeningAction::LetGo { .. }));
                let (before, after) = if letting_go {
                    (found, None)
                } else {
                    (None, found)
                };
                self.say_of_the_opening(before);
                self.report(Action::IndexProgress(so_far));
                self.say_of_the_opening(after);
            };
            let found = index(source.as_mut(), &mut report)?;
            Ok((source, found))
        });
        // Checked with the source locked, so another source opened meanwhile is not overwritten.
        let mut kept = lock(&self.source);
        if !self.reading(&reading) {
            return;
        }
        self.end_early();
        match outcome {
            Ok((source, found)) if !found.series.is_empty() || !found.documents.is_empty() => {
                *kept = Some(source);
                self.report(Action::IndexDone);
            }
            Ok((_, found)) => {
                let why = post::nothing_found(path, &found);
                self.report(Action::Opening(OpeningAction::Failed(why)));
            }
            Err(error) => self.could_not_open(&error),
        }
    }
}
