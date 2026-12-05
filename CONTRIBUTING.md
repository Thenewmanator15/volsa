# Contributing to Volsa

Thank you for helping. This file says how to build Volsa, how work is done here, and the rules
every change keeps. To report a fault or ask for something new, use the repository's
[Issues](../../issues); a security vulnerability goes privately, as [SECURITY.md](SECURITY.md)
says.

## Before you start

- Volsa is not a medical device and is not for diagnostic use. Nothing in it may claim otherwise,
  and the sentence that says so stays as it is.
- Never commit scan data or anything derived from a real person's scan, including screenshots,
  label files, measurements and tag values, and never put them in an issue or a pull request.
  Tests build synthetic DICOM with `volsa_dicom::testkit`, and the `write_phantom` example writes
  a made-up study to try Volsa on.
- No model weights and no ONNX Runtime or DirectML files are committed to this repository.
  The zip a release offers carries ONNX Runtime, in its `runtime` folder with its licence and
  notices, taken from Microsoft's package when the release is built; it never carries
  DirectML, which Windows has, or the model's weights, which each person makes into a model
  folder. [docs/models.md](docs/models.md) says why.
- Nothing is merged into `main` without its owner's word. For anything larger than a small fix,
  open an issue first and say what you have in mind.

## Building

Install Rust with [rustup](https://rustup.rs). The toolchain is pinned in
`rust-toolchain.toml` (1.99.0, with `rustfmt`, `clippy` and `llvm-tools-preview`) and is
installed the first time you build. Then:

```bash
cargo build
cargo run -p volsa-app --example write_phantom -- phantom
cargo run -p volsa-app -- phantom
```

The second command writes a small made-up study to the folder `phantom` (which git ignores) and
the third opens it. The user guide's pages
[Building from source](https://thenewmanator15.github.io/volsa/building-from-source.html) and
[Trying it without a scan](https://thenewmanator15.github.io/volsa/trying-it-without-a-scan.html)
say more: labels, the made-up head, and the tasks below. The guide is the mdBook in
[book/](book), checked with the code, and changed in the same way as it.

The gate needs `cargo deny`, and the coverage task `cargo llvm-cov`:

```bash
cargo install --locked cargo-deny
cargo install --locked cargo-llvm-cov
```

Volsa is built and tried on Windows. The continuous integration also runs the gate on Ubuntu,
where it first installs `libgtk-3-dev`, and `mesa-vulkan-drivers`, a Vulkan driver in software,
so that the drawing tests run without a graphics card. On Windows it runs
`cargo xtask check --no-gpu-tests`, which has the tests that draw on a graphics device skip their
work, since there they would draw on slow software graphics; see `docs/quality/README.md`.

The tests of `volsa-render` draw with a graphics device. On a computer with two,
`WGPU_POWER_PREF=high` has them use the faster one, and `WGPU_BACKEND` (`dx12` or `vulkan`)
picks the backend. The tests that need the real labelling networks are marked `ignore`;
`cargo xtask check-models`, with `VOLSA_MODELS` and `VOLSA_RUNTIME` naming a model folder and a
runtime folder, runs them.

## How work is done

1. Write the test first and watch it fail for the right reason.
2. Write the least code that makes it pass.
3. Run `cargo xtask check` before every commit. It must pass.
4. One logical change per commit, with a conventional message: `feat(dicom): ...`,
   `fix(render): ...`, `docs: ...`, `chore: ...`, `test: ...`, `refactor: ...`, `build: ...`,
   `ci: ...`. The subject says in plain words what changed for the person using or building
   Volsa, for example `fix(app): a lost graphics device stops no work and loses nothing`.
5. Open a pull request against `main`. Its template lists what is checked, and the continuous
   integration runs the same gate.

`cargo xtask check` runs, in order: `cargo fmt --check`, `cargo clippy` on every target and
feature with warnings as errors, the 400-line limit on source files, a check that
`THIRD-PARTY-NOTICES.txt` is current (`cargo xtask notices` writes it again), the records
(every tag `/// Shows ID.` names a requirement and stands on a test, the risks and requirements
name each other truly, and `docs/quality/trace.md` and `sbom.cdx.json` are current; see
`docs/quality/README.md`), `cargo test --workspace --all-features --no-fail-fast`, `cargo deny check`, and the
documentation build with warnings as errors. Every test program runs to its end even after one
has failed, so that one failure does not hide another, and the gate fails if any test did. Any
other step that fails stops the gate there.

## Rules the checks enforce

- `cargo fmt`, and `cargo clippy` with pedantic lints and warnings as errors.
- No `unsafe` outside `volsa-render` and one module of `volsa-models`, `cards.rs` (the system's list
  of graphics cards); any `unsafe` there carries a `// SAFETY:` comment.
- Library code never panics: `unwrap`, `expect`, `panic!` and indexing that can panic are denied
  outside tests. Return a `VolsaError` (or the crate's own `thiserror` enum) instead.
- Every public item has a doc comment.
- Functions stay under 60 lines and source files under 400.
- Dependencies must carry a licence on the allow-list in `deny.toml` and have no open advisory.
  There is exactly one `wgpu` in the tree: the one `egui-wgpu` re-exports.
- `THIRD-PARTY-NOTICES.txt` names every package built into the program, with its licence and
  notice texts. When the dependencies change, run `cargo xtask notices` and commit the file;
  the check fails until it is current. A package that comes with no licence file needs who
  holds its copyright, copied from the licence file in its repository at the commit it was
  published from, in `HOLDERS` in `xtask/src/notices/upstream.rs`; `cargo xtask notices` says
  so, and asks again when its version changes. Of a choice of licences, the notices take the
  most permissive that `deny.toml` allows, as `xtask/src/notices/choice.rs` ranks them.
- A test that shows a requirement says so in its doc comment, `/// Shows UI-05.`, and
  `cargo xtask records` writes `docs/quality/trace.md` from the tags; commit it with the test.
  When the dependencies change, `cargo xtask sbom` writes `sbom.cdx.json` again, as the notices.

## Rules the checks cannot enforce

- Crates depend only downward: core, then dicom, volume, labels and models, then segment and
  render, then app. `volsa-app` contains no image mathematics.
- `Patient`, `Voxel` and `Screen` coordinates are different types. Converting between them takes an
  explicit `Affine`; never pass raw arrays across a crate boundary where a typed point exists.
- Logs go through `tracing` and never contain a patient's name, identifier, birth date or any
  value from DICOM group 0010.
- No network access and no telemetry.
- An automatic result must say how it was produced and how far to trust it, in the interface, not
  only in a log.
- Write as the code around you does: doc comments in plain English that say what a thing is and
  what it is for, and names in the same idiom as their neighbours.

## Decisions

Significant choices are recorded in `docs/adr`. Add a record when you make one; do not rewrite an
old record, supersede it.

## Licence

Volsa is licensed under either the MIT licence or the Apache License 2.0, at your option, and
contributions are accepted under the same terms.
