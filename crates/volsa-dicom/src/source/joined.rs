//! Several exports read as one: the first as it is, and each added one under names of its own.
//!
//! The names of the first export's files do not change. Every file of an added export is
//! named with a prefix that begins with a character no file can be named with ([`ADDED_MARK`])
//! and says which export it came from, so that no name of one export is a name of another.

use std::io::Read;

use volsa_core::VolsaError;

use super::{Entry, SeriesSource};

/// The character every name of an added export begins with. No folder can name a file with
/// it, and a zip's names have it replaced as they are read, so no file of the first export is
/// named as an added one's is.
pub const ADDED_MARK: char = '\0';

/// The prefix of the names of the files of the added export numbered `export`. It ends in a
/// `/`, so a file is still named by its last part alone.
#[must_use]
pub fn added_prefix(export: u64) -> String {
    format!("{ADDED_MARK}{export}/")
}

/// An added export, its files named with a prefix.
pub struct Prefixed {
    prefix: String,
    inner: Box<dyn SeriesSource>,
}

impl Prefixed {
    /// The files of `inner`, each named with `prefix` before its own name.
    #[must_use]
    pub fn new(prefix: String, inner: Box<dyn SeriesSource>) -> Self {
        Self { prefix, inner }
    }

    /// The name `inner` knows a file by, if `name` is one of this export's.
    fn own<'a>(&self, name: &'a str) -> Option<&'a str> {
        name.strip_prefix(self.prefix.as_str())
    }
}

impl SeriesSource for Prefixed {
    fn entries(&mut self) -> Box<dyn Iterator<Item = Result<Entry, VolsaError>> + '_> {
        let prefix = self.prefix.clone();
        Box::new(self.inner.entries().map(move |entry| {
            entry.map(|entry| Entry {
                name: format!("{prefix}{}", entry.name),
                bytes: entry.bytes,
            })
        }))
    }

    fn read(&mut self, name: &str) -> Result<Vec<u8>, VolsaError> {
        let own = self
            .own(name)
            .ok_or_else(|| VolsaError::MissingEntry(name.to_owned()))?;
        self.inner.read(own)
    }

    fn visit_files(
        &mut self,
        visit: &mut dyn FnMut(&str, &mut dyn Read) -> Result<(), VolsaError>,
    ) -> Result<(), VolsaError> {
        let prefix = self.prefix.as_str();
        self.inner
            .visit_files(&mut |name, contents| visit(&format!("{prefix}{name}"), contents))
    }

    fn names(&mut self) -> Option<Vec<String>> {
        let names = self.inner.names()?;
        Some(
            names
                .into_iter()
                .map(|name| format!("{}{name}", self.prefix))
                .collect(),
        )
    }

    fn visit_these(
        &mut self,
        names: &[String],
        visit: &mut dyn FnMut(&str, &mut dyn Read) -> Result<(), VolsaError>,
    ) -> Result<(), VolsaError> {
        let own: Option<Vec<String>> = names
            .iter()
            .map(|name| self.own(name).map(str::to_owned))
            .collect();
        let own = own
            .ok_or_else(|| VolsaError::MissingEntry(names.first().cloned().unwrap_or_default()))?;
        let prefix = self.prefix.as_str();
        self.inner.visit_these(&own, &mut |name, contents| {
            visit(&format!("{prefix}{name}"), contents)
        })
    }

    fn another_reader(&self) -> Option<Box<dyn SeriesSource>> {
        let inner = self.inner.another_reader()?;
        Some(Box::new(Self::new(self.prefix.clone(), inner)))
    }
}

/// The export opened first and one added to it, read as one source: a file is read from the
/// export its name says. A join of a join holds three exports, and so on.
pub struct Joined {
    first: Box<dyn SeriesSource>,
    added: Prefixed,
}

impl Joined {
    /// `added` joined to `open`. When `open` is itself a join, a file of an export it joins is
    /// read through it.
    #[must_use]
    pub fn of(open: Box<dyn SeriesSource>, added: Prefixed) -> Self {
        Self { first: open, added }
    }

    /// The source a file of this name is read from.
    fn holder(&mut self, name: &str) -> &mut dyn SeriesSource {
        if self.added.own(name).is_some() {
            &mut self.added
        } else {
            self.first.as_mut()
        }
    }
}

impl SeriesSource for Joined {
    fn entries(&mut self) -> Box<dyn Iterator<Item = Result<Entry, VolsaError>> + '_> {
        Box::new(self.first.entries().chain(self.added.entries()))
    }

    fn read(&mut self, name: &str) -> Result<Vec<u8>, VolsaError> {
        self.holder(name).read(name)
    }

    fn visit_files(
        &mut self,
        visit: &mut dyn FnMut(&str, &mut dyn Read) -> Result<(), VolsaError>,
    ) -> Result<(), VolsaError> {
        self.first.visit_files(visit)?;
        self.added.visit_files(visit)
    }

    fn another_reader(&self) -> Option<Box<dyn SeriesSource>> {
        let first = self.first.another_reader()?;
        let inner = self.added.inner.another_reader()?;
        let added = Prefixed::new(self.added.prefix.clone(), inner);
        Some(Box::new(Self { first, added }))
    }
}

#[cfg(test)]
mod tests;
