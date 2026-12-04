//! The wording rule for two scans compared: Volsa compares how two scans look, and nothing it
//! says of them reads as finding, detecting or measuring a difference in a person's body. It
//! is released for patients first, with no claim about diagnosis; these words stay out of
//! everything the window says so that a later edit cannot bring them in.

use super::wording_tests::texts;

/// The words no text may hold, whole and whatever their case: words of a difference found in
/// the body between two dates.
const ABOUT_A_DIFFERENCE: [&str; 24] = [
    "change",
    "changes",
    "changed",
    "changing",
    "grown",
    "grow",
    "grows",
    "growth",
    "new",
    "progress",
    "progression",
    "progressed",
    "worse",
    "worsened",
    "better",
    "improved",
    "improvement",
    "shrunk",
    "shrinkage",
    "shrinking",
    "detect",
    "detected",
    "difference",
    "differences",
];

/// The words of a difference `text` holds, each as written in lower case.
fn differences_in(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let words = lower.split(|letter: char| !letter.is_alphanumeric());
    let held = words.filter(|word| ABOUT_A_DIFFERENCE.contains(word));
    held.map(str::to_owned).collect()
}

/// Shows WP-17.
#[test]
fn the_check_catches_each_word_of_a_difference_and_lets_older_and_newer_through() {
    for word in ABOUT_A_DIFFERENCE {
        assert_eq!(differences_in(&format!("A {word}.")), [word]);
    }
    assert_eq!(
        differences_in("Newer scan, older scan: compared as scanned"),
        Vec::<String>::new()
    );
}

/// Shows WP-17 and WP-H12.
#[test]
fn nothing_the_window_says_of_two_scans_speaks_of_a_difference_in_the_body() {
    let texts = texts();
    let comparing = |(from, text): &&(String, String)| {
        let about = [
            "compare",
            "add.",
            "scan compared",
            "lined up",
            "line these up",
        ];
        crate::compare::SAID.contains(&text.as_str())
            || about
                .iter()
                .any(|word| from.contains(word) || text.contains(word))
    };
    let checked: Vec<_> = texts.iter().filter(comparing).collect();
    assert!(
        checked.len() > 25,
        "only {} texts are checked",
        checked.len()
    );
    let mut found = Vec::new();
    for (from, text) in checked {
        for word in differences_in(text) {
            found.push(format!("{word:?} in {from}: {text}"));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
