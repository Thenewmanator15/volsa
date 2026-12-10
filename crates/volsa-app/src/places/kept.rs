//! The file the places are kept in between one run and the next: `places.json`, in the folder
//! Volsa keeps on this computer alone, beside the saved views. It holds a hash for each series
//! and each study, numbers, and a running count of what was written; no identifier, no name,
//! no path and no date. It is read and written as every kept file is (see the module
//! `kept_file`).

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use volsa_core::FrameOfReference;

use super::locked::KeptLock;
use super::{MAX_PLACES, Place};
use crate::kept_file::{self, Read};

/// The name of the file within its folder.
const FILE: &str = "places.json";

/// Everything the file holds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Kept {
    /// The number given to the entry written last. Each entry written takes the next number,
    /// so the numbers say which was written longest ago without saying when.
    written: u64,
    /// Where each series was left, under the series' key.
    series: BTreeMap<String, KeptPlace>,
    /// The series last shown in the first viewport, under each study's key.
    studies: BTreeMap<String, KeptFirst>,
    /// The line-ups locked for two dates, under the digests of their two Frames of Reference.
    /// A file without them, as an older Volsa wrote, holds none; a lock that does not read as
    /// one is left out, and the rest of the file kept.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "readable_locks"
    )]
    locks: BTreeMap<String, KeptLockEntry>,
}

/// A locked line-up, and the number it was written with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct KeptLockEntry {
    number: u64,
    lock: KeptLock,
}

/// The locks of a file, those that read as locks.
fn readable_locks<'de, D: serde::Deserializer<'de>>(
    reader: D,
) -> Result<BTreeMap<String, KeptLockEntry>, D::Error> {
    // Anything but a map of locks (nothing, a list, a number) holds none, and spoils nothing.
    let serde_json::Value::Object(all) = serde_json::Value::deserialize(reader)? else {
        return Ok(BTreeMap::new());
    };
    let readable = all
        .into_iter()
        .filter_map(|(key, entry)| Some((key, serde_json::from_value(entry).ok()?)));
    Ok(readable.collect())
}

/// The key a lock is kept under: the two digests, the scan shown's first.
fn lock_key((one, other): (FrameOfReference, FrameOfReference)) -> String {
    format!("{:016x}-{:016x}", one.digest(), other.digest())
}

/// The two Frames of Reference of a key, where it reads as two digests.
fn frames_of(key: &str) -> Option<(FrameOfReference, FrameOfReference)> {
    let (one, other) = key.split_once('-')?;
    let digest = |part: &str| {
        let hex = part.len() == 16 && part.chars().all(|c| c.is_ascii_hexdigit());
        hex.then(|| u64::from_str_radix(part, 16).ok())
            .flatten()
            .map(FrameOfReference::from_digest)
    };
    Some((digest(one)?, digest(other)?))
}

/// Where one series was left, and the number it was written with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct KeptPlace {
    number: u64,
    place: Place,
}

/// The key of the series to open first in a study, and the number it was written with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct KeptFirst {
    number: u64,
    series: String,
}

impl Kept {
    /// Where the series with this key was left, as the file has it: numbers not yet checked.
    pub(crate) fn place(&self, key: &str) -> Option<Place> {
        self.series.get(key).map(|kept| kept.place)
    }

    /// The key of the series to open first: the one kept for whichever of these studies, by
    /// their keys, was written last.
    pub(crate) fn first(&self, studies: &[String]) -> Option<&str> {
        let kept = studies.iter().filter_map(|study| self.studies.get(study));
        let newest = kept.max_by_key(|first| first.number);
        newest.map(|first| first.series.as_str())
    }

    /// Every lock the file holds whose key reads as two digests, with its numbers not yet
    /// checked (see [`KeptLock::taken`]).
    pub(crate) fn locks(&self) -> Vec<((FrameOfReference, FrameOfReference), KeptLock)> {
        let read = |(key, entry): (&String, &KeptLockEntry)| Some((frames_of(key)?, entry.lock));
        self.locks.iter().filter_map(read).collect()
    }

    /// The next running number.
    fn next(&mut self) -> u64 {
        self.written = self.written.saturating_add(1);
        self.written
    }
}

/// The file as it is read. It says no version: whatever reads as places is understood. An
/// entry holding a number too large to be read (`1e999`) is left out and the rest kept, and
/// the count goes on from the highest number an entry has, should it be lower; anything else
/// that does not read makes the file one that is not understood.
fn read(folder: &Path) -> Read<Kept> {
    let file = folder.join(FILE);
    match kept_file::read_marking_past_range(&file, |_: &Kept| true, past_range) {
        Read::Held(mut kept) => {
            let numbers = (kept.series.values().map(|kept| kept.number))
                .chain(kept.studies.values().map(|kept| kept.number))
                .chain(kept.locks.values().map(|kept| kept.number));
            kept.written = numbers.fold(kept.written, u64::max);
            Read::Held(kept)
        }
        other => other,
    }
}

/// Leave out of what was read every entry holding a number too large to be read; a count that
/// is one is taken as 0, for [`read`] to take from the entries.
fn past_range(read: &mut serde_json::Value) {
    for map in ["series", "studies", "locks"] {
        if let Some(entries) = read.get_mut(map).and_then(serde_json::Value::as_object_mut) {
            entries.retain(|_, entry| !kept_file::holds_mark(entry));
        }
    }
    if let Some(written) = read
        .get_mut("written")
        .filter(|count| kept_file::holds_mark(count))
    {
        *written = 0.into();
    }
}

/// What is kept in `folder`. A file that is missing, damaged, cut short or not what this
/// version wrote is read as holding nothing.
pub(crate) fn load(folder: &Path) -> Kept {
    read(folder).held().unwrap_or_default()
}

/// Keep these places, each under its series' key, in place of any kept for those series
/// before, and `first` as a study's key and the key of the series to open first in it; what
/// is kept for other series and studies is left as it is, until there are more than
/// [`MAX_PLACES`], when those written longest ago are dropped. The folder is made if it is not
/// there. A file already there that cannot be read is first put aside, as every kept file is
/// (see the module `kept_file`).
///
/// # Errors
///
/// When the folder cannot be made or the file cannot be written.
pub(crate) fn save(
    folder: &Path,
    places: &[(String, Place)],
    first: Option<(&str, &str)>,
) -> std::io::Result<()> {
    let was = read(folder);
    let unread = was.is_unread();
    let mut all = was.held().unwrap_or_default();
    for (key, place) in places {
        let (number, place) = (all.next(), *place);
        all.series.insert(key.clone(), KeptPlace { number, place });
    }
    if let Some((study, series)) = first {
        let (number, series) = (all.next(), series.to_owned());
        all.studies
            .insert(study.to_owned(), KeptFirst { number, series });
    }
    bound(&mut all.series, |kept| kept.number);
    bound(&mut all.studies, |kept| kept.number);
    let text = serde_json::to_string_pretty(&all)?;
    kept_file::write(&folder.join(FILE), &text, unread)
}

/// Keep `lock` for two dates by their Frames of Reference, in place of any kept for the two
/// either way round, or forget it (`None`); the rest of the file as it is, and no more than
/// [`MAX_PLACES`] locks, those written longest ago dropped first.
///
/// # Errors
///
/// When the folder cannot be made or the file cannot be written.
pub(crate) fn save_lock(
    folder: &Path,
    frames: (FrameOfReference, FrameOfReference),
    lock: Option<KeptLock>,
) -> std::io::Result<()> {
    let was = read(folder);
    let unread = was.is_unread();
    let mut all = was.held().unwrap_or_default();
    let (one, other) = frames;
    all.locks.remove(&lock_key((one, other)));
    all.locks.remove(&lock_key((other, one)));
    if let Some(lock) = lock {
        let number = all.next();
        all.locks
            .insert(lock_key(frames), KeptLockEntry { number, lock });
    }
    bound(&mut all.locks, |kept| kept.number);
    let text = serde_json::to_string_pretty(&all)?;
    kept_file::write(&folder.join(FILE), &text, unread)
}

/// Drop the entries written longest ago, by their numbers, until no more than [`MAX_PLACES`]
/// are left. Of two with one number, as only a file changed by hand has, the one whose key
/// comes first goes first.
fn bound<T>(kept: &mut BTreeMap<String, T>, number: impl Fn(&T) -> u64) {
    let over = kept.len().saturating_sub(MAX_PLACES);
    if over == 0 {
        return;
    }
    let mut oldest: Vec<(u64, String)> = kept
        .iter()
        .map(|(key, entry)| (number(entry), key.clone()))
        .collect();
    oldest.sort_unstable();
    for (_, key) in oldest.into_iter().take(over) {
        kept.remove(&key);
    }
}

#[cfg(test)]
mod tests;
