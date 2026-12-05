//! Indexing the source that is opened: its headers read and grouped, with progress said on
//! the way, and the source kept for decoding.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use volsa_dicom::{Index, index, open_source};

use super::early::Reading;
use super::{Shared, Workers, post, shielded};
use crate::action::Action;
use crate::opening::OpeningAction;

impl Shared {
    /// Index the source at `path`, reporting progress, and keep the source for decoding. The
    /// series the index names as read first can be decoded from then on, before the rest
    /// has been read.
    pub(super) fn index_source(&self, path: &Path, mut reading: Reading) {
        let export = reading.export;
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
                self.say_of(export, Action::IndexProgress(so_far));
                self.say_of_the_opening(after);
            };
            let found = index(source.as_mut(), &mut report)?;
            Ok((source, found))
        });
        let failed = |why: String| Action::Opening(OpeningAction::Failed(why));
        let (source, said) = match outcome {
            Ok((source, found)) if !found.series.is_empty() || !found.documents.is_empty() => {
                (Some(source), Action::IndexDone)
            }
            Ok((_, found)) => (None, failed(post::nothing_found(path, &found))),
            Err(error) => (None, failed(post::could_not_open(&error))),
        };
        if self.end_reading(&reading, source) {
            self.say_of(export, said);
        }
    }
}

impl Workers {
    /// Open another source. Everything belonging to the one before is dropped at once; work
    /// still running for it finds itself out of date and stops.
    pub(super) fn start_index(&self, path: PathBuf) {
        let reading = self.shared.begin_reading();
        let (shared, export) = (Arc::clone(&self.shared), reading.export);
        self.spawn(move || {
            let finished = shielded(|| shared.index_source(&path, reading));
            if !finished && shared.is_reading(export) {
                // Without this the window would wait for ever for the index.
                let why = "This scan could not be read: the reader stopped on one of its files";
                shared.say_of(
                    export,
                    Action::Opening(OpeningAction::Failed(why.to_owned())),
                );
            }
        });
    }
}
