//! Reading the requirements and risks tables, line by line. A table is a header row, the
//! row of dashes under it, and the rows after it up to the next section; a row set apart by a
//! blank line is still a row of the table above it. Its columns are found by their headings,
//! so tables laid out differently read alike.

/// One requirement: a row of a table in the requirements whose header has "Requirement".
pub struct Requirement {
    /// Its number, such as `UI-05`.
    pub id: String,
    /// The heading of the section it is in, without the `## `.
    pub section: String,
    /// What it says.
    pub words: String,
    /// Its Risk cell, which names the risks it controls.
    pub risks: String,
    /// The line it is on, counted from 1.
    pub line: usize,
}

/// One risk: a row of a table in the risk register whose header has "Control".
pub struct Risk {
    /// Its number, such as `R-UI-01`.
    pub id: String,
    /// Its Control and Checked by cells, which name the requirements that control it.
    pub names: String,
    /// The line it is on, counted from 1.
    pub line: usize,
}

/// A row of a table: its line, its section and its cells by the heading of their column.
struct Row<'a> {
    line: usize,
    section: &'a str,
    cells: Vec<(&'a str, &'a str)>,
}

impl<'a> Row<'a> {
    /// The cell under `heading`, or nothing.
    fn cell(&self, heading: &str) -> &'a str {
        let found = self.cells.iter().find(|(name, _)| *name == heading);
        found.map_or("", |(_, cell)| cell)
    }

    /// Whether its table has a column headed `heading`.
    fn has(&self, heading: &str) -> bool {
        self.cells.iter().any(|(name, _)| *name == heading)
    }
}

/// Every requirement in the text of the requirements.
pub fn requirements(text: &str) -> Vec<Requirement> {
    let rows = rows(text).into_iter().filter(|row| row.has("Requirement"));
    let requirement = |row: Row| Requirement {
        id: row.cells[0].1.to_owned(),
        section: row.section.to_owned(),
        words: row.cell("Requirement").to_owned(),
        risks: row.cell("Risk").to_owned(),
        line: row.line,
    };
    rows.map(requirement).collect()
}

/// Every risk in the text of the risk register.
pub fn risks(text: &str) -> Vec<Risk> {
    let rows = rows(text).into_iter().filter(|row| row.has("Control"));
    let risk = |row: Row| Risk {
        id: row.cells[0].1.to_owned(),
        names: format!("{} {}", row.cell("Control"), row.cell("Checked by")),
        line: row.line,
    };
    rows.map(risk).collect()
}

/// Every row of every table in `text`, with the headings of its table's columns.
fn rows(text: &str) -> Vec<Row<'_>> {
    let lines: Vec<&str> = text.lines().collect();
    let (mut found, mut section, mut headings) = (Vec::new(), "", None::<Vec<&str>>);
    for (index, line) in lines.iter().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            (section, headings) = (heading.trim(), None);
        }
        let dashes_follow = lines
            .get(index + 1)
            .is_some_and(|next| next.starts_with("|---"));
        if !line.starts_with('|') || line.starts_with("|---") {
            continue;
        }
        if dashes_follow {
            headings = Some(cells(line));
        } else if let Some(names) = &headings {
            let cells = names.iter().copied().zip(cells(line)).collect();
            found.push(Row {
                line: index + 1,
                section,
                cells,
            });
        }
    }
    found
}

/// The cells of a row of a table, trimmed.
fn cells(line: &str) -> Vec<&str> {
    let inside = line.trim().trim_start_matches('|').trim_end_matches('|');
    inside.split('|').map(str::trim).collect()
}

/// The words in `text` that are numbers of requirements or risks: each starts with a capital
/// letter, holds a hyphen and ends in a digit, such as `UI-05`, `WP-F1` or `R-UI-02`.
pub fn ids_in(text: &str) -> Vec<&str> {
    let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'));
    let words = words.map(|word| word.trim_matches('-'));
    words.filter(|word| is_id(word)).collect()
}

/// Whether a word is shaped like the number of a requirement or a risk.
pub fn is_id(word: &str) -> bool {
    let allowed = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-';
    word.starts_with(|c: char| c.is_ascii_uppercase())
        && word.contains('-')
        && word.ends_with(|c: char| c.is_ascii_digit())
        && word.chars().all(allowed)
}

/// The series an id belongs to: the id without its last digits (`WP-F` of `WP-F12`).
pub fn series(id: &str) -> &str {
    id.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// The first sentence of a requirement: up to the first full stop that a space follows.
pub fn first_sentence(words: &str) -> &str {
    words.find(". ").map_or(words, |end| &words[..=end])
}
