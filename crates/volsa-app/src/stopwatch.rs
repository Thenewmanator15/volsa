//! A stopwatch on the window's own thread: how long each frame took, and which part of the
//! frame the time went on.
//!
//! The window draws a frame only when something asks for one, so a frame here is the work of
//! one frame from its start to its end, never the wait between two. A frame is timed by
//! laps: at the end of each part of the frame the time since the last lap is charged to that
//! part, which costs one reading of the clock. The last [`RING`] frames are kept, in room made
//! once, and nothing is allocated as a frame is recorded.
//!
//! What it holds is times and counts. Nothing of a scan, a file or a person is in it.

use std::cell::Cell;
use std::time::{Duration, Instant};

mod summary;
#[cfg(test)]
mod tests;

pub use summary::Summary;

/// How many frames are remembered: the last eight seconds or so of a window drawn sixty times a
/// second.
pub const RING: usize = 512;
/// How many phases a frame has.
pub const PHASES: usize = 9;

/// A part of a frame of the window's thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Taking in what the workers reported and changing the state for each report.
    Reports,
    /// What a frame does besides: remembering the window, moving playback on, making the small
    /// pictures of the scans, reading a file's tags.
    Upkeep,
    /// The bar across the top, the line along the bottom and the rail of scans.
    Bars,
    /// The strip and the pictures: the slices, the planes and the 3D view, without what was
    /// handed to the graphics card for them.
    Pictures,
    /// Handing data to the graphics card: slabs of a volume, labels, a slice, a curve.
    Uploads,
    /// The tab panel.
    Panel,
    /// The notices, the windows that float, the keys and the search.
    Rest,
    /// Changing the state for what the person did in the frame, and handing the work that
    /// calls for to the workers.
    Actions,
    /// What the frame took outside Volsa's own code: the interface turning what was laid out
    /// into triangles and the graphics card being given them. Not the wait for the screen.
    Painting,
}

impl Phase {
    /// Every phase, in the order a frame meets them.
    pub const ALL: [Self; PHASES] = [
        Self::Reports,
        Self::Upkeep,
        Self::Bars,
        Self::Pictures,
        Self::Uploads,
        Self::Panel,
        Self::Rest,
        Self::Actions,
        Self::Painting,
    ];

    /// What the phase is called, in the speed line and in a rehearsal's file.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Reports => "reports",
            Self::Upkeep => "upkeep",
            Self::Bars => "bars and rail",
            Self::Pictures => "pictures",
            Self::Uploads => "uploads",
            Self::Panel => "panel",
            Self::Rest => "notices and keys",
            Self::Actions => "actions",
            Self::Painting => "painting",
        }
    }
}

/// How long each phase of one frame took.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Frame {
    /// The time charged to each phase, in the order of [`Phase::ALL`].
    phases: [Duration; PHASES],
}

impl Frame {
    /// A frame whose pictures took `took` and nothing else took any time.
    #[cfg(test)]
    pub fn of_pictures(took: Duration) -> Self {
        let mut frame = Self::default();
        frame.add(Phase::Pictures, took);
        frame
    }

    /// The time charged to a phase.
    #[cfg(test)]
    pub fn took(&self, phase: Phase) -> Duration {
        let charged = Phase::ALL.iter().zip(&self.phases);
        let found = charged.into_iter().find(|(one, _)| **one == phase);
        found.map_or(Duration::ZERO, |(_, took)| *took)
    }

    /// The time charged to each phase, in the order of [`Phase::ALL`].
    pub fn phases(&self) -> impl Iterator<Item = (Phase, Duration)> + '_ {
        Phase::ALL.into_iter().zip(self.phases.iter().copied())
    }

    /// The whole frame: every phase together.
    pub fn whole(&self) -> Duration {
        self.phases.iter().sum()
    }

    /// The phase that took longest, and how long; the earlier of two that took as long.
    pub fn longest(&self) -> (Phase, Duration) {
        let charged = Phase::ALL.into_iter().zip(self.phases);
        let first = (Phase::Reports, Duration::ZERO);
        charged.fold(
            first,
            |longest, one| {
                if one.1 > longest.1 { one } else { longest }
            },
        )
    }

    /// Charge `took` more to a phase.
    fn add(&mut self, phase: Phase, took: Duration) {
        let charged = Phase::ALL.iter().zip(&mut self.phases);
        if let Some((_, so_far)) = charged.into_iter().find(|(one, _)| **one == phase) {
            *so_far += took;
        }
    }
}

/// A frame that is being timed.
#[derive(Debug, Clone, Copy)]
struct Open {
    /// When the last lap ended.
    last: Instant,
    /// What has been charged so far.
    frame: Frame,
    /// Time already charged to a phase of its own, to be left out of the lap it fell in.
    owed: Duration,
}

/// The last [`RING`] frames of the window's thread.
#[derive(Debug)]
pub struct Recorder {
    /// The frames kept, in a ring.
    ring: Box<[Frame]>,
    /// Where in the ring the next frame goes.
    next: usize,
    /// How many frames the ring holds.
    kept: usize,
    /// The frame being timed, if one is.
    open: Option<Open>,
    /// Whether the frame last recorded was ended, and has still to be told how long the whole
    /// of it took.
    awaiting: bool,
    /// Room to put the frames' times in order, for a summary.
    sorting: Vec<Duration>,
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

impl Recorder {
    /// A recorder with no frames, and all the room it will ever use.
    pub fn new() -> Self {
        Self {
            ring: vec![Frame::default(); RING].into_boxed_slice(),
            next: 0,
            kept: 0,
            open: None,
            awaiting: false,
            sorting: Vec::with_capacity(RING),
        }
    }

    /// Begin a frame at `now`. `whole_of_last` is how long the window library says the frame
    /// before took from end to end, if it says: what that frame did not time itself is charged
    /// to its [`Phase::Painting`]. Gives the frame before as it now stands, if this call
    /// finished it. A frame that was begun and never ended, as when the window is out of sight
    /// and nothing is drawn, is kept as far as it got.
    pub fn begin(&mut self, now: Instant, whole_of_last: Option<Duration>) -> Option<Frame> {
        let finished = if let Some(unfinished) = self.open.take() {
            self.push(unfinished.frame);
            Some(unfinished.frame)
        } else if std::mem::take(&mut self.awaiting) {
            if let (Some(whole), Some(last)) = (whole_of_last, self.last_mut()) {
                let painting = whole.saturating_sub(last.whole());
                last.add(Phase::Painting, painting);
            }
            self.last().copied()
        } else {
            None
        };
        self.open = Some(Open {
            last: now,
            frame: Frame::default(),
            owed: Duration::ZERO,
        });
        finished
    }

    /// Go on with the frame that was last ended, at `now`: the interface draws a pass again
    /// before showing it, and both passes are one frame. With no such frame, one is begun.
    pub fn again(&mut self, now: Instant) {
        let ended = std::mem::take(&mut self.awaiting);
        let frame = self
            .last()
            .copied()
            .filter(|_| ended && self.open.is_none());
        let Some(frame) = frame else {
            let _ = self.begin(now, None);
            return;
        };
        self.next = (self.next + RING - 1) % RING;
        self.kept -= 1;
        self.open = Some(Open {
            last: now,
            frame,
            owed: Duration::ZERO,
        });
    }

    /// Charge the time since the last lap to `phase`.
    pub fn lap(&mut self, phase: Phase, now: Instant) {
        if let Some(open) = &mut self.open {
            let since = now.saturating_duration_since(open.last);
            let owed = std::mem::take(&mut open.owed);
            open.frame.add(phase, since.saturating_sub(owed));
            open.last = now;
        }
    }

    /// Charge `took` to `phase`, for work timed where it was done in the middle of another
    /// phase: the lap it fell in is charged that much less.
    pub fn within(&mut self, phase: Phase, took: Duration) {
        if let Some(open) = &mut self.open {
            open.frame.add(phase, took);
            open.owed += took;
        }
    }

    /// End the frame at `now`, charging the time since the last lap to `phase`.
    pub fn end(&mut self, phase: Phase, now: Instant) {
        self.lap(phase, now);
        if let Some(open) = self.open.take() {
            self.push(open.frame);
            self.awaiting = true;
        }
    }

    /// The frames kept, oldest first.
    pub fn frames(&self) -> impl Iterator<Item = &Frame> {
        let (newer, older) = self.ring.split_at(self.next.min(self.ring.len()));
        let from = (older.len() + newer.len()).saturating_sub(self.kept);
        older.iter().chain(newer).skip(from)
    }

    /// The frame last recorded.
    pub fn last(&self) -> Option<&Frame> {
        let place = (self.next + RING - 1) % RING;
        self.ring.get(place).filter(|_| self.kept > 0)
    }

    /// What the frames kept come to.
    pub fn summary(&mut self) -> Summary {
        let mut sorting = std::mem::take(&mut self.sorting);
        let summary = Summary::of(self.frames(), &mut sorting);
        self.sorting = sorting;
        summary
    }

    /// How much room the ring and the sorting take, in frames and in times: the tests hold
    /// both still.
    #[cfg(test)]
    pub fn room(&self) -> (usize, usize) {
        (self.ring.len(), self.sorting.capacity())
    }

    /// The frame last recorded, to add to.
    fn last_mut(&mut self) -> Option<&mut Frame> {
        let place = (self.next + RING - 1) % RING;
        self.ring.get_mut(place).filter(|_| self.kept > 0)
    }

    /// Put a frame in the ring, over the oldest when it is full.
    fn push(&mut self, frame: Frame) {
        if let Some(place) = self.ring.get_mut(self.next) {
            *place = frame;
        }
        self.next = (self.next + 1) % RING;
        self.kept = (self.kept + 1).min(RING);
    }
}

thread_local! {
    /// How long this thread has spent handing data to the graphics card since it was last
    /// asked: the window's thread adds to it where the handing is done, deep in the pictures,
    /// and takes it once a frame.
    static HANDED: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// Do a piece of work that hands data to the graphics card, and note how long it took for the
/// frame it is done in. Two readings of the clock.
pub fn handing<Made>(work: impl FnOnce() -> Made) -> Made {
    let began = Instant::now();
    let made = work();
    HANDED.with(|handed| handed.set(handed.get() + began.elapsed()));
    made
}

/// How long this thread has spent in [`handing`] since this was last asked.
pub fn take_handed() -> Duration {
    HANDED.with(Cell::take)
}
