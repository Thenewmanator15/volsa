//! A rehearsal: Volsa plays a fixed script on the study it was started with, in its real
//! window, times every frame of it, writes the timings to a file and closes.
//!
//! Set the environment variable `VOLSA_REHEARSE` to the path of a `.json` file and name a
//! study on the command line. Once the scan Volsa opens is on the screen and its volume is on
//! the graphics card, the script in [`script`] is played, a step a frame, through the same
//! actions and the same pointer a person's hand gives. Each stage is timed apart, with the
//! frames before the script as a stage of their own. The file holds what [`report`] lists
//! and nothing else. Like a picture of the window, a rehearsal reads and writes none of what
//! Volsa keeps between runs, and its window is the size a picture's is.
//!
//! Keep the window in sight while it plays: a window out of sight is not drawn, and its
//! frames then time nothing. The person's own pointer is left out of a rehearsal's frames.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::stopwatch::Frame;
use report::{Dimensions, Report, StageReport, milliseconds};
use script::{Scan, Stage, Step};

pub mod report;
pub mod script;
#[cfg(test)]
mod tests;
mod window;

/// The environment variable naming the file the timings are written to.
pub const VARIABLE: &str = "VOLSA_REHEARSE";
/// How long a rehearsal goes on, at most, before it writes what it has and closes: a study
/// that never has a volume on the card, or a window that is never drawn, does not stay open.
pub const PATIENCE: Duration = Duration::from_secs(300);
/// What the frames before the script are called: indexing, the first slice, the volume built
/// and handed to the card.
pub const OPENING: &str = "open the scan";

/// What a rehearsal sees of the window as a frame begins.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "what is seen of four parts of the window, each apart from the others"
)]
pub struct Seen {
    /// Whether the slice the first viewport shows is on the screen, in its own window.
    pub slice: bool,
    /// Whether the whole of the volume of the series shown is on the graphics card.
    pub on_card: bool,
    /// Whether the series shown has no volume to wait for.
    pub no_volume: bool,
    /// The series shown and what else the export holds, once a series is shown.
    pub scan: Option<Scan>,
    /// How many voxels the volume of the series shown has each way, once it is built.
    pub dims: Option<[u32; 3]>,
    /// Whether a scan compared with the one shown is whole on the card and lined up, or
    /// could not be had.
    pub compared: bool,
}

impl Seen {
    /// Whether the scan shown is on the screen and, if it has a volume, on the card.
    fn shown(&self) -> bool {
        self.slice && (self.on_card || self.no_volume)
    }
}

/// What a rehearsal does in the frame that is about to begin.
#[derive(Debug, Clone, PartialEq)]
pub enum Next {
    /// Nothing but draw.
    Nothing,
    /// This step of the script.
    Step(Step),
    /// Nothing more: the report is ready to be written and the window to close.
    Finished,
}

/// The frames of one stage.
#[derive(Debug)]
struct Recorded {
    /// The stage's name.
    name: &'static str,
    /// Its frames, in order.
    frames: Vec<Frame>,
    /// When it began.
    began: Instant,
    /// How long it lasted, once it is over.
    lasted: Option<Duration>,
}

/// A rehearsal that has been asked for and is not yet over.
#[derive(Debug)]
pub struct Rehearsal {
    /// Where the timings are written.
    path: PathBuf,
    /// When the window was made.
    started: Instant,
    /// The graphics adapter's name for itself.
    adapter: Option<String>,
    /// How long it was until the first slice was shown, and until the volume was on the card.
    first_slice: Option<Duration>,
    on_card: Option<Duration>,
    /// How many voxels the volume has each way.
    dims: Option<[u32; 3]>,
    /// The script, once the scan is there to write it for.
    script: Vec<Stage>,
    /// The stage being played and the step of it that comes next.
    at: (usize, usize),
    /// Since when the script has been resting, while its next step is a rest.
    resting: Option<Instant>,
    /// How many stages of the script have been begun.
    begun: usize,
    /// What has been timed: the opening, then each stage begun.
    recorded: Vec<Recorded>,
    /// Which of `recorded` the frame about to begin belongs to, and which the frame being
    /// drawn does; neither once the script is over.
    issuing: Option<usize>,
    drawing: Option<usize>,
    /// Whether the script is over, or was given up.
    over: bool,
}

impl Rehearsal {
    /// A rehearsal, if the environment asks for one, of a window that draws with `adapter`.
    pub fn from_environment(adapter: Option<String>) -> Option<Self> {
        let path = asked_now()?;
        Some(Self::writing(path, adapter, Instant::now()))
    }

    /// A rehearsal that writes to `path`, of a window made at `started`.
    pub fn writing(path: PathBuf, adapter: Option<String>, started: Instant) -> Self {
        let opening = Recorded {
            name: OPENING,
            frames: Vec::new(),
            began: started,
            lasted: None,
        };
        Self {
            path,
            started,
            adapter,
            first_slice: None,
            on_card: None,
            dims: None,
            script: Vec::new(),
            at: (0, 0),
            resting: None,
            begun: 0,
            recorded: vec![opening],
            issuing: Some(0),
            drawing: None,
            over: false,
        }
    }

    /// Where the timings are written.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// What to do in the frame about to begin at `now`, given what the window shows.
    pub fn next(&mut self, seen: &Seen, now: Instant) -> Next {
        if self.over {
            let last_taken = self.drawing.is_none();
            return if last_taken {
                Next::Finished
            } else {
                Next::Nothing
            };
        }
        if now.saturating_duration_since(self.started) > PATIENCE {
            self.end(now);
            return Next::Nothing;
        }
        if !self.opened(seen, now) {
            return Next::Nothing;
        }
        loop {
            let (stage, step) = self.at;
            let Some(playing) = self.script.get(stage) else {
                self.end(now);
                return Next::Nothing;
            };
            let (name, next) = (playing.name, playing.steps.get(step).cloned());
            if self.begun == stage {
                self.begun += 1;
                self.record(name, now);
            }
            match next {
                None => self.at = (stage + 1, 0),
                Some(Step::UntilShown) if !seen.shown() => return Next::Nothing,
                Some(Step::UntilCompared) if !seen.compared => return Next::Nothing,
                Some(Step::UntilShown | Step::UntilCompared) => self.at.1 += 1,
                Some(Step::Rest(long)) => {
                    let since = *self.resting.get_or_insert(now);
                    if now.saturating_duration_since(since) < long {
                        return Next::Nothing;
                    }
                    (self.resting, self.at.1) = (None, step + 1);
                }
                Some(step) => {
                    self.at.1 += 1;
                    return Next::Step(step);
                }
            }
        }
    }

    /// Whether the scan is open, so that the script can be played: the first time it is, the
    /// times it took are noted and the script is written. A rehearsal whose scan has no volume to
    /// put on the card is ended once its slice is shown.
    fn opened(&mut self, seen: &Seen, now: Instant) -> bool {
        if self.on_card.is_some() {
            return true;
        }
        let since = now.saturating_duration_since(self.started);
        if seen.slice && self.first_slice.is_none() {
            self.first_slice = Some(since);
        }
        let scan = seen.scan.as_ref().filter(|_| seen.slice && seen.on_card);
        let Some(scan) = scan else {
            if seen.slice && seen.no_volume {
                self.end(now);
            }
            return false;
        };
        (self.on_card, self.dims) = (Some(since), seen.dims);
        self.script = script::of(scan);
        true
    }

    /// Begin timing a stage called `name` at `now`, the one before it being over.
    fn record(&mut self, name: &'static str, now: Instant) {
        self.close(now);
        self.recorded.push(Recorded {
            name,
            frames: Vec::new(),
            began: now,
            lasted: None,
        });
        self.issuing = Some(self.recorded.len() - 1);
    }

    /// Say how long the stage being timed lasted, at `now`, if that has not been said.
    fn close(&mut self, now: Instant) {
        if let Some(last) = self.recorded.last_mut() {
            let lasted = now.saturating_duration_since(last.began);
            last.lasted.get_or_insert(lasted);
        }
    }

    /// The script is over, or given up, at `now`: nothing more is timed.
    fn end(&mut self, now: Instant) {
        self.close(now);
        (self.over, self.issuing) = (true, None);
    }

    /// A frame begins. `finished` is the frame before it, whole, which goes to the stage it
    /// was drawn in; the frame that begins belongs to the stage whose step was last given.
    pub fn began(&mut self, finished: Option<Frame>) {
        let drawn_in = self.drawing.and_then(|stage| self.recorded.get_mut(stage));
        if let Some((stage, frame)) = drawn_in.zip(finished) {
            stage.frames.push(frame);
        }
        self.drawing = self.issuing;
    }

    /// What the rehearsal has to write down, as far as it got.
    pub fn report(&self) -> Report {
        let dims = self.dims.map(|[columns, rows, slices]| Dimensions {
            columns,
            rows,
            slices,
        });
        let stage = |stage: &Recorded| {
            StageReport::of(stage.name, &stage.frames, stage.lasted.unwrap_or_default())
        };
        Report {
            adapter: self.adapter.clone(),
            scan: dims,
            first_slice_ms: self.first_slice.map(milliseconds),
            on_card_ms: self.on_card.map(milliseconds),
            stages: self.recorded.iter().map(stage).collect(),
        }
    }
}

/// The file a rehearsal is asked to write, from the variable's `value`: none when it is not
/// set, or set to nothing.
pub fn asked(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|path| !path.is_empty()).map(PathBuf::from)
}

/// The file this run is asked to write a rehearsal's timings to, if it is a rehearsal.
pub fn asked_now() -> Option<PathBuf> {
    asked(std::env::var_os(VARIABLE))
}

/// Whether a run shows nothing kept from another run and keeps nothing itself: one that takes
/// a picture of the window does not, and nor does a rehearsal, which writes its `timings`
/// and nothing else. No preferences, places or annotations are read or written by either.
pub fn keeps_nothing(capturing: bool, timings: Option<&Path>) -> bool {
    capturing || timings.is_some()
}
