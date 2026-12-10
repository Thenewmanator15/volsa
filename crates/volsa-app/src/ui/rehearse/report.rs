//! What a rehearsal writes down: times, counts, the names of its stages and of the parts of a
//! frame, the scan's dimensions and the graphics adapter's name. Nothing else can be put in
//! it: no path, no file's name, no tag of the scan and nothing of whose it is.

use std::path::Path;
use std::time::Duration;

use serde::Serialize;

use crate::stopwatch::{Frame, Summary};

/// The file a rehearsal writes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    /// The graphics adapter the window draws with, as it names itself; `None` with none.
    pub adapter: Option<String>,
    /// How large the scan's volume is; `None` if the rehearsal ended before it had one.
    pub scan: Option<Dimensions>,
    /// From the window being made to the first slice being on the screen, in milliseconds.
    pub first_slice_ms: Option<f64>,
    /// From the window being made to the scan's volume being on the graphics card.
    pub on_card_ms: Option<f64>,
    /// Every stage that was begun, in order.
    pub stages: Vec<StageReport>,
}

/// How many voxels a volume has each way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Dimensions {
    /// Across a slice.
    pub columns: u32,
    /// Down a slice.
    pub rows: u32,
    /// Slices.
    pub slices: u32,
}

/// What one stage came to.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StageReport {
    /// What the stage did.
    pub name: &'static str,
    /// How many frames were drawn in it.
    pub frames: usize,
    /// How long the stage lasted by the clock, the waits between frames with it.
    pub lasted_ms: f64,
    /// The usual frame.
    pub median_ms: f64,
    /// The 99th frame in a hundred.
    pub p99_ms: f64,
    /// The longest frame.
    pub worst_ms: f64,
    /// How many frames took longer than 16.7 ms.
    pub over_16_7_ms: usize,
    /// How many took longer than 33 ms.
    pub over_33_ms: usize,
    /// The part of the longest frame that took longest; `None` of a stage with no frames.
    pub worst_phase: Option<&'static str>,
    /// How long that part took.
    pub worst_phase_ms: Option<f64>,
    /// Every part of the longest frame that took a tenth of a millisecond or more, each with
    /// how long it took, in the order a frame takes them.
    pub worst_frame: Vec<(&'static str, f64)>,
    /// The frames over the window's budget of [`BUDGET_MS`], the longest first and no more
    /// than [`SLOWEST_LISTED`], each with its parts: what tells where the time of a stage's
    /// long frames went, not only of its longest.
    pub slow_frames: Vec<SlowFrame>,
}

/// The window's budget for a frame of its thread, in milliseconds.
pub const BUDGET_MS: f64 = 2.0;
/// The most frames over the budget listed for a stage.
pub const SLOWEST_LISTED: usize = 24;

/// One frame over the budget.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SlowFrame {
    /// Which frame of the stage it was, counting from 0.
    pub at: usize,
    /// How long it took.
    pub ms: f64,
    /// Every part of it that took a tenth of a millisecond or more, in the order a frame takes
    /// them.
    pub parts: Vec<(&'static str, f64)>,
}

impl StageReport {
    /// What the frames of a stage called `name`, which lasted `lasted`, come to.
    pub fn of(name: &'static str, frames: &[Frame], lasted: Duration) -> Self {
        let summary = Summary::of(frames.iter(), &mut Vec::with_capacity(frames.len()));
        Self {
            name,
            frames: summary.frames,
            lasted_ms: milliseconds(lasted),
            median_ms: milliseconds(summary.usual),
            p99_ms: milliseconds(summary.p99),
            worst_ms: milliseconds(summary.worst),
            over_16_7_ms: summary.over_smooth,
            over_33_ms: summary.over_slow,
            worst_phase: summary.worst_in.map(|(phase, _)| phase.name()),
            worst_phase_ms: summary.worst_in.map(|(_, took)| milliseconds(took)),
            worst_frame: worst_frame(frames),
            slow_frames: slow_frames(frames),
        }
    }
}

/// The parts of the longest of `frames` that took a tenth of a millisecond or more.
fn worst_frame(frames: &[Frame]) -> Vec<(&'static str, f64)> {
    let worst = frames.iter().max_by_key(|frame| frame.whole());
    worst.map(parts_of).unwrap_or_default()
}

/// The parts of a frame that took a tenth of a millisecond or more.
fn parts_of(frame: &Frame) -> Vec<(&'static str, f64)> {
    let long = frame
        .phases()
        .filter(|(_, took)| *took >= Duration::from_micros(100));
    long.map(|(phase, took)| (phase.name(), milliseconds(took)))
        .collect()
}

/// The frames over the budget, the longest first, at most [`SLOWEST_LISTED`].
fn slow_frames(frames: &[Frame]) -> Vec<SlowFrame> {
    let mut slow: Vec<SlowFrame> = (frames.iter().enumerate())
        .filter(|(_, frame)| milliseconds(frame.whole()) > BUDGET_MS)
        .map(|(at, frame)| SlowFrame {
            at,
            ms: milliseconds(frame.whole()),
            parts: parts_of(frame),
        })
        .collect();
    slow.sort_by(|a, b| b.ms.total_cmp(&a.ms));
    slow.truncate(SLOWEST_LISTED);
    slow
}

/// A time in milliseconds, to the microsecond.
pub fn milliseconds(took: Duration) -> f64 {
    (took.as_secs_f64() * 1_000_000.0).round() / 1000.0
}

impl Report {
    /// The report as the text of its file.
    pub fn text(&self) -> String {
        // A report is numbers and short names: there is nothing in it that cannot be written.
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Write the report to `path`, in place of whatever is there.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.text())
    }
}
