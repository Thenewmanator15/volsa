//! The tests of reading the requirements and risks tables, on made-up tables.

use super::tables::{first_sentence, ids_in, requirements, risks, series};

const REQUIREMENTS: &str = "# Requirements

Words before the first table.

## UI: the window (design: made-up.md)

| No. | Requirement | Design | Risk | Notes |
|---|---|---|---|---|
| UI-01 | The window has a bar. It is at the top. | 7.1 | | a test |
| UI-02 | The disclaimer is on screen. | 7.1 | R-UI-01, R-UI-02 | |

| UI-03 | A row set apart by a blank line is still one. | | | |

## SL: sliders (13 November 2026)

| ID | Requirement | Usability | Risk | Verified by |
|---|---|---|---|---|
| SL-01 | The View tab has sliders. | | R-UI-01 | |
";

#[test]
fn both_layouts_of_the_requirements_table_are_read_alike() {
    let read = requirements(REQUIREMENTS);
    let ids: Vec<&str> = read.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["UI-01", "UI-02", "UI-03", "SL-01"]);
    let first = &read[0];
    assert_eq!(first.section, "UI: the window (design: made-up.md)");
    assert_eq!(first.words, "The window has a bar. It is at the top.");
    assert_eq!(first.risks, "");
    assert_eq!(first.line, 9);
    assert_eq!(read[1].risks, "R-UI-01, R-UI-02");
    assert_eq!(read[3].section, "SL: sliders (13 November 2026)");
    assert_eq!(read[3].line, 18);
}

#[test]
fn a_document_without_tables_has_no_requirements() {
    assert!(requirements("# Nothing\n\nNo table here. | Not | one |\n").is_empty());
}

const RISKS: &str = "# Risk register

## UI: the window

| No. | Hazard and how harm could follow | Severity / likelihood before | Control | Checked by | After |
|---|---|---|---|---|---|
| R-UI-01 | A name misleads. | serious / possible | Names from words (UI-11). | UI-10's tests. | serious / rare |
| R-UI-02 | A value misleads. | serious / possible | HU only (UI-19). | Tests, `a.rs::b`. | serious / rare |
";

#[test]
fn a_risk_names_what_its_control_and_its_checks_name() {
    let read = risks(RISKS);
    let ids: Vec<&str> = read.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["R-UI-01", "R-UI-02"]);
    assert_eq!(read[0].names, "Names from words (UI-11). UI-10's tests.");
    assert_eq!(read[0].line, 7);
}

#[test]
fn an_id_is_a_capitalised_word_with_a_hyphen_that_ends_in_a_digit() {
    let text = "UI-05, WP-F1 and UTF-8 (R-UI-02); SHA-256 UT-B-04's tests, x-1, UI-, Abc";
    let found = ids_in(text);
    let ids = ["UI-05", "WP-F1", "UTF-8", "R-UI-02", "SHA-256", "UT-B-04"];
    assert_eq!(found, ids);
}

#[test]
fn the_series_of_an_id_is_the_id_without_its_last_digits() {
    assert_eq!(series("WP-F12"), "WP-F");
    assert_eq!(series("UI-05"), "UI-");
    assert_eq!(series("UT-B-04"), "UT-B-");
}

#[test]
fn the_first_sentence_ends_at_a_full_stop_that_a_space_follows() {
    assert_eq!(first_sentence("Is on screen. Then more."), "Is on screen.");
    let quoted = "The words \"Not for diagnostic use.\" are shown. Always.";
    assert_eq!(
        first_sentence(quoted),
        "The words \"Not for diagnostic use.\" are shown."
    );
    assert_eq!(first_sentence("No full stop"), "No full stop");
}
