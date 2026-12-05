//! `cargo xtask coverage`: line coverage of each crate, each held to a floor of its own.
//!
//! The coverage job of CI runs on Linux with no graphics device at all, so the tests that draw
//! skip their work there. The task has them skip it everywhere (it sets `VOLSA_NO_GPU_TESTS`),
//! so that a computer with a graphics card measures what CI measures, and it leaves out of the
//! count the files whose code runs only on a graphics device or with the networks' runtime.

use crate::{NO_GPU_TESTS, run};

/// Each crate held to a floor, with the lowest line coverage it may have, in percent.
///
/// `volsa-render` and `volsa-app` were measured on 5 December 2026, with the files in
/// [`NOT_COUNTED`] left out and the tests that draw skipping their work: 87.37% and 87.33%.
/// Their floors are those figures rounded down, less one, so that coverage cannot slip. The
/// figures are in `docs/quality/README.md`; when a crate's coverage rises, raise its floor.
pub const COVERED: [(&str, &str); 9] = [
    ("volsa-core", "80"),
    ("volsa-dicom", "80"),
    ("volsa-volume", "80"),
    ("volsa-labels", "80"),
    ("volsa-models", "80"),
    ("volsa-segment", "80"),
    ("volsa-plugins", "80"),
    ("volsa-render", "86"),
    ("volsa-app", "86"),
];

/// Source files left out of a crate's count, as paths in its `src` folder; a path ending in a
/// slash is a folder, everything in it. What is in them runs only with the networks' runtime
/// loaded or on a graphics device, and neither is there when CI measures. A file of
/// `volsa-render` whose code all needs a device goes here; one that also holds work done on
/// the processor stays counted, and its tests count for that work.
pub const NOT_COUNTED: [(&str, &[&str]); 2] = [
    (
        "volsa-models",
        &["runtime.rs", "runtime/opened.rs", "cards.rs"],
    ),
    (
        "volsa-render",
        &[
            "averaged.rs",
            "colour_bar.rs",
            "gpu.rs",
            "gpu/vulkan.rs",
            "labels.rs",
            "labels/",
            "lit_picture.rs",
            "lost.rs",
            "offscreen.rs",
            "offscreen_scene.rs",
            "offscreen_scene/",
            "on_device.rs",
            "on_device/curve.rs",
            "on_device/filled.rs",
            "parts_pipeline.rs",
            "plane_pipeline.rs",
            "plane_pipeline/",
            "second.rs",
            "slice_pipeline.rs",
            "slice_pipeline/",
            "timing.rs",
            "upload/hand.rs",
            "upload/paced.rs",
            "volume_pipeline.rs",
            "volume_pipeline/",
            "volume_shader.rs",
            "volume_texture.rs",
        ],
    ),
];

/// Line coverage of each crate in [`COVERED`], each held to its floor on its own.
pub fn measure() -> Result<(), String> {
    for (name, floor) in COVERED {
        let mut args = vec![
            "llvm-cov",
            "--package",
            name,
            "--all-features",
            "--fail-under-lines",
            floor,
        ];
        let left_out = NOT_COUNTED.iter().find(|(owner, _)| *owner == name);
        let pattern = left_out.map(|(owner, files)| pattern(owner, files));
        if let Some(pattern) = &pattern {
            args.extend(["--ignore-filename-regex", pattern]);
        }
        run("cargo", &args, &[(NO_GPU_TESTS, "1")])?;
    }
    Ok(())
}

/// The pattern over full paths that `cargo llvm-cov` leaves out: the `files` in the `src`
/// folder of the crate `owner`, written with either slash.
pub fn pattern(owner: &str, files: &[&str]) -> String {
    let slash = r"[/\\]";
    let each: Vec<String> = files
        .iter()
        .map(|file| {
            let file = file.replace('.', r"\.").replace('/', slash);
            if file.ends_with(slash) {
                file
            } else {
                format!("{file}$")
            }
        })
        .collect();
    format!("{owner}{slash}src{slash}({})", each.join("|"))
}

#[cfg(test)]
mod tests;
