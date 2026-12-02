//! Taking in what was read and saying how far indexing has got, at the pace set.

use std::time::Instant;

use volsa_core::SeriesId;

use super::pace::Pace;
use super::threads::Read;
use super::{Found, Index};

/// The index being said as it grows.
pub(super) struct Saying<'a> {
    pace: Pace,
    on_progress: &'a mut dyn FnMut(Index),
    /// How many files have been taken in.
    seen: usize,
}

impl<'a> Saying<'a> {
    pub(super) fn new(pace: Pace, on_progress: &'a mut dyn FnMut(Index)) -> Self {
        Self {
            pace,
            on_progress,
            seen: 0,
        }
    }

    /// Take in what reading one file found, and say how far indexing has got if the file
    /// makes that worth saying and the pace allows.
    pub(super) fn take(&mut self, found: &mut Found, name: String, read: Read) {
        let worth_saying = found.take(name, read, self.seen);
        self.seen += 1;
        let started = Instant::now();
        if worth_saying && self.pace.is_due(started) {
            (self.on_progress)(found.index());
            self.pace.said(Instant::now(), started.elapsed());
        }
    }

    /// Take in what reading one file found, and say nothing yet.
    pub(super) fn take_quietly(&mut self, found: &mut Found, name: String, read: Read) {
        found.take(name, read, self.seen);
        self.seen += 1;
    }

    /// Say how far indexing has got now, whatever the pace, naming the series that was read
    /// first, as `named` finds it in the index so far.
    pub(super) fn say_first(
        &mut self,
        found: &Found,
        named: impl FnOnce(&Index) -> Option<SeriesId>,
    ) {
        let started = Instant::now();
        let mut so_far = found.index();
        so_far.read_first = named(&so_far);
        (self.on_progress)(so_far);
        self.pace.said(Instant::now(), started.elapsed());
    }

    /// Say the finished index.
    pub(super) fn finish(self, found: &Found) -> Index {
        let finished = found.index();
        (self.on_progress)(finished.clone());
        finished
    }
}
