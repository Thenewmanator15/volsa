//! The checks: every tag names a requirement and stands on a test, every risk a requirement
//! names is in the register, every requirement a risk names is in the list, and no
//! requirement's number is used twice. Each problem names the file and the line, what is
//! wrong and what to do.

use std::collections::{BTreeMap, BTreeSet};

use super::tables::{Requirement, Risk, ids_in};
use super::tags::{By, Tag};
use super::{REQUIREMENTS, RISKS};

/// What the records hold: the requirements, the risks and every tag.
pub struct Records {
    /// The requirements, in the order of the list.
    pub requirements: Vec<Requirement>,
    /// The risks, in the order of the register.
    pub risks: Vec<Risk>,
    /// Every tag, in the tests and in the recorded checks and measurements.
    pub tags: Vec<Tag>,
}

/// How to mend a number that names no requirement.
const NO_REQUIREMENT: &str = "write the number as the requirements table has it, or add the \
                              requirement";

/// Every problem in the records, in the order: tags, requirements, risks.
pub fn problems(records: &Records) -> Vec<String> {
    let mut found = tags(records);
    found.extend(requirements(records));
    found.extend(risks(records));
    found
}

/// A tag that names no requirement, or stands on something that is not a test.
fn tags(records: &Records) -> Vec<String> {
    let known: BTreeSet<&str> = records.requirements.iter().map(|r| r.id.as_str()).collect();
    let mut found = Vec::new();
    for tag in &records.tags {
        let place = format!("{}:{}", tag.file, tag.line);
        for id in tag.ids.iter().filter(|id| !known.contains(id.as_str())) {
            found.push(format!(
                "{place}: the tag names {id}, which is not a requirement in {REQUIREMENTS}; \
                 {NO_REQUIREMENT}"
            ));
        }
        if tag.by == By::NotATest {
            let what = "the tag is not on a test: put it directly above a #[test] function";
            found.push(format!("{place}: {what}"));
        }
    }
    found
}

/// Each number used again in `file`, after its first row: `rows` are each row's number and
/// line, in order.
fn used_again<'a>(file: &str, rows: impl Iterator<Item = (&'a str, usize)>) -> Vec<String> {
    let mut first = BTreeMap::new();
    let mut found = Vec::new();
    for (id, line) in rows {
        let before = *first.entry(id).or_insert(line);
        if before != line {
            found.push(format!(
                "{file}:{line}: {id} is used again, first on line {before}; give one of them \
                 the next free number, or remove the row written twice"
            ));
        }
    }
    found
}

/// A requirement whose number was used before, or that names a risk not in the register.
fn requirements(records: &Records) -> Vec<String> {
    let known: BTreeSet<&str> = records.risks.iter().map(|risk| risk.id.as_str()).collect();
    let rows = records.requirements.iter();
    let mut found = used_again(REQUIREMENTS, rows.map(|one| (one.id.as_str(), one.line)));
    for requirement in &records.requirements {
        let (id, line) = (&requirement.id, requirement.line);
        for risk in ids_in(&requirement.risks)
            .into_iter()
            .filter(|r| !known.contains(r))
        {
            found.push(format!(
                "{REQUIREMENTS}:{line}: {id} names the risk {risk}, which is not in {RISKS}; \
                 write the number as the register has it, or add the risk"
            ));
        }
    }
    found
}

/// Words in the risk register shaped like a requirement's number that are not one: budgets of
/// the large-scans design, and a security note.
const NOT_REQUIREMENTS: [&str; 2] = ["B5-B7", "S-DICOM-01"];

/// A risk whose number was used before, or that names a requirement not in the list: any word
/// shaped like a number that is not a risk's (`R-…`), nor in [`NOT_REQUIREMENTS`].
fn risks(records: &Records) -> Vec<String> {
    let known: BTreeSet<&str> = records.requirements.iter().map(|r| r.id.as_str()).collect();
    let rows = records.risks.iter();
    let mut found = used_again(RISKS, rows.map(|risk| (risk.id.as_str(), risk.line)));
    let other = |id: &&str| id.starts_with("R-") || NOT_REQUIREMENTS.contains(id);
    for risk in &records.risks {
        let named = ids_in(&risk.names).into_iter();
        for id in named.filter(|id| !other(id) && !known.contains(id)) {
            found.push(format!(
                "{RISKS}:{}: {} names {id}, which is not a requirement in {REQUIREMENTS}; \
                 {NO_REQUIREMENT}, or add it to NOT_REQUIREMENTS in xtask/src/records/checks.rs \
                 if it is not meant as one",
                risk.line, risk.id
            ));
        }
    }
    found
}
