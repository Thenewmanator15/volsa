//! Reading the headers of a source's files on several threads, each through a reader of its
//! own, so that indexing a large export is not one file at a time.

use std::num::NonZero;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};

use volsa_core::VolsaError;

use super::is_directory_file;
use crate::document::{self, IndexedDocument};
use crate::header::{Header, Start, read_header_from};
use crate::nesting::READING_STACK_BYTES;
use crate::source::{MAX_ENTRY_BYTES, SeriesSource};

/// The most threads that read headers at once.
const MOST_THREADS: usize = 8;
/// The fewest files a thread is given: an export of fewer than twice this is read in turn.
const FEWEST_EACH: usize = 32;

/// What reading the start of one file found.
pub(super) enum Read {
    /// A `DICOMDIR`, passed over without being read.
    Directory,
    /// Not a DICOM image, nor a document.
    NotAnImage,
    /// A DICOM file with no image but a document: a report, a PDF or the like.
    Document(Box<IndexedDocument>),
    /// An image's header.
    Header(Box<Header>),
    /// A file that is not read, for the reason given: one nested too deeply to read safely.
    Refused(&'static str),
}

/// What reading one file's start finds.
pub(super) fn read_one(name: &str, contents: &mut dyn std::io::Read) -> Result<Read, VolsaError> {
    if is_directory_file(name) {
        return Ok(Read::Directory);
    }
    let (start, bytes) = read_header_from(contents, MAX_ENTRY_BYTES)?;
    Ok(match start {
        Start::Image(header) => Read::Header(header),
        Start::NotAnImage => match document::of(name, &bytes) {
            Some(document) => Read::Document(Box::new(document)),
            None => Read::NotAnImage,
        },
        Start::Refused(why) => Read::Refused(why),
    })
}

/// The names of a source's files, in name order, and readers of its own to read them with
/// at the same time.
pub(super) struct Readers {
    /// Every name the source would visit, in the order it would visit them.
    pub(super) names: Vec<String>,
    /// One reader for each thread.
    pub(super) readers: Vec<Box<dyn SeriesSource>>,
}

impl Readers {
    /// The readers of `source`. `None` when the source cannot say its names, cannot give
    /// readers of its own, or has too few files to share out: it is then read in turn.
    pub(super) fn of(source: &mut dyn SeriesSource) -> Option<Self> {
        let names = source.names()?;
        if names.len() < 2 * FEWEST_EACH {
            return None;
        }
        let cores = std::thread::available_parallelism().map_or(1, NonZero::get);
        let threads = cores.min(MOST_THREADS).min(names.len() / FEWEST_EACH);
        let readers: Option<Vec<Box<dyn SeriesSource>>> =
            (0..threads).map(|_| source.another_reader()).collect();
        Some(Self {
            names,
            readers: readers?,
        })
    }

    /// Read the one file at `at`, on this thread.
    pub(super) fn read_at(&mut self, at: usize) -> Result<Read, VolsaError> {
        let (Some(name), Some(reader)) = (self.names.get(at), self.readers.first_mut()) else {
            return Err(stopped());
        };
        let mut read = None;
        reader.visit_these(std::slice::from_ref(name), &mut |name, contents| {
            read = Some(read_one(name, contents)?);
            Ok(())
        })?;
        read.ok_or_else(stopped)
    }

    /// Read the files at the places `which`, `each` at a time on every thread, handing what
    /// each holds to `take` with its place and name as it arrives: nearly in the order of `which`, but
    /// not surely.
    ///
    /// # Errors
    /// The error of the earliest file that could not be read. Files after it may have been
    /// handed to `take` all the same; no more are begun once one has failed.
    pub(super) fn read_through(
        &mut self,
        which: &[usize],
        each: usize,
        take: &mut dyn FnMut(usize, &str, Read),
    ) -> Result<(), VolsaError> {
        let shared = Sharing {
            names: &self.names,
            which,
            each: each.max(1),
            next: AtomicUsize::new(0),
            failed: AtomicBool::new(false),
        };
        let threads = self.readers.len().min(which.len().div_ceil(shared.each));
        let (send, arrive) = channel::<Batch>();
        let mut failed: Option<(usize, VolsaError)> = None;
        let mut note = |at: usize, error: VolsaError| {
            if failed.as_ref().is_none_or(|(earliest, _)| at < *earliest) {
                failed = Some((at, error));
            }
        };
        std::thread::scope(|scope| {
            // These threads parse headers, so each has the stack every reading thread has.
            let started: Vec<_> = (self.readers.iter_mut().take(threads))
                .map(|reader| {
                    let (shared, send) = (&shared, send.clone());
                    std::thread::Builder::new()
                        .stack_size(READING_STACK_BYTES)
                        .spawn_scoped(scope, move || shared.read(reader.as_mut(), &send))
                })
                .collect();
            drop(send);
            for (from, read, error) in arrive {
                for (at, read) in read {
                    let name = self.names.get(at).map_or("", String::as_str);
                    take(at, name, read);
                }
                if let Some(error) = error {
                    note(from, error);
                }
            }
            for thread in started {
                if !thread.is_ok_and(|thread| thread.join().is_ok()) {
                    note(usize::MAX, stopped());
                }
            }
        });
        failed.map_or(Ok(()), |(_, error)| Err(error))
    }
}

/// What one thread read at a time: where in the list it began, each file with its place as
/// far as the first that could not be read, and why that one could not.
type Batch = (usize, Vec<(usize, Read)>, Option<VolsaError>);

/// What the threads of one reading share.
struct Sharing<'a> {
    names: &'a [String],
    /// The places to read, in order.
    which: &'a [usize],
    /// How many a thread takes at a time.
    each: usize,
    /// How far into `which` the threads have got.
    next: AtomicUsize,
    /// Whether a file could not be read: no more are begun.
    failed: AtomicBool,
}

impl Sharing<'_> {
    /// Read batch after batch through `reader` until none is left or a file has failed.
    fn read(&self, reader: &mut dyn SeriesSource, send: &Sender<Batch>) {
        while !self.failed.load(Ordering::SeqCst) {
            let from = self.next.fetch_add(self.each, Ordering::SeqCst);
            let Some(places) = self.which.get(from..) else {
                return;
            };
            let places = places.get(..self.each).unwrap_or(places);
            if places.is_empty() {
                return;
            }
            let wanted = places.iter().filter_map(|at| self.names.get(*at));
            let names: Vec<String> = wanted.cloned().collect();
            let mut read = Vec::with_capacity(names.len());
            let mut places = places.iter();
            let ended = reader.visit_these(&names, &mut |name, contents| {
                let found = read_one(name, contents)?;
                read.extend(places.next().map(|at| (*at, found)));
                Ok(())
            });
            if ended.is_err() {
                self.failed.store(true, Ordering::SeqCst);
            }
            // If the index has gone there is no one left to tell.
            if send.send((from, read, ended.err())).is_err() {
                return;
            }
        }
    }
}

/// Why a reading that stopped part-way could not go on.
fn stopped() -> VolsaError {
    VolsaError::Io(std::io::Error::other("a thread reading the export stopped"))
}
