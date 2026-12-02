//! What a run of frames comes to: the usual frame, the 99th in a hundred, the worst, how many
//! were over each budget, and where the worst frame's time went.

use std::time::Duration;

use super::{Frame, Phase};

/// A frame longer than this misses a screen drawn sixty times a second.
pub const SMOOTH: Duration = Duration::from_micros(16_700);
/// A frame longer than this misses two, which is seen as a stall.
pub const SLOW: Duration = Duration::from_millis(33);

/// What a run of frames comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Summary {
    /// How many frames there were.
    pub frames: usize,
    /// The usual frame: the middle one when they are put in order of how long they took.
    pub usual: Duration,
    /// The 99th frame in a hundred, in that order: all but one in a hundred were no longer.
    pub p99: Duration,
    /// The longest frame.
    pub worst: Duration,
    /// How many took longer than [`SMOOTH`].
    pub over_smooth: usize,
    /// How many took longer than [`SLOW`].
    pub over_slow: usize,
    /// The phase of the longest frame that took longest, and how long that phase took; `None`
    /// of no frames.
    pub worst_in: Option<(Phase, Duration)>,
}

impl Summary {
    /// What `frames` come to. `sorting` is room to put their times in order, emptied first:
    /// with room for every frame already in it, nothing is allocated.
    pub fn of<'a>(frames: impl Iterator<Item = &'a Frame>, sorting: &mut Vec<Duration>) -> Self {
        sorting.clear();
        let mut worst: Option<&Frame> = None;
        let mut longest = Duration::ZERO;
        for frame in frames {
            let whole = frame.whole();
            sorting.push(whole);
            if worst.is_none() || whole > longest {
                (worst, longest) = (Some(frame), whole);
            }
        }
        sorting.sort_unstable();
        let over = |budget: Duration| sorting.iter().filter(|took| **took > budget).count();
        Self {
            frames: sorting.len(),
            usual: nth_in_a_hundred(sorting, 50),
            p99: nth_in_a_hundred(sorting, 99),
            worst: longest,
            over_smooth: over(SMOOTH),
            over_slow: over(SLOW),
            worst_in: worst.map(Frame::longest),
        }
    }

    /// The speed line, for a person who has switched it on to say how slow Volsa is: the usual
    /// frame, the worst of the last few hundred, and the part of the window the worst spent
    /// longest in. `None` of no frames.
    pub fn line(&self) -> Option<String> {
        let (phase, _) = self.worst_in?;
        Some(format!(
            "Frame {}, worst {} ({})",
            milliseconds(self.usual),
            milliseconds(self.worst),
            phase.name()
        ))
    }
}

/// The time in `sorted`, which is in order, that `nth` in a hundred are no longer than: the
/// one at that rank, counting up. Nothing of no times.
fn nth_in_a_hundred(sorted: &[Duration], nth: usize) -> Duration {
    let rank = (sorted.len() * nth).div_ceil(100);
    let found = sorted.get(rank.saturating_sub(1));
    found.copied().unwrap_or_default()
}

/// A time as a person reads it: `0.4 ms`, `3.0 ms`, `12 ms`.
fn milliseconds(took: Duration) -> String {
    let ms = took.as_secs_f64() * 1000.0;
    if ms < 9.95 {
        format!("{ms:.1} ms")
    } else {
        format!("{ms:.0} ms")
    }
}
