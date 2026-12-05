//! Whole series as volumes, and image statistics: assembling, sampling, rays, reduction,
//! histograms and automatic window/level.
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]
#![cfg_attr(test, allow(clippy::float_cmp))] // tests compare against exactly representable values

mod assemble;
mod auto_window;
mod bspline;
mod fit;
#[cfg(test)]
mod held_tests;
mod histogram;
mod measure;
mod plane;
mod preview;
mod ray;
mod reduce;
mod sample;
#[cfg(test)]
mod testing;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;

pub use assemble::{VolumeError, assemble, can_be_volume, value_range};
pub use auto_window::{PRESETS, Preset, auto_window, preset_windows};
pub use bspline::{coefficients, sample_cubic};
#[cfg(feature = "testkit")]
pub use fit::climbed_with;
pub use fit::{
    Confidence, FARTHEST_MOVE_SHARE, FARTHEST_TURN_DEGREES, FEWEST_VOXELS, FIT_SIDES, Fit,
    FitOutcome, FitProgress, KEEP_COVER, LEAST_COVERED, LEAST_GAIN, LEAST_LIKENESS, LEAST_STANDOUT,
    RIVAL_SHARE, Rigid, START_TURN_DEGREES, STILL_MM, SURE_COVERED, SURE_LIKENESS, SURE_STANDOUT,
    Unfit, fit,
};
pub use fit::{
    Guess, Guessed, Guesses, MOST_GUESSES, NEAR_MOVE_MM, NEAR_TURN_DEGREES, fine_tune, fit_guessing,
};
pub use histogram::Histogram;
pub use measure::{
    RegionSamples, RegionStats, angle_degrees, distance_mm, ellipse_stats, region_grid,
};
pub use plane::{
    Plane, PlaneKind, central_voxel, clamped_into, nearest_slice, pitch_along, plane_of,
    position_on_slice, reslice, rises_along, scrolled,
};
pub use preview::{preview, preview_of_reduced, reduced};
pub use ray::{Ray, enter_and_leave, first_hit};
pub use reduce::{block_maxima, halved, halved_held, halvings_needed};
pub use sample::sample;
