//! The one-time move of the test paths written in the requirements' "Shown by" cells into tags
//! in the tests (`cargo xtask move-tags`, and `--apply` to write). Run once, then deleted; it
//! stays in the history.
//!
//! A cell's backticked `path/file.rs::name`, `path/file.rs::module::name` and `::name` (the
//! file named before) are read; a path is taken from the section's "Paths are under `X`",
//! else from the root, else from the one source file that ends in it. The test is a `#[test]`
//! function of that name in the file or under its module folder, else the one test of that
//! name anywhere (listed as found elsewhere), else it is listed as unresolved. Each test found
//! is given one tag naming all its requirements; each run of paths in a cell becomes "a test"
//! or "tests", and the column is renamed "Notes".

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::tables::requirements;
use super::{REQUIREMENTS, read, relative};

/// Renamed tests found by hand: the old path as the cell writes it (after its base), and the
/// file and name of the test that took its place.
const RENAMED: [(&str, &str, &str); 4] = [
    (
        "crates/volsa-app/src/ui/tabs/tools/tests.rs::the_tools_tab_lists_labelling_under_part_of_volsa",
        "crates/volsa-app/src/ui/tabs/tools/tests.rs",
        "the_tools_tab_lists_labelling_under_part_of_volsa_and_then_what_was_added",
    ),
    (
        "crates/volsa-app/src/ui/tabs/tools/tests.rs::a_tool_the_person_added_is_listed_with_everything_said_of_it",
        "crates/volsa-app/src/ui/tabs/tools/tests.rs",
        "a_plugin_the_person_added_is_listed_under_added_by_you_and_can_be_removed",
    ),
    (
        "crates/volsa-app/src/ui/tabs/labels/tests.rs::hiding_a_group_from_the_overview_sends_group_show",
        "crates/volsa-app/src/ui/tabs/labels/tests.rs",
        "hiding_a_group_from_its_own_box_in_the_list_sends_group_show",
    ),
    (
        "crates/volsa-dicom/src/index/threads_tests.rs::a_file_that_cannot_be_read_stops_the_index_as_before",
        "crates/volsa-dicom/src/index/threads_tests.rs",
        "a_file_that_cannot_be_read_stops_the_index_with_its_error",
    ),
];

/// A test in the workspace: its file, its name and the line of its `#[test]`, from 0.
struct Test {
    file: String,
    name: String,
    line: usize,
}

/// `cargo xtask move-tags [--apply]`.
pub fn run(apply: bool) -> Result<(), String> {
    let root = crate::workspace_root();
    let mut sources = Vec::new();
    crate::rust_files(&root.join("crates"), &mut sources)?;
    crate::rust_files(&root.join("xtask"), &mut sources)?;
    let mut tests = Vec::new();
    let mut files = Vec::new();
    for path in &sources {
        let file = relative(&root, path);
        tests.extend(tests_in(&file, &read(path)?));
        files.push(file);
    }
    let text = read(&root.join(REQUIREMENTS))?;
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let bases = bases(&lines);
    let (mut tagged, mut elsewhere, mut unresolved) = (BTreeMap::new(), Vec::new(), Vec::new());
    for requirement in requirements(&text) {
        let index = requirement.line - 1;
        let base = bases.get(&index).map_or("", String::as_str);
        let mut cells: Vec<String> = lines[index].split('|').map(str::to_owned).collect();
        let notes = cells.len() - 2;
        let rewritten = rewrite(&cells[notes], |file, module, name, bare| {
            let place = format!("{file}::{module}{name}");
            let found = match resolve(&root, &files, &tests, base, file, name) {
                Found::Here(all) => all,
                _ if bare => return false,
                Found::Elsewhere(at) => {
                    let test = &tests[at];
                    let id = &requirement.id;
                    elsewhere.push(format!("{id}: {place} -> {}::{}", test.file, test.name));
                    vec![at]
                }
                Found::Not(why) => {
                    unresolved.push(format!("{}: {base}{place} ({why})", requirement.id));
                    Vec::new()
                }
            };
            for at in found {
                let ids: &mut Vec<String> = tagged.entry(at).or_default();
                if !ids.contains(&requirement.id) {
                    ids.push(requirement.id.clone());
                }
            }
            true
        });
        cells[notes] = format!(" {} ", rewritten.trim());
        lines[index] = cells.join("|");
    }
    for line in &mut lines {
        if line.starts_with("| No. | Requirement") || line.starts_with("| ID | Requirement") {
            *line = line
                .replace("| Shown by |", "| Notes |")
                .replace("| Verified by |", "| Notes |");
        }
    }
    println!("tests tagged: {}", tagged.len());
    println!("found elsewhere ({}):", elsewhere.len());
    elsewhere.iter().for_each(|line| println!("  {line}"));
    println!("unresolved ({}):", unresolved.len());
    unresolved.iter().for_each(|line| println!("  {line}"));
    if apply {
        let joined = lines.join(ending) + ending;
        fs::write(root.join(REQUIREMENTS), joined).map_err(|e| e.to_string())?;
        tag(&root, &tests, &tagged)?;
    }
    Ok(())
}

/// The base of the paths of each requirement row, by its line: the section's "Paths are under
/// `X`", or nothing.
fn bases(lines: &[String]) -> BTreeMap<usize, String> {
    let (mut found, mut base) = (BTreeMap::new(), String::new());
    for (index, line) in lines.iter().enumerate() {
        if line.starts_with("## ") {
            base.clear();
        }
        if let Some((_, after)) = line.split_once("Paths are under `") {
            base = after.split('`').next().unwrap_or_default().to_owned();
        }
        found.insert(index, base.clone());
    }
    found
}

/// Every `#[test]` function of a file.
fn tests_in(file: &str, text: &str) -> Vec<Test> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.trim() != "#[test]" {
            continue;
        }
        let item = lines[index + 1..].iter().find(|l| {
            let l = l.trim();
            !(l.starts_with("#[") || l.starts_with("///") || l.starts_with(')') || l.is_empty())
                && l.contains("fn ")
        });
        if let Some((_, rest)) = item.and_then(|l| l.split_once("fn ")) {
            let name = rest.split(['(', '<']).next().unwrap_or_default().to_owned();
            found.push(Test {
                file: file.to_owned(),
                name,
                line: index,
            });
        }
    }
    found
}

/// What a path names.
enum Found {
    /// The tests at these indices, where the path says (several for a whole module).
    Here(Vec<usize>),
    /// The one test of the name, somewhere else.
    Elsewhere(usize),
    /// Nothing, and why.
    Not(String),
}

/// The test a path names.
fn resolve(
    root: &Path,
    files: &[String],
    tests: &[Test],
    base: &str,
    file: &str,
    name: &str,
) -> Found {
    let key = format!("{file}::{name}");
    if let Some((_, new_file, new_name)) = RENAMED.iter().find(|(old, _, _)| *old == key) {
        let at = tests
            .iter()
            .position(|t| t.file == *new_file && t.name == *new_name);
        return at.map_or_else(
            || Found::Not("renamed test not found".into()),
            |at| Found::Here(vec![at]),
        );
    }
    let with_src = file
        .split_once('/')
        .map(|(krate, rest)| format!("{base}{krate}/src/{rest}"));
    let tried = [
        Some(format!("{base}{file}")),
        Some(file.to_owned()),
        with_src,
    ];
    let mut candidates: Vec<String> = tried
        .into_iter()
        .flatten()
        .filter(|f| root.join(f).is_file())
        .take(1)
        .collect();
    if candidates.is_empty() {
        let ending = format!("/{file}");
        candidates = files
            .iter()
            .filter(|f| f.ends_with(&ending))
            .cloned()
            .collect();
    }
    let under = |i: usize, f: &str| {
        tests[i].file == f
            || tests[i]
                .file
                .starts_with(&format!("{}/", f.trim_end_matches(".rs")))
    };
    if name == "tests" || name == "*" {
        if let [one] = candidates.as_slice() {
            let all: Vec<usize> = (0..tests.len())
                .filter(|&i| tests[i].file == *one)
                .collect();
            return if all.is_empty() {
                Found::Not("no tests in the module".into())
            } else {
                Found::Here(all)
            };
        }
    }
    let here: Vec<usize> = (0..tests.len())
        .filter(|&i| tests[i].name == name && candidates.iter().any(|f| under(i, f)))
        .collect();
    match here.as_slice() {
        [one] => return Found::Here(vec![*one]),
        [_, _, ..] => return Found::Not("several tests of the name there".into()),
        [] => {}
    }
    let anywhere: Vec<usize> = (0..tests.len())
        .filter(|&i| tests[i].name == name)
        .collect();
    match anywhere.as_slice() {
        [one] => Found::Elsewhere(*one),
        [] => Found::Not(
            if candidates.is_empty() {
                "no such file"
            } else {
                "no test of the name"
            }
            .into(),
        ),
        _ => Found::Not("several tests of the name elsewhere".into()),
    }
}

/// The cell with each run of test paths taken out and said as "a test" or "tests"; `found` is
/// called with each path's file, module (with its `::`) and name, and whether it is a bare name
/// after a file (taken out only when `found` says it is a test there). A file named alone and
/// followed by "(every test" or "(all " has every test in it called, with the name `*`, and is
/// left in the words.
fn rewrite(cell: &str, mut found: impl FnMut(&str, &str, &str, bool) -> bool) -> String {
    let parts: Vec<&str> = cell.split('`').collect();
    let mut file = String::new();
    let mut out = String::new();
    let mut run = 0;
    let mut gap = String::new();
    let said = |run: usize| if run == 1 { "a test" } else { "tests" };
    for (index, part) in parts.iter().enumerate() {
        if index % 2 == 0 {
            if run > 0 && is_joiner(part) {
                gap = (*part).to_owned();
                continue;
            }
            if run > 0 {
                out.push_str(said(run));
                run = 0;
            }
            gap.clear();
            out.push_str(part);
            continue;
        }
        let plain = |s: &str| {
            s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_/.-".contains(c))
        };
        let mut path = None;
        if let Some(rest) = part.strip_prefix("::") {
            path = (!file.is_empty() && is_name_path(rest))
                .then(|| (file.clone(), rest.to_owned(), false));
        } else if let Some((before, rest)) = part.split_once(".rs::") {
            path = (is_name_path(rest) && plain(before))
                .then(|| (format!("{before}.rs"), rest.to_owned(), false));
        } else if part.ends_with(".rs") && plain(part) {
            file = (*part).to_owned();
            let next = parts.get(index + 1).copied().unwrap_or_default();
            if next.starts_with(" (every test") || next.starts_with(" (all ") {
                found(&file, "", "*", false);
            }
        } else if !file.is_empty()
            && part.contains('_')
            && is_name_path(part)
            && !part.contains("::")
        {
            path = Some((file.clone(), (*part).to_owned(), true));
        }
        let taken = path.as_ref().is_some_and(|(path_file, rest, bare)| {
            let (module, name) = rest
                .rsplit_once("::")
                .map_or((String::new(), rest.clone()), |(m, n)| {
                    (format!("{m}::"), n.to_owned())
                });
            found(path_file, &module, &name, *bare)
        });
        if let Some((path_file, _, false)) = &path {
            file.clone_from(path_file);
        }
        if taken {
            run += 1;
            continue;
        }
        if run > 0 {
            out.push_str(said(run));
            out.push_str(&gap);
            run = 0;
            gap.clear();
        }
        out.push('`');
        out.push_str(part);
        out.push('`');
    }
    if run > 0 {
        out.push_str(said(run));
    }
    let trimmed = out.trim_start();
    if let Some(rest) = trimmed.strip_prefix("a test") {
        format!("A test{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("tests") {
        format!("Tests{rest}")
    } else {
        trimmed.to_owned()
    }
}

/// Whether the words between two paths only join them.
fn is_joiner(words: &str) -> bool {
    matches!(words.trim(), "" | "," | "and" | ", and" | ";")
}

/// Whether the part after `.rs::` is a module path and a name.
fn is_name_path(rest: &str) -> bool {
    !rest.is_empty()
        && rest.split("::").all(|part| {
            !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

/// Writes the tags into the tests.
fn tag(root: &Path, tests: &[Test], tagged: &BTreeMap<usize, Vec<String>>) -> Result<(), String> {
    let mut by_file: BTreeMap<&str, Vec<(usize, &Vec<String>)>> = BTreeMap::new();
    for (at, ids) in tagged {
        by_file
            .entry(tests[*at].file.as_str())
            .or_default()
            .push((tests[*at].line, ids));
    }
    for (file, mut places) in by_file {
        let path = root.join(file);
        let text = read(&path)?;
        let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        places.sort_by(|a, b| b.0.cmp(&a.0));
        for (line, ids) in places {
            let mut at = line;
            while at > 0 && lines[at - 1].trim_start().starts_with("#[") {
                at -= 1;
            }
            let indent: String = lines[line]
                .chars()
                .take_while(|c| c.is_whitespace())
                .collect();
            let mut new = Vec::new();
            if at > 0
                && lines[at - 1].trim_start().starts_with("///")
                && lines[at - 1].trim() != "///"
            {
                new.push(format!("{indent}///"));
            }
            new.extend(tag_lines(&indent, ids));
            lines.splice(at..at, new);
        }
        let joined = lines.join(ending) + ending;
        fs::write(&path, joined).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The tag lines for a test, each within 100 columns.
fn tag_lines(indent: &str, ids: &[String]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut chunk: Vec<&str> = Vec::new();
    for id in ids {
        chunk.push(id);
        if one_line(indent, &chunk).len() > 100 && chunk.len() > 1 {
            chunk.pop();
            lines.push(one_line(indent, &chunk));
            chunk = vec![id];
        }
    }
    lines.push(one_line(indent, &chunk));
    lines
}

/// One tag line naming `ids`.
fn one_line(indent: &str, ids: &[&str]) -> String {
    let listed = match ids {
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    format!("{indent}/// Shows {listed}.")
}
