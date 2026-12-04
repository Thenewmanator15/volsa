//! The tests of reading tags, on made-up source files and records.

use super::tags::{By, Tag, in_markdown, in_rust, shown};

/// The tags of a made-up file, which must read without a problem.
fn tags(text: &str) -> Vec<Tag> {
    let (tags, problems) = in_rust("crates/a/src/tests.rs", text);
    assert_eq!(problems, Vec::<String>::new());
    tags
}

fn test(name: &str, ignored: bool) -> By {
    By::Test {
        name: name.to_owned(),
        ignored,
    }
}

#[test]
fn a_tag_above_a_test_names_the_test_and_its_requirements() {
    let read = tags("use x;\n\n/// Shows UI-05.\n#[test]\nfn a_test() {}\n");
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].file, "crates/a/src/tests.rs");
    assert_eq!(read[0].line, 3);
    assert_eq!(read[0].ids, ["UI-05"]);
    assert_eq!(read[0].by, test("a_test", false));
}

#[test]
fn a_tag_names_one_two_or_a_list_of_requirements() {
    assert_eq!(
        shown("/// Shows UI-05."),
        Some(Ok(vec!["UI-05".to_owned()]))
    );
    let two = shown("    /// Shows UI-05 and WP-F1.");
    assert_eq!(two, Some(Ok(vec!["UI-05".to_owned(), "WP-F1".to_owned()])));
    let three = shown("/// Shows A-01, UT-B-02 and C-03.").and_then(Result::ok);
    assert_eq!(
        three,
        Some(vec!["A-01".into(), "UT-B-02".into(), "C-03".into()])
    );
}

#[test]
fn a_doc_line_that_starts_shows_and_then_words_is_no_tag() {
    assert_eq!(shown("/// Shows the panel at the right."), None);
    assert_eq!(shown("/// The test shows UI-05."), None);
    assert_eq!(shown("// Shows UI-05."), None);
}

#[test]
fn a_tag_that_does_not_read_says_how_to_write_it() {
    for wrong in [
        "/// Shows UI-05, and",
        "/// Shows UI-05 or UI-06.",
        "/// Shows UI-05",
    ] {
        assert!(matches!(shown(wrong), Some(Err(_))), "{wrong}");
    }
    let (tags, problems) = in_rust("crates/a/src/t.rs", "/// Shows UI-05\n#[test]\nfn a() {}\n");
    assert!(tags.is_empty());
    let said = "crates/a/src/t.rs:1: the tag does not read as one: write it as \
                `/// Shows UI-05.` or `/// Shows UI-05 and UI-07.`";
    assert_eq!(problems, [said]);
}

#[test]
fn docs_and_attributes_may_stand_between_the_tag_and_the_test() {
    // A line each, quoted: no line of this file may start as a tag does, since the gate reads
    // the tags of xtask's own tests too.
    let text = [
        "mod tests {",
        "    /// Says what it does.",
        "    ///",
        "    /// Shows UI-05.",
        "    /// Shows UI-07.",
        "    #[test]",
        "    #[ignore = \"needs the models\"]",
        "    #[cfg_attr(",
        "        miri,",
        "        ignore",
        "    )]",
        "    fn a_slow_test() {}",
        "}",
    ]
    .join("\n");
    let read = tags(&text);
    assert_eq!(read.len(), 2);
    assert_eq!((read[0].line, read[1].line), (4, 5));
    assert_eq!(read[1].ids, ["UI-07"]);
    assert_eq!(read[1].by, test("a_slow_test", true));
}

#[test]
fn a_test_in_a_proptest_block_is_a_test() {
    let text =
        "proptest! {\n    /// Shows UI-05.\n    #[test]\n    fn any_value(v in 0..9u8) {}\n}\n";
    assert_eq!(tags(text)[0].by, test("any_value", false));
}

#[test]
fn a_tag_on_something_that_is_not_a_test_is_said_to_be() {
    let helper = "/// Shows UI-05.\nfn helper() {}\n";
    assert_eq!(tags(helper)[0].by, By::NotATest);
    let structure = "/// Shows UI-05.\n#[derive(Debug)]\nstruct Made;\n";
    assert_eq!(tags(structure)[0].by, By::NotATest);
    let attributed = "/// Shows UI-05.\n#[must_use]\nfn helper() -> u8 { 1 }\n";
    assert_eq!(tags(attributed)[0].by, By::NotATest);
    let gap = "/// Shows UI-05.\n\n#[test]\nfn a_test() {}\n";
    assert_eq!(tags(gap)[0].by, By::NotATest);
}

#[test]
fn a_recorded_check_shows_a_requirement_by_a_line_in_its_entry() {
    let text = "# Usability\n\n### Recorded check: lit 3D (2026-12-02)\n\nLooked at.\n\n\
                Shows LT-01 and LT-02.\n";
    let (read, problems) = in_markdown("docs/quality/usability.md", text);
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!(read[0].line, 7);
    assert_eq!(read[0].ids, ["LT-01", "LT-02"]);
    let entry = By::Entry("Recorded check: lit 3D (2026-12-02)".to_owned());
    assert_eq!(read[0].by, entry);
    // Words that start with "Shows" and name no requirement are the entry's own.
    assert!(
        in_markdown("m.md", "# M\nShows how fast it is.\n")
            .0
            .is_empty()
    );
}
