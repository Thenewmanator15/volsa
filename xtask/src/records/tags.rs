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
            None if slipped(comment_of(line)) => {
                problems.push(format!("{file}:{}: {SLIP}: {HOW}", index + 1));
            }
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
    let mut fenced = None;
    for (index, line) in text.lines().enumerate() {
        // A line in a code fence is the fence's text, and never a heading.
        let fence = ["```", "~~~"]
            .into_iter()
            .find(|mark| line.trim_start().starts_with(mark));
        match (fenced, fence) {
            (None, Some(opened)) => fenced = Some(opened),
            (Some(open), Some(closed)) if open == closed => fenced = None,
            (None, None) if line.starts_with('#') => {
                heading = line.trim_start_matches('#').trim();
            }
            _ => {}
        }
        match line.trim().strip_prefix("Shows ").and_then(listed) {
            None if slipped(Some(line.trim())) => {
                let how = "write it as `Shows UI-05.` or `Shows UI-05 and UI-07.`";
                problems.push(format!("{file}:{}: {SLIP}: {how}", index + 1));
            }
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

/// What is said of a line that reads as a tag with a slip in it, which would otherwise be
/// passed by as no tag at all.
const SLIP: &str = "this looks like a tag with a slip in it, and is not read as one";

/// The words of a comment line of Rust, `///`, `//!` or `//`, after the slashes.
fn comment_of(line: &str) -> Option<&str> {
    let words = line.trim().strip_prefix("//")?;
    Some(words.trim_start_matches(['/', '!']).trim())
}

/// Whether `words` read as a tag with a slip in it: a first word one letter from `Shows`
/// (`Show`, `Shown`), in small letters, or with a colon, and then a word shaped like a
/// requirement's number. Asked only of a line that is not a tag.
fn slipped(words: Option<&str>) -> bool {
    let mut words = words.unwrap_or_default().split_whitespace();
    let (Some(first), Some(next)) = (words.next(), words.next()) else {
        return false;
    };
    let first = first.trim_end_matches([':', ',', '.']).to_lowercase();
    is_id(next.trim_end_matches([':', ',', '.'])) && edits(&first, "shows") <= 1
}

/// How many letters must be put in, taken out or changed to make `a` into `b`.
fn edits(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut above: Vec<usize> = (0..=b.len()).collect();
    for (i, from) in a.chars().enumerate() {
        let mut row = vec![i + 1];
        for (j, to) in b.iter().enumerate() {
            let changed = above[j] + usize::from(from != *to);
            row.push(changed.min(above[j + 1] + 1).min(row[j] + 1));
        }
        above = row;
    }
    above[b.len()]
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
