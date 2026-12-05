//! The tests of the trace table and of holding a written file to the committed one.

use super::checks::Records;
use super::tables::{Requirement, requirements};
use super::tags::{By, Tag};
use super::trace::trace;
use super::{OUT_OF_DATE, held_to};

const LIST: &str = "## UI: the window

| No. | Requirement | Design | Risk | Notes |
|---|---|---|---|---|
| UI-01 | The window has a bar. It is at the top. | | | |
| UI-02 | The disclaimer is on screen. | | | |

## SL: sliders

| ID | Requirement | Usability | Risk | Verified by |
|---|---|---|---|---|
| SL-01 | The View tab has sliders. | | | |
";

fn tag(file: &str, line: usize, ids: &[&str], by: By) -> Tag {
    let ids = ids.iter().map(|id| (*id).to_owned()).collect();
    let file = file.to_owned();
    Tag {
        file,
        line,
        ids,
        by,
    }
}

fn made_up() -> Records {
    let requirements: Vec<Requirement> = requirements(LIST);
    let test = |name: &str, ignored| By::Test {
        name: name.to_owned(),
        ignored,
    };
    let tags = vec![
        tag(
            "crates/b/src/tests.rs",
            9,
            &["UI-01", "SL-01"],
            test("b_test", false),
        ),
        tag(
            "crates/a/src/tests.rs",
            4,
            &["UI-01"],
            test("a_slow_test", true),
        ),
        tag(
            "docs/quality/usability.md",
            30,
            &["SL-01"],
            By::Entry("Lit 3D".to_owned()),
        ),
    ];
    Records {
        requirements,
        risks: Vec::new(),
        tags,
    }
}

#[test]
fn each_requirement_is_listed_under_its_section_with_what_shows_it() {
    let written = trace(&made_up());
    let ui = "## UI: the window\n\n### UI-01\n\nThe window has a bar.\n\n\
              - `crates/a/src/tests.rs::a_slow_test` (ignored: the gate does not run it)\n\
              - `crates/b/src/tests.rs::b_test`\n\n\
              ### UI-02\n\nThe disclaimer is on screen.\n\n\
              Not shown by a test, recorded check or measurement: its Notes say whether it is \
              shown another way, such as by reading, or is not yet met.\n\n";
    assert!(written.contains(ui), "{written}");
    let sl = "## SL: sliders\n\n### SL-01\n\nThe View tab has sliders.\n\n\
              - `crates/b/src/tests.rs::b_test`\n\
              - `docs/quality/usability.md`: Lit 3D\n\n";
    assert!(written.contains(sl), "{written}");
}

#[test]
fn the_trace_ends_with_the_requirements_nothing_shows() {
    let written = trace(&made_up());
    let counted = "3 requirements: 2 shown by a test, recorded check or measurement, 1 not.\n";
    assert!(written.contains(counted), "{written}");
    let listed = "## Not shown by a test, recorded check or measurement\n\n- UI-02\n";
    assert!(written.ends_with(listed), "{written}");
}

#[test]
fn the_trace_is_the_same_however_the_tags_were_found() {
    let mut reversed = made_up();
    reversed.tags.reverse();
    assert_eq!(trace(&reversed), trace(&made_up()));
}

#[test]
fn a_written_file_is_held_to_the_committed_one_whatever_ends_its_lines() {
    let file = "docs/quality/trace.md";
    assert_eq!(
        held_to(file, Some("a\r\nb\r\n"), "a\nb\n", "records", OUT_OF_DATE),
        Ok(())
    );
    let stale = "docs/quality/trace.md is out of date: run `cargo xtask records` and commit the \
                 file";
    assert_eq!(
        held_to(file, Some("a\n"), "b\n", "records", OUT_OF_DATE),
        Err(stale.to_owned())
    );
    let missing = "docs/quality/trace.md is missing: run `cargo xtask records` and commit the \
                   file";
    assert_eq!(
        held_to(file, None, "b\n", "records", OUT_OF_DATE),
        Err(missing.to_owned())
    );
}
