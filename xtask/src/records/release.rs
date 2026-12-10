//! The release record, `docs/releases/<version>.md`: `cargo xtask record` runs the gate and,
//! only if it passes, writes what was released and what was checked: the version, commit and
//! date, the gate's counts, the requirements shown and those nothing shows, the risks, and the parts
//! list's count and checksum. It refuses a working tree with changes not committed, since the
//! record names a commit, and a version whose record is written already, unless asked
//! `--again`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use super::checks::Records;
use super::tables::first_sentence;
use super::trace::{shown, unmet};
use super::{REQUIREMENTS, RISKS, TRACE, sbom};
use crate::Counts;

/// The folder of the release records, from the root of the repository.
const RELEASES: &str = "docs/releases";
/// What `cargo xtask record` is asked, to write a version's record again.
const AGAIN: &str = "--again";

/// What a release record states beyond the records themselves.
pub struct Facts {
    /// The version released.
    pub version: String,
    /// The commit checked.
    pub commit: String,
    /// The day the record was made, as `YYYY-MM-DD`, in UTC.
    pub date: String,
    /// What the gate's test run counted.
    pub counts: Counts,
    /// How many parts the parts list names.
    pub parts: usize,
    /// The SHA-256 of the parts list, as git holds it (its lines ended by LF), in hex.
    pub sbom_sha256: String,
}

/// `cargo xtask record`: run the gate on a committed tree and write the release record. A
/// record already written for the version is kept, before the gate is run, unless `asked` is
/// [`AGAIN`].
pub fn make(asked: &[String]) -> Result<(), String> {
    let again = replace_asked(asked)?;
    let file = format!("{RELEASES}/{}.md", env!("CARGO_PKG_VERSION"));
    may_write(&file, crate::workspace_root().join(&file).exists(), again)?;
    if !git(&["status", "--porcelain"])?.trim().is_empty() {
        let why = "so that the record names the commit that was checked";
        return Err(format!(
            "the working tree has changes not committed: commit them first, {why}"
        ));
    }
    // A release is checked in full: the tests that draw on a graphics device run too.
    let counts = crate::check(true)?;
    let records = super::gather()?;
    let (parts, sbom_sha256) = parts_list()?;
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH);
    let facts = Facts {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        commit: git(&["rev-parse", "HEAD"])?.trim().to_owned(),
        date: date(seconds.map_or(0, |since| since.as_secs())),
        counts,
        parts,
        sbom_sha256,
    };
    let folder = crate::workspace_root().join(RELEASES);
    let unwritten = |error| format!("could not write {file}: {error}");
    fs::create_dir_all(&folder).map_err(unwritten)?;
    fs::write(
        crate::workspace_root().join(&file),
        record(&facts, &records),
    )
    .map_err(unwritten)?;
    println!("\nwrote {file}: commit it");
    Ok(())
}

/// Whether `cargo xtask record` was asked to write a record again: nothing asked, or
/// [`AGAIN`]. Anything else is refused, so that a misspelt option is not passed by.
///
/// # Errors
///
/// Anything asked but [`AGAIN`], with how to ask.
pub fn replace_asked(asked: &[String]) -> Result<bool, String> {
    match asked {
        [] => Ok(false),
        [option] if option == AGAIN => Ok(true),
        _ => Err(format!("usage: cargo xtask record [{AGAIN}]")),
    }
}

/// Whether the record `file` may be written: unless one `exists` already and writing it
/// `again` was not asked, since a record says what was checked and released.
///
/// # Errors
///
/// When the record is there and was not asked to be written again, saying how to ask.
pub fn may_write(file: &str, exists: bool, again: bool) -> Result<(), String> {
    if exists && !again {
        return Err(format!(
            "{file} is written already, for a release checked before: it is kept. To write it \
             again for this commit, run `cargo xtask record {AGAIN}`"
        ));
    }
    Ok(())
}

/// How many parts the committed parts list names, and its SHA-256 in hex, taken of the file
/// with its lines ended by LF, as git holds it, so that it is the same on every computer.
fn parts_list() -> Result<(usize, String), String> {
    let unread = |error: String| format!("could not read {}: {error}", sbom::FILE);
    let list = fs::read_to_string(crate::workspace_root().join(sbom::FILE));
    let list = list
        .map_err(|error| unread(error.to_string()))?
        .replace("\r\n", "\n");
    let parsed: serde_json::Value =
        serde_json::from_str(&list).map_err(|error| unread(error.to_string()))?;
    let parts = parsed["components"].as_array().map_or(0, Vec::len);
    let hashed = Sha256::digest(list.as_bytes());
    let hex = hashed.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    });
    Ok((parts, hex))
}

/// What git prints when run with `args` at the root of the repository.
fn git(args: &[&str]) -> Result<String, String> {
    let shown = format!("git {}", args.join(" "));
    let output = Command::new("git")
        .args(args)
        .current_dir(crate::workspace_root())
        .output()
        .map_err(|error| format!("could not start `{shown}`: {error}"))?;
    if !output.status.success() {
        return Err(format!("`{shown}` failed"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The text of the release record.
pub fn record(facts: &Facts, records: &Records) -> String {
    let shown = shown(records);
    let unmet = unmet(records, &shown);
    let total = records.requirements.len();
    let risks: BTreeSet<&str> = records.risks.iter().map(|risk| risk.id.as_str()).collect();
    let Counts {
        passed,
        failed,
        ignored,
    } = facts.counts;
    let mut text = format!(
        "# Release record: Volsa {}\n\n\
         `cargo xtask record` wrote this record after the gate passed. Do not edit it by hand.\n\n\
         - Version: {}\n\
         - Commit: `{}`\n\
         - Date: {}\n\
         - The gate, `cargo xtask check`: {passed} tests passed, {failed} failed, {ignored} \
         ignored.\n\n\
         ## Requirements\n\n\
         {} of {total} requirements are shown by a test, recorded check or measurement \
         (`{TRACE}`). The other {} are listed here; the Notes of each in `{REQUIREMENTS}` say \
         whether it is shown another way, such as by reading, or is not yet met:\n\n",
        facts.version,
        facts.version,
        facts.commit,
        facts.date,
        total - unmet.len(),
        unmet.len()
    );
    for requirement in records
        .requirements
        .iter()
        .filter(|r| unmet.contains(&r.id.as_str()))
    {
        let _ = writeln!(
            text,
            "- {}: {}",
            requirement.id,
            first_sentence(&requirement.words)
        );
    }
    let _ = write!(
        text,
        "\n## Risks\n\n{} risks are in `{RISKS}`.\n\n\
         ## Parts list\n\n\
         `{}`: {} parts, SHA-256 `{}` (of the file with its lines ended by LF, as git holds \
         it).\n",
        risks.len(),
        sbom::FILE,
        facts.parts,
        facts.sbom_sha256
    );
    text
}

/// The day, as `YYYY-MM-DD` in UTC, that a time given in seconds since 1970 falls on: the
/// civil calendar from a count of days, after Howard Hinnant's `civil_from_days`.
pub fn date(seconds: u64) -> String {
    let days = seconds / 86_400 + 719_468;
    let era = days / 146_097;
    let of_era = days - era * 146_097;
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
