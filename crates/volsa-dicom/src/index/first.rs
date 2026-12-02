//! Reading the likely most detailed series of an export first, so that it can be shown while
//! the rest is read.
//!
//! A few files are read ahead of the others, as scouts: the first of each folder, and some
//! spread evenly through any folder too large to be one series. From what they say, each
//! stretch of files that could be a volume is sized, the largest is read whole, and progress
//! is said at once, naming the series that was read on purpose. Then everything else is read.
//! This changes the order files are read in and nothing else: every file is read once, and
//! the finished index is the one reading in name order gives.

use std::collections::BTreeMap;
use std::ops::Range;

use volsa_core::{SeriesId, VolsaError};

use super::found::series_key;
use super::saying::Saying;
use super::threads::{Read, Readers};
use super::{Found, Index, MIN_SLICES_FOR_BEST, best_of};
use crate::decode::unreadable;
use crate::geometry::is_image_plane;

/// The most files read as scouts, however large the export.
pub(super) const MOST_SCOUTS: usize = 64;
/// The most files read to find one end of the stretch to read first.
pub(super) const MOST_EDGE_READS: usize = 24;
/// A folder of more files than this is taken to hold more than one series, and is scouted
/// through, not only at its first file.
const ONE_SERIES_AT_MOST: usize = 512;
/// How many files a thread takes at a time.
const EACH: usize = 32;

/// Read every file `readers` can name into `found`: the likely most detailed series first,
/// said as soon as it is read, and then the rest, said at the pace `saying` keeps.
pub(super) fn read_all(
    mut readers: Readers,
    found: &mut Found,
    saying: &mut Saying<'_>,
) -> Result<(), VolsaError> {
    let count = readers.names.len();
    let mut scouts = Scouts::read(&mut readers)?;
    let plan = scouts.plan(&mut readers)?;
    let mut taken = vec![false; count];
    mark(&mut taken, scouts.kept.keys().copied());
    if let Some(plan) = &plan {
        // A scout inside the stretch was read already: its header is kept, not read again.
        let scouted: Vec<usize> = scouts
            .kept
            .range(plan.stretch.clone())
            .map(|s| *s.0)
            .collect();
        for at in scouted {
            let name = readers.names.get(at).cloned().unwrap_or_default();
            if let Some(read) = scouts.kept.remove(&at) {
                saying.take_quietly(found, name, read);
            }
        }
        let rest_of_it: Vec<usize> = (plan.stretch.clone())
            .filter(|at| !taken.get(*at).copied().unwrap_or(true))
            .collect();
        readers.read_through(&rest_of_it, EACH, &mut |_, name, read| {
            saying.take_quietly(found, name.to_owned(), read);
        })?;
        mark(&mut taken, plan.stretch.clone());
        let names = &readers.names;
        saying.say_first(found, |so_far| plan.named(so_far, found, names));
    }
    for (at, read) in std::mem::take(&mut scouts.kept) {
        let name = readers.names.get(at).cloned().unwrap_or_default();
        saying.take(found, name, read);
    }
    let rest: Vec<usize> = (0..count)
        .filter(|at| !taken.get(*at).copied().unwrap_or(true))
        .collect();
    readers.read_through(&rest, EACH, &mut |_, name, read| {
        saying.take(found, name.to_owned(), read);
    })
}

/// Note the files at `places` as taken in.
fn mark(taken: &mut [bool], places: impl Iterator<Item = usize>) {
    for at in places {
        if let Some(taken) = taken.get_mut(at) {
            *taken = true;
        }
    }
}

/// The files read ahead of the others, by their places in the list of names.
struct Scouts {
    kept: BTreeMap<usize, Read>,
}

/// What one image's header says of the series it is in.
#[derive(Debug, Clone, PartialEq)]
struct Seen {
    /// The series it is filed under.
    key: String,
    /// The pixels of one of its images, and the images its file holds.
    pixels: u64,
    frames: u64,
    number: i32,
    /// Whether nothing it says stops its series being a volume.
    sound: bool,
    /// Whether its file is a series by itself.
    alone: bool,
}

/// What the header read from the file `name` says of its series; `None` for any other file.
fn seen(name: &str, read: &Read) -> Option<Seen> {
    let Read::Header(header) = read else {
        return None;
    };
    let placed = header.positions.first().is_some_and(Option::is_some);
    let sound = header.orientation.is_some_and(is_image_plane)
        && header.pixel_spacing.is_some()
        && placed
        && !header.colour
        && unreadable(&header.transfer_syntax).is_none();
    Some(Seen {
        key: series_key(name, header),
        pixels: u64::from(header.rows) * u64::from(header.cols),
        frames: header.positions.len() as u64,
        number: header.series_number,
        sound,
        alone: header.multi_frame,
    })
}

/// Scouts that follow one another and say the same series: where the first and the last of
/// them are, and where the next scout after them is, or the end of the list.
struct Likely {
    first: usize,
    last: usize,
    next: usize,
    seen: Seen,
}

impl Likely {
    /// How many files the stretch is taken to hold: from its first scout to the next scout
    /// that says something else.
    fn files(&self) -> u64 {
        if self.seen.alone {
            1
        } else {
            (self.next - self.first) as u64
        }
    }

    /// How many voxels the stretch is taken to hold; `None` when it could not be the series
    /// opened first, by the rule [`super::best_series`] uses.
    fn voxels(&self) -> Option<u64> {
        let slices = self.files().saturating_mul(self.seen.frames);
        let enough = slices >= MIN_SLICES_FOR_BEST as u64;
        (self.seen.sound && enough).then(|| slices.saturating_mul(self.seen.pixels))
    }
}

/// The stretch of files to read first.
struct Plan {
    /// Their places in the list of names.
    stretch: Range<usize>,
    /// Whether the stretch begins where a folder does and ends where one does.
    whole_folders: bool,
}

/// The folder a file is in, as its name gives it.
fn folder(name: &str) -> &str {
    name.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Each run of names that follow one another in one folder.
fn runs(names: &[String]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (at, name) in names.iter().enumerate() {
        let before = at.checked_sub(1).and_then(|before| names.get(before));
        match runs.last_mut() {
            Some(run) if before.is_some_and(|before| folder(before) == folder(name)) => {
                run.end = at + 1;
            }
            _ => runs.push(at..at + 1),
        }
    }
    runs
}

/// Where the scouts go: the first file of each folder, of the largest folders if there are
/// more than can be scouted, and the scouts left over spread evenly through the folders too
/// large to be one series. Never more than [`MOST_SCOUTS`].
fn scout_places(names: &[String]) -> Vec<usize> {
    let mut runs = runs(names);
    runs.sort_by_key(|run| (std::cmp::Reverse(run.len()), run.start));
    runs.truncate(MOST_SCOUTS);
    let mut places: Vec<usize> = runs.iter().map(|run| run.start).collect();
    let left = MOST_SCOUTS - places.len();
    runs.retain(|run| run.len() > ONE_SERIES_AT_MOST);
    let large: usize = runs.iter().map(Range::len).sum();
    for run in &runs {
        let more = left * run.len() / large.max(1);
        places.extend((1..=more).map(|k| run.start + run.len() * k / (more + 1)));
    }
    places.sort_unstable();
    places.dedup();
    places
}

impl Scouts {
    /// Read the scouts of an export, on the readers' threads.
    fn read(readers: &mut Readers) -> Result<Self, VolsaError> {
        let places = scout_places(&readers.names);
        let each = places.len().div_ceil(readers.readers.len().max(1));
        let mut kept = BTreeMap::new();
        readers.read_through(&places, each, &mut |at, _, read| {
            kept.insert(at, read);
        })?;
        Ok(Self { kept })
    }

    /// The stretches the scouts make out, in the order of their names.
    fn likely(&self, names: &[String]) -> Vec<Likely> {
        let mut likely: Vec<Likely> = Vec::new();
        for (at, read) in &self.kept {
            let said = names.get(*at).and_then(|name| seen(name, read));
            if let Some(before) = likely.last_mut() {
                if before.next == names.len() && said.as_ref() == Some(&before.seen) {
                    before.last = *at;
                    continue;
                }
                before.next = before.next.min(*at);
            }
            likely.extend(said.map(|seen| Likely {
                first: *at,
                last: *at,
                next: names.len(),
                seen,
            }));
        }
        likely
    }

    /// Whether the file at `at` is of the series `key`, read now if it has not been. Its
    /// header is kept.
    fn is_of(&mut self, readers: &mut Readers, at: usize, key: &str) -> Result<bool, VolsaError> {
        if let std::collections::btree_map::Entry::Vacant(unread) = self.kept.entry(at) {
            unread.insert(readers.read_at(at)?);
        }
        let name = readers.names.get(at);
        let said = name
            .zip(self.kept.get(&at))
            .and_then(|(name, read)| seen(name, read));
        Ok(said.is_some_and(|seen| seen.key == key))
    }

    /// Where the series `key` begins, between a file known not to be of it (`other`, or the
    /// start of the list) and one known to be (`known`): the first file of it, if its files
    /// lie together.
    fn beginning(
        &mut self,
        readers: &mut Readers,
        key: &str,
        other: Option<usize>,
        known: usize,
    ) -> Result<usize, VolsaError> {
        let mut reads = MOST_EDGE_READS;
        // In a folder of its own the series begins where its scout is.
        let below = known.checked_sub(1).filter(|below| Some(*below) != other);
        let Some(below) = below else {
            return Ok(known);
        };
        if !self.is_of(readers, below, key)? {
            return Ok(known);
        }
        let (mut other, mut known) = (other, below);
        while reads > 1 && other.map_or(known > 0, |other| known - other > 1) {
            let middle = other.map_or(known / 2, |other| other + (known - other) / 2);
            if self.is_of(readers, middle, key)? {
                known = middle;
            } else {
                other = Some(middle);
            }
            reads -= 1;
        }
        Ok(known)
    }

    /// Where the series `key` ends, between a file known to be of it (`known`) and one known
    /// not to be (`other`, or the end of the list): the place after its last file, if its
    /// files lie together.
    fn end(
        &mut self,
        readers: &mut Readers,
        key: &str,
        known: usize,
        other: usize,
    ) -> Result<usize, VolsaError> {
        let mut reads = MOST_EDGE_READS;
        if other - known <= 1 {
            return Ok(other);
        }
        // In a folder of its own the series ends just before the next folder's scout.
        if self.is_of(readers, other - 1, key)? {
            return Ok(other);
        }
        let (mut known, mut other) = (known, other - 1);
        while reads > 1 && other - known > 1 {
            let middle = known + (other - known) / 2;
            if self.is_of(readers, middle, key)? {
                known = middle;
            } else {
                other = middle;
            }
            reads -= 1;
        }
        Ok(known + 1)
    }

    /// The stretch to read first: the largest the scouts make out, by voxels, among those
    /// that could be the series opened first; of two as large, the lower series number, then
    /// the earlier. Its ends are found by reading a few more files. `None` when the scouts
    /// make out no such stretch.
    fn plan(&mut self, readers: &mut Readers) -> Result<Option<Plan>, VolsaError> {
        let likely = self.likely(&readers.names);
        let sized = likely.iter().filter_map(|stretch| {
            let voxels = stretch.voxels()?;
            let order = (
                voxels,
                std::cmp::Reverse((stretch.seen.number, stretch.first)),
            );
            Some((order, stretch))
        });
        let Some((_, best)) = sized.max_by_key(|(order, _)| *order) else {
            return Ok(None);
        };
        let key = best.seen.key.clone();
        let stretch = if best.seen.alone {
            best.first..best.first + 1
        } else {
            let other = self.kept.range(..best.first).next_back().map(|(at, _)| *at);
            let (last, next) = (best.last, best.next);
            let from = self.beginning(readers, &key, other, best.first)?;
            from..self.end(readers, &key, last, next)?
        };
        let names = &readers.names;
        let starts_a_folder = |at: usize| {
            let before = at.checked_sub(1).and_then(|before| names.get(before));
            let here = names.get(at);
            before.zip(here).is_none_or(|(a, b)| folder(a) != folder(b))
        };
        let whole_folders = starts_a_folder(stretch.start) && starts_a_folder(stretch.end);
        Ok(Some(Plan {
            stretch,
            whole_folders,
        }))
    }
}

impl Plan {
    /// The series to name as read first: of the series whose every file is in the stretch,
    /// the one [`super::best_series`] would choose. `None` when there is none, and when the
    /// stretch neither is whole folders nor holds the files of one series and nothing else:
    /// the series' files do not lie together then, and what was read may not be all of it.
    fn named(&self, so_far: &Index, found: &Found, names: &[String]) -> Option<SeriesId> {
        let from = names.get(self.stretch.start)?.as_str();
        let to = names.get(self.stretch.end.checked_sub(1)?)?.as_str();
        let within = |entry: &str| from <= entry && entry <= to;
        let one_series = found.series.values().any(|images| {
            let ends = images.first().zip(images.last());
            images.len() == self.stretch.len()
                && ends.is_some_and(|(first, last)| within(&first.entry) && within(&last.entry))
        });
        if !(self.whole_folders || one_series) {
            return None;
        }
        let whole =
            |series: &&super::IndexedSeries| series.slices.iter().all(|slice| within(&slice.entry));
        best_of(so_far.series.iter().filter(whole)).map(|series| series.info.id.clone())
    }
}
