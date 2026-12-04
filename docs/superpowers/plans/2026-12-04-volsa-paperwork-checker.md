# The paperwork checker Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Requirements traced from `/// Shows ID.` tags in the tests into a generated
`docs/quality/trace.md`, risks and requirements checked against each other, a CycloneDX parts
list, and a release record, all held by `cargo xtask check`.

**Architecture:** A new module `xtask/src/records.rs` with one small file per part under
`xtask/src/records/`: reading the tables, reading the tags, the checks, writing the trace, the
parts list, the release record. Every part is a pure function from text to text or to a list of
problems; `records.rs` alone reads and writes files. Plain line-by-line reading, no parser
library.

**Tech Stack:** Rust (xtask), `serde_json` (already a dependency of xtask), `sha2` (already a
workspace dependency, see Departures).

**Spec:** `docs/superpowers/specs/2026-12-04-volsa-paperwork-checker-design.md`

## Global Constraints

- "All this code needs to be manageable going forward": each file under 400 lines, each
  function under 60 lines (`clippy::too_many_lines`), clippy pedantic clean, plain reading.
- Every message names the file, the line, what is wrong and what to do.
- No new crate in `Cargo.lock`. No change to what any requirement says.
- Tag form `/// Shows ID.` / `/// Shows A and B.` / `/// Shows A, B and C.`, directly above
  the `#[test]` function or its other attributes; in `docs/quality/usability.md` and
  `docs/measurements/*.md` a line `Shows ID.` in an entry.
- Outputs: `docs/quality/trace.md`, `sbom.cdx.json` (CycloneDX 1.5 JSON) at the root,
  `docs/releases/<version>.md`.
- A requirement no test shows is listed as not yet met, never a failure.
- Only made-up data in tests. Build with `CARGO_TARGET_DIR=/c/volsa-targets/main`.
- Gate: `cargo xtask check` from the repository root, green on its first run.

## Decisions made here (the spec leaves them open)

- An ID is a word that starts with a capital, holds a `-` and ends in a digit (`UI-05`,
  `WP-F1`, `UT-B-04`, `R-LO-03`); its *series* is the word without its last digits (`UI-`,
  `WP-F`). A word in a risk's Control or Checked by column names a requirement when its series
  is one the requirements use (so `UTF-8` or `SHA-256` are never taken for one). Ranges
  (`BL-08 to BL-10`) are checked at their ends only.
- Columns are found by their header (`Requirement`, `Risk`, `Control`, `Checked by`), so both
  table layouts (`No. | Requirement | Design | Risk | Shown by` and `ID | Requirement |
  Usability | Risk | Verified by`) read the same.
- A doc line is a tag when it reads `Shows ` and then an ID-shaped word; a doc line `Shows the
  panel…` is prose and passed by. A tag that starts like one but does not parse is a problem.
- The trace lists each requirement under its section, as `### UI-05` (a link target), its
  first sentence, then one bullet per test (`path::name`, with "(ignored; run by `cargo xtask
  check-models`)" for an ignored test), recorded check and measurement; then "Not yet met".
- In the Notes cells each run of test paths becomes "a test" (one) or "tests" (several); the
  pointer to `trace.md` is in the document's opening paragraph.
- `cargo xtask record` refuses a working tree with uncommitted changes (the record names a
  commit), and the date is today's in UTC worked out from the system clock.

## Review Focus

- A test with an existing doc comment ending in a list: the tag must not join the list
  (`doc_lazy_continuation`); the move puts an empty `///` line before the tag. (Task 5)
- A `Shows` line in a raw string inside xtask's own tests must not count: tags are read under
  `crates/` only. (Task 2)
- An attribute spread over several lines between the tag and `fn` must not make the test "not a
  test". (Task 2)
- A requirement's Risk cell that is empty or says nothing but IDs: no problem. (Task 3)
- Line ends: a committed `trace.md`/`sbom.cdx.json` with CRLF must still compare equal. (Task 4)

---

### Task 1: Reading the tables

**Files:**
- Create: `xtask/src/records/tables.rs`, `xtask/src/records/tables_tests.rs`
- Create: `xtask/src/records.rs` (module declarations only for now); Modify: `xtask/src/main.rs`
  (`mod records;`)

**Interfaces:**
- Produces:
  - `pub struct Requirement { pub id: String, pub section: String, pub words: String, pub risks: String, pub line: usize }`
  - `pub struct Risk { pub id: String, pub names: String, pub line: usize }` (`names` = Control
    and Checked by cells joined by a space)
  - `pub fn requirements(text: &str) -> Vec<Requirement>`, `pub fn risks(text: &str) -> Vec<Risk>`
  - `pub fn ids_in(text: &str) -> Vec<&str>`, `pub fn series(id: &str) -> &str`,
    `pub fn first_sentence(words: &str) -> &str`

- [ ] **Step 1: Tests** in `tables_tests.rs` on a made-up two-section document with both header
  layouts: `requirements` gives ids, sections (`## UI: the window` → `UI: the window`), words,
  risk cell and 1-based line; header and `|---|` rows are not requirements; `risks` reads
  `R-XX-01` with names from Control and Checked by; `ids_in("UI-05, WP-F1 and UTF-8 (R-UI-02);
  SHA-256")` gives `["UI-05","WP-F1","UTF-8","R-UI-02","SHA-256"]`; `series("WP-F12") ==
  "WP-F"`; `first_sentence("Is on screen. Then more.") == "Is on screen."` and a sentence with
  a quoted full stop (`"use." is shown.`) is not cut inside the quote.
- [ ] **Step 2: Run** `cargo test -p xtask records::tables` → FAIL (not defined).
- [ ] **Step 3: Implement** in `tables.rs`. A table is a header row (`| ` line followed by
  `|---`), its rows the `| ` lines until a line that is not one; cells by splitting on `|`.
- [ ] **Step 4: Run** → PASS. **Step 5: Commit** `feat(xtask): read the requirements and risks tables`.

### Task 2: Reading the tags

**Files:** Create `xtask/src/records/tags.rs`, `xtask/src/records/tags_tests.rs`

**Interfaces:**
- Produces:
  - `pub enum By { Test { name: String, ignored: bool }, Entry(String), NotATest }`
  - `pub struct Tag { pub file: String, pub line: usize, pub ids: Vec<String>, pub by: By }`
  - `pub fn in_rust(file: &str, text: &str) -> (Vec<Tag>, Vec<String>)` (tags, and problems for
    tags that do not parse)
  - `pub fn in_markdown(file: &str, text: &str) -> (Vec<Tag>, Vec<String>)` (`By::Entry` holds
    the nearest heading above, without its `#`s)
  - `pub fn shown(text: &str) -> Option<Result<Vec<String>, String>>`: `None` when the line is
    not a tag, `Err(what to do)` for one that does not parse.

- [ ] **Step 1: Tests:** `/// Shows UI-05.` above `#[test]` + `fn a_test()` gives `By::Test`
  named `a_test`, line of the tag; `/// Shows UI-05 and UI-07.`, `/// Shows A-01, B-02 and
  C-03.`; two tag lines on one test; other `///` lines and `#[ignore = "…"]` between tag and
  `fn` (ignored = true); an attribute over three lines; a tag above a `fn` with no `#[test]`, or
  above a `struct`, is `By::NotATest`; `/// Shows the panel at the right.` is no tag; `///
  Shows UI-05, and` gives a problem `file:line: … write it as \`/// Shows UI-05.\` or \`///
  Shows UI-05 and UI-07.\``; in markdown, `Shows LT-01.` under `### Recorded check: lit 3D`
  gives `By::Entry("Recorded check: lit 3D")`.
- [ ] **Step 2: Run** `cargo test -p xtask records::tags` → FAIL.
- [ ] **Step 3: Implement.** From the tag, walk down over `///` lines and attributes (an
  attribute whose `[`…`]` is not closed on its line runs until it is), then read the item line.
- [ ] **Step 4: Run** → PASS. **Step 5: Commit** `feat(xtask): read the tags that say which test shows which requirement`.

### Task 3: The checks

**Files:** Create `xtask/src/records/checks.rs`, `xtask/src/records/checks_tests.rs`

**Interfaces:**
- Consumes: Task 1 and 2 types.
- Produces: `pub struct Records { pub requirements: Vec<Requirement>, pub risks: Vec<Risk>, pub tags: Vec<Tag> }` and `pub fn problems(records: &Records) -> Vec<String>`, with the file
  names `REQUIREMENTS = "docs/quality/requirements.md"` and `RISKS = "docs/quality/risk-register.md"` as constants in `records.rs`.

- [ ] **Step 1: Tests, one per failure:** a tag naming `UI-99` (absent) →
  `crates/x/tests.rs:3: the tag names UI-99, which is not a requirement in docs/quality/requirements.md; write the number as the requirements table has it, or add the requirement`;
  a tag on something not a test → `…: the tag is not on a test: put it directly above a #[test] function`;
  a requirement whose Risk cell names `R-UI-99` → `docs/quality/requirements.md:<line>: UI-05 names the risk R-UI-99, which is not in docs/quality/risk-register.md; …`;
  a risk naming `UI-99` → `docs/quality/risk-register.md:<line>: R-UI-01 names UI-99, which is not a requirement; …`;
  a requirement number twice → both lines named, `give one of them the next free number`;
  a risk naming `UTF-8` → no problem; well-formed records → no problems.
- [ ] **Step 2–4:** Run → FAIL, implement, run → PASS.
- [ ] **Step 5: Commit** `feat(xtask): check tags, risks and requirements against each other`.

### Task 4: The trace table and `cargo xtask records`

**Files:** Create `xtask/src/records/trace.rs`, `xtask/src/records/trace_tests.rs`; fill in
`xtask/src/records.rs`; Modify `xtask/src/main.rs` (task `records`, gate step); Create
`docs/quality/trace.md` (generated).

**Interfaces:**
- Produces: `pub fn trace(records: &Records) -> String`; `pub fn shown(records: &Records) -> BTreeMap<&str, Vec<&Tag>>` (requirement id → tags, used by the record);
  in `records.rs`: `pub fn write() -> Result<(), String>`, `pub fn up_to_date() -> Result<(), String>`, `pub fn gather() -> Result<Records, String>`,
  `pub fn held_to(file: &str, committed: Option<&str>, now: &str, command: &str) -> Result<(), String>`.

- [ ] **Step 1: Tests:** the trace of made-up records holds `## UI: the window`, `### UI-05`,
  the first sentence, a bullet `` `crates/x/tests.rs::a_test` ``, an ignored test's note, a
  recorded check's bullet `docs/quality/usability.md: Recorded check: lit 3D`, and under `## Not
  yet met` the requirement no tag names; `held_to` passes CRLF text equal to LF text, and says
  `docs/quality/trace.md is out of date: run \`cargo xtask records\` and commit the file` /
  `… is missing: …`.
- [ ] **Step 2–4:** Run → FAIL, implement, run → PASS. `gather` reads the two tables, every
  `.rs` under `crates/` (skipping `target`) and `docs/quality/usability.md` and
  `docs/measurements/*.md`; `write` fails listing every problem, else writes; `up_to_date` fails
  on any problem or an out-of-date file. Gate: `records::up_to_date()?` after
  `notices::up_to_date()?`.
- [ ] **Step 5:** `cargo xtask records`, commit `trace.md` with the code: `feat(xtask): build the trace table from the tags and hold it in the gate`.

### Task 5: The move, once

**Files:** Create then delete `xtask/src/records/move_once.rs`; Modify every test file it tags,
`docs/quality/requirements.md` (Notes), `docs/quality/usability.md` and `docs/measurements/*.md`
(`Shows` lines), `docs/quality/trace.md`.

- [ ] **Step 1:** Write `move_once.rs` (`cargo xtask move-tags`): for each requirement row, the
  backticked `path.rs::name`, `path.rs::module::name` and `::name` paths of its Notes cell; a
  path is resolved against the section's "Paths are under `X`", else by a unique file ending in
  it; the test is a `#[test] fn name` in that file or under its module folder, else a unique
  test of that name anywhere (listed as found elsewhere), else unresolved. It adds one tag per
  test (all its requirements, wrapped at 100 columns, an empty `///` first when a doc comment is
  there), replaces each run of resolved paths in the cell with "a test"/"tests", renames the
  column to "Notes", and prints the found-elsewhere and unresolved lists.
- [ ] **Step 2:** Run it; resolve each unresolved path by hand (find the renamed test and tag it,
  or leave the requirement without that link, noted for the report). Review found-elsewhere.
- [ ] **Step 3:** By hand: `Shows` lines in the usability and measurement entries that the
  requirements' cells name as showing them; the opening paragraph of `requirements.md` points
  to `trace.md`. `cargo fmt`, `cargo xtask records`, `cargo test -p xtask`.
- [ ] **Step 4: Commit** `docs: tag the tests with the requirements they show, and build the trace`
  (script included), then delete the script and commit `chore(xtask): the one-time move has been run`.

### Task 6: The parts list

**Files:** Create `xtask/src/records/sbom.rs`, `xtask/src/records/sbom_tests.rs`; Modify
`xtask/src/notices.rs` (expose the shipped packages), `xtask/src/main.rs` (task `sbom`, gate);
Create `sbom.cdx.json`.

**Interfaces:**
- Consumes: `notices::Package`, `notices::standard::TYPEFACES`, `FONTS`.
- Produces: `pub fn checksums(lock: &str) -> BTreeMap<(String, String), String>`;
  `pub fn sbom(version: &str, packages: &[Package], checksums: &BTreeMap<…>) -> String`;
  `pub fn write()`, `pub fn up_to_date()`; `pub const FILE: &str = "sbom.cdx.json"`;
  in notices: `pub fn shipped_packages() -> Result<Vec<Package>, String>`.

- [ ] **Step 1: Tests:** `checksums` reads name, version and checksum of each `[[package]]`
  and passes one without a checksum by; `sbom` of two made-up packages is JSON with
  `bomFormat` `CycloneDX`, `specVersion` `1.5`, `metadata.component` `volsa` at the version,
  a component each with `purl` `pkg:cargo/name@version`, `licenses: [{"expression": "MIT OR
  Apache-2.0"}]` (from `MIT/Apache-2.0`), `hashes: [{"alg": "SHA-256", "content": …}]`; the
  font package adds one `file` component per typeface; output ends in one newline and is the
  same twice.
- [ ] **Step 2–4:** FAIL, implement with `serde_json::json!` and `to_string_pretty`, PASS.
- [ ] **Step 5:** `cargo xtask sbom`; commit `feat(xtask): a CycloneDX parts list, held by the gate`.

### Task 7: The release record

**Files:** Create `xtask/src/records/release.rs`, `xtask/src/records/release_tests.rs`; Modify
`xtask/src/main.rs` (gate returns counts, task `record`), `xtask/src/tests.rs`.

**Interfaces:**
- Produces: `pub struct Counts { pub passed: u32, pub failed: u32, pub ignored: u32 }`;
  `pub fn counts_in(line: &str) -> Counts` (in `main.rs`, `passed_in` built on it);
  `pub fn date(seconds_since_1970: u64) -> String`;
  `pub fn record(facts: &Facts, records: &Records) -> String` with
  `pub struct Facts { pub version: String, pub commit: String, pub date: String, pub counts: Counts, pub parts: usize, pub sbom_sha256: String }`.

- [ ] **Step 1: Tests:** `counts_in("test result: ok. 12 passed; 0 failed; 3 ignored; …")` is
  12/0/3, other lines zero; `date(0) == "1970-01-01"`, `date(1_796_342_400) == "2026-12-04"`,
  `date(951_782_400) == "2000-02-29"`; the record of made-up facts names version, commit, date,
  counts, `2 of 3 requirements met`, the one not met, the number of risks, parts and SHA-256.
- [ ] **Step 2–4:** FAIL, implement, PASS. `check()` returns `Counts` summed over the test
  run's summary lines (stdout piped and echoed); `record` refuses uncommitted changes, runs
  the gate and writes `docs/releases/<version>.md`.
- [ ] **Step 5: Commit** `feat(xtask): cargo xtask record writes a release record after the gate passes`.

### Task 8: How the records work, and the gate

**Files:** Create `docs/quality/README.md`; Modify `CONTRIBUTING.md`, `CHANGELOG.md`,
`xtask/src/main.rs` doc, `xtask/Cargo.toml` description.

- [ ] **Step 1:** README: tagging a test, recorded checks, what the gate checks, the three
  commands. CONTRIBUTING's gate list and CHANGELOG entry.
- [ ] **Step 2:** `cargo xtask check` → green on first run. Commit `docs: how the records work`.
