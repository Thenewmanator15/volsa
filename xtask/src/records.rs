//! The records Volsa keeps in the spirit of IEC 62304 and ISO 14971, held to the code.
//!
//! A test shows a requirement by a line `/// Shows UI-05.` in its doc comment; a recorded
//! check in `docs/quality/usability.md`, or a measurement in `docs/measurements/`, by a line
//! `Shows UI-05.` in its entry. `cargo xtask records` checks the tags, the requirements and the
//! risks against each other and writes `docs/quality/trace.md` from them; `cargo xtask check`
//! fails on any problem, and when the committed trace is not what would be written now.
//! `docs/quality/README.md` says the same for a contributor.

mod checks;
#[cfg(test)]
mod checks_tests;
pub mod release;
#[cfg(test)]
mod release_tests;
pub mod sbom;
#[cfg(test)]
mod sbom_tests;
mod tables;
#[cfg(test)]
mod tables_tests;
mod tags;
#[cfg(test)]
mod tags_tests;
mod trace;
#[cfg(test)]
mod trace_tests;

use std::fs;
use std::path::{Path, PathBuf};

pub use checks::Records;

/// The list of requirements, from the root of the repository.
pub const REQUIREMENTS: &str = "docs/quality/requirements.md";
/// The risk register, from the root of the repository.
pub const RISKS: &str = "docs/quality/risk-register.md";
/// The trace table, from the root of the repository.
pub const TRACE: &str = "docs/quality/trace.md";
/// The recorded checks, from the root of the repository.
const USABILITY: &str = "docs/quality/usability.md";
/// The folder of the measurements, from the root of the repository.
const MEASUREMENTS: &str = "docs/measurements";

/// `cargo xtask records`: check the records and write the trace afresh.
pub fn write() -> Result<(), String> {
    let records = gather()?;
    sound(&records)?;
    let written = trace::trace(&records);
    let path = crate::workspace_root().join(TRACE);
    fs::write(&path, &written).map_err(|error| format!("could not write {TRACE}: {error}"))?;
    println!("wrote {TRACE}, {} requirements", records.requirements.len());
    Ok(())
}

/// Part of `cargo xtask check`: the records have no problem, and the committed trace is what
/// [`write()`] would write now.
pub fn up_to_date() -> Result<(), String> {
    println!("\n==> {TRACE} traces every requirement to the tests that show it");
    let records = gather()?;
    sound(&records)?;
    let committed = fs::read_to_string(crate::workspace_root().join(TRACE)).ok();
    let now = trace::trace(&records);
    held_to(TRACE, committed.as_deref(), &now, "records", OUT_OF_DATE)
}

/// Whether a line of Rust is a requirement tag, `/// Shows UI-05.`, and nothing else.
pub fn is_tag(line: &str) -> bool {
    matches!(tags::shown(line), Some(Ok(_)))
}

/// What is said of a committed record that is there and not what would be written now.
pub const OUT_OF_DATE: &str = "is out of date";

/// Whether a committed file is the same as the one `cargo xtask <task>` writes now, whatever
/// ends its lines; if it is not, a sentence that says what to do, saying `stale` of one that
/// is there and out of date. The trace, the parts list and the notices are each held so.
pub fn held_to(
    file: &str,
    committed: Option<&str>,
    now: &str,
    task: &str,
    stale: &str,
) -> Result<(), String> {
    let same = committed.is_some_and(|committed| committed.replace("\r\n", "\n") == now);
    let how = match committed {
        _ if same => return Ok(()),
        Some(_) => stale,
        None => "is missing",
    };
    Err(format!(
        "{file} {how}: run `cargo xtask {task}` and commit the file"
    ))
}

/// Nothing, or every problem in the records, a line each.
fn sound(records: &Records) -> Result<(), String> {
    let problems = checks::problems(records);
    if problems.is_empty() {
        return Ok(());
    }
    let count = problems.len();
    Err(format!(
        "{count} problems in the records:\n{}",
        problems.join("\n")
    ))
}

/// The requirements, the risks and every tag, read from the repository as it is now: the tags
/// of the tests under `crates/` and `xtask/`, and of the recorded checks and measurements.
pub fn gather() -> Result<Records, String> {
    let root = crate::workspace_root();
    let (mut tags, mut problems) = (Vec::new(), Vec::new());
    let mut sources = Vec::new();
    for folder in ["crates", "xtask"] {
        crate::rust_files(&root.join(folder), &mut sources)?;
    }
    for path in sources {
        let (found, wrong) = tags::in_rust(&relative(&root, &path), &read(&path)?);
        tags.extend(found);
        problems.extend(wrong);
    }
    for path in markdown(&root)? {
        let (found, wrong) = tags::in_markdown(&relative(&root, &path), &read(&path)?);
        tags.extend(found);
        problems.extend(wrong);
    }
    if !problems.is_empty() {
        return Err(format!("tags that do not read:\n{}", problems.join("\n")));
    }
    Ok(Records {
        requirements: tables::requirements(&read(&root.join(REQUIREMENTS))?),
        risks: tables::risks(&read(&root.join(RISKS))?),
        tags,
    })
}

/// The recorded checks and the measurements, sorted.
fn markdown(root: &Path) -> Result<Vec<PathBuf>, String> {
    let unlisted = |error| format!("could not list {MEASUREMENTS}: {error}");
    let mut found = vec![root.join(USABILITY)];
    for entry in fs::read_dir(root.join(MEASUREMENTS)).map_err(unlisted)? {
        let path = entry.map_err(unlisted)?.path();
        if path.extension().is_some_and(|ending| ending == "md") {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// A path from the root of the repository, with forward slashes.
fn relative(root: &Path, path: &Path) -> String {
    let inside = path.strip_prefix(root).unwrap_or(path);
    inside.to_string_lossy().replace('\\', "/")
}

/// The text of a file.
fn read(path: &Path) -> Result<String, String> {
    let unread = |error| format!("could not read {}: {error}", path.display());
    fs::read_to_string(path).map_err(unread)
}
