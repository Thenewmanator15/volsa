//! Adding another export to the one open: indexed as any export is, its files named apart from
//! the open export's, and its source joined to the open one's once it has been read through.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use volsa_dicom::{Index, Joined, Prefixed, added_prefix, index, open_source};

use super::{Shared, Workers, lock, post, shielded};
use crate::action::Action;
use crate::opening::OpeningAction;

impl Workers {
    /// Read the export at `path` as one added to the export open now. What is said of it is
    /// said of the export open: opening another leaves it behind, read or not.
    pub(super) fn add_index(&self, path: PathBuf) {
        let shared = Arc::clone(&self.shared);
        let export = shared.early.exports.load(Ordering::SeqCst);
        let added = shared.early.added.fetch_add(1, Ordering::SeqCst) + 1;
        self.spawn(move || {
            let finished = shielded(|| shared.add_source(&path, export, added_prefix(added)));
            if !finished && shared.is_reading(export) {
                let why =
                    "These scans could not be added: the reader stopped on one of their files";
                shared.say_of(export, failed(why.to_owned()));
            }
        });
    }
}

impl Shared {
    /// Index the source at `path` under names that begin with `prefix`, saying how far it has
    /// got, and join it to the open source once it has been read through.
    pub(super) fn add_source(&self, path: &Path, export: u64, prefix: String) {
        let outcome = open_source(path).and_then(|source| {
            let mut source = Prefixed::new(prefix, source);
            let mut report = |so_far: Index| {
                if self.is_reading(export) {
                    let so_far = OpeningAction::Added(Box::new(so_far));
                    self.say_of(export, Action::Opening(so_far));
                }
            };
            let found = index(&mut source, &mut report)?;
            Ok((source, found))
        });
        let said = match outcome {
            Ok((source, found)) if !found.series.is_empty() || !found.documents.is_empty() => {
                self.join(export, source);
                return;
            }
            Ok((_, found)) => failed(post::nothing_found(path, &found)),
            Err(error) => failed(post::could_not_open(&error)),
        };
        if self.is_reading(export) {
            self.say_of(export, said);
        }
    }

    /// Join `added` to the source open and say so, if the `export`th export is still the one
    /// open. Done with the source held, so that no other export is opened between the look and
    /// the join.
    fn join(&self, export: u64, added: Prefixed) {
        let mut kept = lock(&self.source);
        if !self.is_reading(export) {
            return;
        }
        let said = match kept.take() {
            Some(open) => {
                *kept = Some(Box::new(Joined::of(open, added)));
                Action::Opening(OpeningAction::AddedAll)
            }
            None => failed("These scans could not be added".to_owned()),
        };
        self.say_of(export, said);
    }
}

fn failed(why: String) -> Action {
    Action::Opening(OpeningAction::Failed(why))
}
