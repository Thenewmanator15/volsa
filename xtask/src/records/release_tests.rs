//! The tests of the release record, on made-up facts and records.

use super::checks::Records;
use super::release::{Facts, date, may_write, record, replace_asked};
use super::tables::{requirements, risks};
use super::tags::{By, Tag};
use crate::Counts;

const LIST: &str = "## UI: the window

| No. | Requirement | Design | Risk | Notes |
|---|---|---|---|---|
| UI-01 | The window has a bar. It is at the top. | | | |
| UI-02 | The disclaimer is on screen. | | | |
| UI-03 | Search finds every action. | | | |
";

const REGISTER: &str = "## UI

| No. | Hazard | Severity | Control | Checked by | After |
|---|---|---|---|---|---|
| R-UI-01 | A name misleads. | serious | UI-01. | Tests. | rare |
| R-UI-02 | A value misleads. | serious | UI-02. | Tests. | rare |

| R-UI-02 | A value misleads, said again. | serious | UI-02. | Tests. | rare |
";

fn made_up() -> Records {
    let tag = |ids: &[&str]| Tag {
        file: "crates/a/src/tests.rs".to_owned(),
        line: 3,
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        by: By::Test {
            name: "a_test".to_owned(),
            ignored: false,
        },
    };
    Records {
        requirements: requirements(LIST),
        risks: risks(REGISTER),
        tags: vec![tag(&["UI-01"]), tag(&["UI-03"])],
    }
}

fn facts() -> Facts {
    Facts {
        version: "9.9.9".to_owned(),
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        date: "2026-12-04".to_owned(),
        counts: Counts {
            passed: 3120,
            failed: 0,
            ignored: 14,
        },
        parts: 216,
        sbom_sha256: "ab".repeat(32),
    }
}

#[test]
fn the_record_says_what_was_released_and_what_the_gate_counted() {
    let written = record(&facts(), &made_up());
    assert!(
        written.starts_with("# Release record: Volsa 9.9.9\n"),
        "{written}"
    );
    for said in [
        "- Commit: `0123456789abcdef0123456789abcdef01234567`\n",
        "- Date: 2026-12-04\n",
        "- The gate, `cargo xtask check`: 3120 tests passed, 0 failed, 14 ignored.\n",
    ] {
        assert!(written.contains(said), "{said} in {written}");
    }
}

#[test]
fn the_record_lists_the_requirements_nothing_shows_and_counts_the_risks() {
    let written = record(&facts(), &made_up());
    assert!(
        written.contains("2 of 3 requirements are shown by a test, recorded check or measurement"),
        "{written}"
    );
    assert!(
        written.contains("\n- UI-02: The disclaimer is on screen.\n"),
        "{written}"
    );
    assert!(!written.contains("- UI-01"), "{written}");
    // A risk written twice is one risk.
    assert!(
        written.contains("2 risks are in `docs/quality/risk-register.md`"),
        "{written}"
    );
}

#[test]
fn the_record_names_the_parts_list_by_its_count_and_checksum() {
    let written = record(&facts(), &made_up());
    let said = format!("`sbom.cdx.json`: 216 parts, SHA-256 `{}`", "ab".repeat(32));
    assert!(written.contains(&said), "{written}");
}

#[test]
fn a_time_is_the_day_it_falls_on_in_utc() {
    assert_eq!(date(0), "1970-01-01");
    assert_eq!(date(951_782_400), "2000-02-29");
    assert_eq!(date(1_796_342_400), "2026-12-04");
    assert_eq!(date(1_796_342_400 + 86_399), "2026-12-04");
    assert_eq!(date(4_107_542_400), "2100-03-01");
}

#[test]
fn a_record_already_written_is_kept_unless_asked_to_write_it_again() {
    let file = "docs/releases/9.9.9.md";
    assert_eq!(may_write(file, false, false), Ok(()), "none yet");
    let refused = may_write(file, true, false).expect_err("one is there");
    assert!(
        refused.contains(file) && refused.contains("--again"),
        "{refused}"
    );
    assert_eq!(may_write(file, true, true), Ok(()), "asked");
}

#[test]
fn record_is_asked_again_only_by_its_option_and_refuses_any_other() {
    assert_eq!(replace_asked(&[]), Ok(false));
    assert_eq!(replace_asked(&["--again".to_owned()]), Ok(true));
    for wrong in [
        vec!["--agian".to_owned()],
        vec!["--again".to_owned(), "x".to_owned()],
    ] {
        assert!(replace_asked(&wrong).is_err(), "{wrong:?}");
    }
}
