//! The tests of the checks, one for each mistake they find, on made-up records.

use super::checks::{Records, problems};
use super::tables::{Requirement, Risk};
use super::tags::{By, Tag};

fn requirement(id: &str, risks: &str, line: usize) -> Requirement {
    Requirement {
        id: id.to_owned(),
        section: "UI: the window".to_owned(),
        words: "Does something.".to_owned(),
        risks: risks.to_owned(),
        line,
    }
}

fn risk(id: &str, names: &str, line: usize) -> Risk {
    Risk {
        id: id.to_owned(),
        names: names.to_owned(),
        line,
    }
}

fn tag(ids: &[&str], by: By) -> Tag {
    Tag {
        file: "crates/a/src/tests.rs".to_owned(),
        line: 3,
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        by,
    }
}

fn a_test() -> By {
    By::Test {
        name: "a_test".to_owned(),
        ignored: false,
    }
}

/// Records with nothing wrong in them, to break one thing at a time.
fn sound() -> Records {
    Records {
        requirements: vec![
            requirement("UI-01", "", 10),
            requirement("UI-02", "R-UI-01", 11),
            requirement("WP-F1", "R-UI-01, R-UI-02", 12),
        ],
        risks: vec![
            risk(
                "R-UI-01",
                "Names from words (UI-01, WP-F1); UTF-8 and SHA-256.",
                20,
            ),
            risk("R-UI-02", "UI-01 to UI-02's tests.", 21),
        ],
        tags: vec![tag(&["UI-01", "WP-F1"], a_test())],
    }
}

#[test]
fn sound_records_have_no_problems() {
    assert_eq!(problems(&sound()), Vec::<String>::new());
}

#[test]
fn a_tag_that_names_no_requirement_is_a_problem() {
    let mut records = sound();
    records.tags.push(tag(&["UI-01", "UI-99"], a_test()));
    let said = "crates/a/src/tests.rs:3: the tag names UI-99, which is not a requirement in \
                docs/quality/requirements.md; write the number as the requirements table has \
                it, or add the requirement";
    assert_eq!(problems(&records), [said]);
}

#[test]
fn a_tag_on_something_that_is_not_a_test_is_a_problem() {
    let mut records = sound();
    records.tags.push(tag(&["UI-01"], By::NotATest));
    let said = "crates/a/src/tests.rs:3: the tag is not on a test: put it directly above a \
                #[test] function";
    assert_eq!(problems(&records), [said]);
}

#[test]
fn a_requirement_that_names_a_risk_not_in_the_register_is_a_problem() {
    let mut records = sound();
    records
        .requirements
        .push(requirement("UI-03", "R-UI-01, R-UI-99", 13));
    let said = "docs/quality/requirements.md:13: UI-03 names the risk R-UI-99, which is not in \
                docs/quality/risk-register.md; write the number as the register has it, or add \
                the risk";
    assert_eq!(problems(&records), [said]);
}

#[test]
fn a_risk_that_names_a_requirement_not_in_the_list_is_a_problem() {
    let mut records = sound();
    records
        .risks
        .push(risk("R-UI-03", "WP-F2 and UI-02's tests.", 22));
    let said = "docs/quality/risk-register.md:22: R-UI-03 names WP-F2, which is not a \
                requirement in docs/quality/requirements.md; write the number as the \
                requirements table has it, or add the requirement";
    assert_eq!(problems(&records), [said]);
}

#[test]
fn a_requirement_number_used_twice_is_a_problem() {
    let mut records = sound();
    records.requirements.push(requirement("UI-02", "", 30));
    let said = "docs/quality/requirements.md:30: UI-02 is used again, first on line 11; give \
                one of them the next free number";
    assert_eq!(problems(&records), [said]);
}
