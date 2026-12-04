//! The trace table, `docs/quality/trace.md`: for each requirement, its first sentence and
//! every test, recorded check and measurement that shows it; then the requirements nothing
//! shows yet.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::REQUIREMENTS;
use super::checks::Records;
use super::tables::first_sentence;
use super::tags::{By, Tag};

/// What the trace says of a requirement nothing shows yet.
const UNMET: &str = "Not yet met: no test, recorded check or measurement shows it.\n";

/// What shows each requirement, by its number, sorted by file and line.
pub fn shown(records: &Records) -> BTreeMap<&str, Vec<&Tag>> {
    let mut shown: BTreeMap<&str, Vec<&Tag>> = BTreeMap::new();
    for tag in &records.tags {
        for id in &tag.ids {
            shown.entry(id.as_str()).or_default().push(tag);
        }
    }
    for tags in shown.values_mut() {
        tags.sort_by(|one, other| (&one.file, one.line).cmp(&(&other.file, other.line)));
    }
    shown
}

/// The requirements nothing shows yet, in the order of the list.
pub fn unmet<'a>(records: &'a Records, shown: &BTreeMap<&str, Vec<&Tag>>) -> Vec<&'a str> {
    let ids = records.requirements.iter().map(|one| one.id.as_str());
    ids.filter(|id| !shown.contains_key(id)).collect()
}

/// The text of the trace table.
pub fn trace(records: &Records) -> String {
    let shown = shown(records);
    let unmet = unmet(records, &shown);
    let count = records.requirements.len();
    let mut text = format!(
        "# Trace of the requirements\n\n\
         `cargo xtask records` writes this file from the requirements in `{REQUIREMENTS}` and \
         the tags that say what shows each: `/// Shows UI-05.` above a test, and `Shows UI-05.` \
         in an entry of `docs/quality/usability.md` or `docs/measurements/`. Do not edit it by \
         hand: `docs/quality/README.md` says how to tag a test.\n\n\
         {count} requirements: {} shown, {} not yet met.\n",
        count - unmet.len(),
        unmet.len()
    );
    let mut section = "";
    for requirement in &records.requirements {
        if requirement.section != section {
            section = &requirement.section;
            let _ = write!(text, "\n## {section}\n");
        }
        let words = first_sentence(&requirement.words);
        let _ = write!(text, "\n### {}\n\n{words}\n\n", requirement.id);
        let tags = shown.get(requirement.id.as_str());
        tags.into_iter()
            .flatten()
            .for_each(|tag| text.push_str(&bullet(tag)));
        if tags.is_none() {
            text.push_str(UNMET);
        }
    }
    text.push_str("\n## Not yet met\n\n");
    for id in unmet {
        let _ = writeln!(text, "- {id}");
    }
    text
}

/// The line of the trace that names what a tag stands on.
fn bullet(tag: &Tag) -> String {
    match &tag.by {
        By::Test { name, ignored } => {
            let note = if *ignored {
                " (ignored; run by `cargo xtask check-models`)"
            } else {
                ""
            };
            format!("- `{}::{name}`{note}\n", tag.file)
        }
        By::Entry(heading) => format!("- `{}`: {heading}\n", tag.file),
        By::NotATest => format!("- `{}`, line {}: not a test\n", tag.file, tag.line),
    }
}
