//! Reading the tags that say what shows a requirement is met. In a test, a line of its doc
//! comment `/// Shows UI-05.` (or `/// Shows UI-05 and UI-07.`, or `/// Shows UI-05, UI-06
//! and UI-07.`) directly above the `#[test]` function or its other attributes; in a recorded
//! check or a measurement, a line `Shows UI-05.` in its entry.

use super::tables::is_id;

/// What a tag stands on.
#[derive(Debug, PartialEq, Eq)]
pub enum By {
    /// A test, by its name, and whether it is ignored by `cargo test` (run by
    /// `cargo xtask check-models`).
    Test {
        /// The name of the test function.
        name: String,
        /// Whether it is marked `#[ignore]`.
        ignored: bool,
    },
    /// The entry of a recorded check or a measurement, by its heading.
    Entry(String),
    /// Something that is not a test, which is a mistake.
    NotATest,
}

/// One tag: where it is, the requirements it names and what it stands on.
pub struct Tag {
    /// The file it is in, from the root of the repository, with forward slashes.
    pub file: String,
    /// The line it is on, counted from 1.
    pub line: usize,
    /// The requirements it names.
    pub ids: Vec<String>,
    /// What it stands on.
    pub by: By,
}

/// How a tag is written, for a message about one that is not.
const HOW: &str = "write it as `/// Shows UI-05.` or `/// Shows UI-05 and UI-07.`";

/// The tags of a Rust source file, and a problem for each line that starts like a tag and
/// does not read as one.
pub fn in_rust(file: &str, text: &str) -> (Vec<Tag>, Vec<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let (mut tags, mut problems) = (Vec::new(), Vec::new());
    for (index, line) in lines.iter().enumerate() {
        match shown(line) {
            None => {}
            Some(Err(how)) => problems.push(format!("{file}:{}: {how}", index + 1)),
            Some(Ok(ids)) => tags.push(Tag {
                file: file.to_owned(),
                line: index + 1,
                ids,
                by: stood_on(&lines[index + 1..]),
            }),
        }
    }
    (tags, problems)
}

/// The tags of a recorded check or a measurement, each standing on the entry whose heading
/// is the nearest above it, and a problem for each line that does not read as one.
pub fn in_markdown(file: &str, text: &str) -> (Vec<Tag>, Vec<String>) {
    let (mut tags, mut problems, mut heading) = (Vec::new(), Vec::new(), "");
    for (index, line) in text.lines().enumerate() {
        if line.starts_with('#') {
            heading = line.trim_start_matches('#').trim();
        }
        match line.trim().strip_prefix("Shows ").and_then(listed) {
            None => {}
            Some(Err(how)) => problems.push(format!("{file}:{}: {how}", index + 1)),
            Some(Ok(ids)) => tags.push(Tag {
                file: file.to_owned(),
                line: index + 1,
                ids,
                by: By::Entry(heading.to_owned()),
            }),
        }
    }
    (tags, problems)
}

/// The requirements a line of Rust names, if it is a tag: `None` when it is not one, and what
/// to do when it starts like one and does not read as one.
pub fn shown(line: &str) -> Option<Result<Vec<String>, String>> {
    let doc = line.trim().strip_prefix("///")?;
    listed(doc.trim().strip_prefix("Shows ")?)
}

/// The requirements named after `Shows `, when the first word is shaped like a number.
fn listed(words: &str) -> Option<Result<Vec<String>, String>> {
    let first = words.split([' ', ',', '.']).next().unwrap_or_default();
    if !is_id(first) {
        return None;
    }
    let wrong = || format!("the tag does not read as one: {HOW}");
    let Some(list) = words.trim_end().strip_suffix('.') else {
        return Some(Err(wrong()));
    };
    let ids: Vec<String> = list
        .replace(" and ", ", ")
        .split(", ")
        .map(str::to_owned)
        .collect();
    if ids.iter().all(|id| is_id(id)) {
        Some(Ok(ids))
    } else {
        Some(Err(wrong()))
    }
}

/// What the lines after a tag hold: more doc lines and attributes, and then the item they
/// belong to. A test is a function with `#[test]` among its attributes.
fn stood_on(lines: &[&str]) -> By {
    let (mut test, mut ignored, mut open) = (false, false, 0_usize);
    for line in lines {
        let line = line.trim();
        if open > 0 || line.starts_with("#[") {
            test |= line == "#[test]";
            ignored |= open == 0 && line.starts_with("#[ignore");
            open = (open + line.matches('[').count()).saturating_sub(line.matches(']').count());
        } else if !line.starts_with("///") {
            return match line.split_once("fn ") {
                Some((_, rest)) if test => By::Test {
                    name: rest.split(['(', '<']).next().unwrap_or_default().to_owned(),
                    ignored,
                },
                _ => By::NotATest,
            };
        }
    }
    By::NotATest
}
