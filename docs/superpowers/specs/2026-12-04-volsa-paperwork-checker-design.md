# The paperwork checker: requirements traced from the tests, a parts list, a release record

4 December 2026. Chosen by the owner as the next piece of work ("Paperwork checker"), with the
condition that all of it stays manageable going forward ("All this code needs to be
manageable going forward"), and with requirements linked to tests by tags in the tests (the
owner's choice).

## Why

Volsa keeps its records in the spirit of IEC 62304 and ISO 14971, so that approval for doctors
stays possible later: 282 requirements in `docs/quality/requirements.md`, each naming the tests
that show it is met, and 121 risks in `docs/quality/risk-register.md` naming the requirements
that control them. Today about 1,200 test paths are written by hand into the requirements'
"Shown by" cells, and nothing checks them: a test renamed or removed leaves a dead link that no
one sees. Regulators also ask for a list of every third-party part (an SBOM), and each release
needs a record of what was checked; both are done by hand or not at all.

Success: a broken link between a requirement and its tests fails the gate with a message that
says where and how to fix it; nobody edits test paths into a document again; a release record
and a parts list come from one command each.

## Goals, non-goals, anti-goals

- Goals: tags in the tests; a trace table built from them and kept up to date by the gate;
  risks and requirements checked against each other; a CycloneDX parts list kept up to date by
  the gate; `cargo xtask record` for a release.
- Non-goals: certification; a requirements tool or database; changing what any requirement
  says; running tests twice (the gate's existing test run is what shows a tagged test passes).
- Anti-goals (what would make it a failure even if it works): code that is hard to follow or
  change; a format so clever that a new contributor cannot tag a test without reading the
  checker; error messages that do not say what to do; new dependencies.

## How it works

1. **Tags in the tests.** A test shows a requirement by a line in its doc comment:
   `/// Shows UI-05.` or `/// Shows UI-05 and UI-07.` (one or more requirement numbers, as they
   are written in the requirements table). The line sits directly above the `#[test]` function
   or its other attributes. A recorded check in `docs/quality/usability.md` or a measurement in
   `docs/measurements/*.md` shows a requirement by a line `Shows UI-02.` in its entry.
2. **The trace table.** `cargo xtask records` reads the requirements and risks tables and every
   tag, and writes `docs/quality/trace.md`: for each requirement, its words' first sentence and
   every test (path and name), recorded check and measurement that shows it; then the
   requirements no test shows yet, listed as not yet met. `cargo xtask check` fails when the
   committed file is not what `records` would write, as it does now for the notices.
3. **What fails the gate**, each with the file and line and what to do:
   - a tag naming a requirement that does not exist;
   - a tag on something that is not a test;
   - a requirement whose Risk column names a risk that does not exist, or a risk whose
     "Checked by" column names a requirement that does not exist;
   - a requirement number used twice;
   - the trace table, or the parts list, out of date.
   A requirement no test shows is not a failure (the records already allow it, saying "not yet
   met"); the record of a release counts and lists them.
4. **The move, once.** A script in `xtask` (run once, then deleted, kept in the history) reads
   each "Shown by" cell's backticked test paths (`path/to/file.rs::name`, `::name` meaning the
   file named before it, `module::tests::name` meaning a test module) and adds the tag to each
   test found; paths that name no test are listed for a person to resolve. The cells keep their
   prose, with the paths taken out and a pointer to `trace.md`; the column is renamed "Notes".
5. **The parts list.** `cargo xtask sbom` writes `sbom.cdx.json` (CycloneDX 1.5 JSON) at the
   repository's root from what `cargo xtask notices` already gathers: every package built into
   the program with its name, version, licence, `pkg:cargo` identifier and the checksum from
   `Cargo.lock`, and the other parts the notices name (the typefaces). The gate keeps it up to
   date like the notices. The serialization is written by hand with `serde_json`, already a
   dependency of `xtask`; no new crate.
6. **The release record.** `cargo xtask record` runs the gate, and only if it passes writes
   `docs/releases/<version>.md`: the version, commit, date, the gate's counts (passed, failed,
   ignored), requirements met and not yet met (listed), risks, and the parts list's count and
   SHA-256. The hand-written `docs/acceptance-*.md` stay as they are.

## Manageable going forward (the owner's condition)

- Each part is its own small file in `xtask/src/records/` (reading the tables, reading the tags,
  writing the trace, the checks, the parts list, the record), each under the project's 400
  lines and 60-line functions; plain line-by-line reading, no parser library.
- Every message the checker gives names the file, the line, what is wrong and what to do.
- `docs/quality/README.md` (new) says in a page how the records work: how to tag a test, what
  the gate checks, how to make a release record. A contributor can tag a test from it alone.
- Tests for the checker itself, on small made-up tables and files, one for each failure above.

## Approaches considered

- **Check the hand-written links in the document.** Smallest change now; the document stays
  large and hand-kept, and every rename means editing it. Not chosen.
- **Tags in the tests, the table built from them (chosen by the owner).** A one-time move; then a
  rename moves the tag with the test.
- **A requirements tool (Doorstop, a database).** More than Volsa needs, and a new dependency.

## Not now

Line coverage per requirement; signing records; anything a notified body would need beyond
these files.

## Calls made for the owner

- Tag form `/// Shows ID.`; the trace table at `docs/quality/trace.md`; the parts list at
  `sbom.cdx.json`; release records in `docs/releases/`.
- Requirements no test shows yet are listed, not failed, as the records allow today.
- The column "Shown by" becomes "Notes" and keeps its prose.
