//! Timing the window: the stopwatch each frame is timed with, the speed line a person can
//! switch on to say how slow Volsa is, and the rehearsal that plays a fixed script and writes
//! its timings down.
//!
//! A frame is timed from the start of `logic` to the end of `ui`, by laps. How long the whole
//! of it took, with what the window library did after `ui`, is known only when the next frame
//! begins, which is when it is charged. Nothing here asks for a frame to be drawn: a window
//! at rest stays at rest, and the speed line then shows the frames that were drawn last.

use std::time::{Duration, Instant};

use super::VolsaApp;
use super::rehearse::Rehearsal;
use crate::action::Action;
use crate::stopwatch::{self, Frame, Phase, Recorder, Summary};

/// What the window keeps for timing itself.
#[derive(Debug, Default)]
pub struct Watch {
    /// The last few hundred frames.
    recorder: Recorder,
    /// Whether the speed line is shown. Off as Volsa starts, and not kept from run to run.
    shown: bool,
    /// The rehearsal being played, if Volsa was started for one.
    pub(super) rehearsal: Option<Rehearsal>,
    /// What the rehearsal's script does in the frame that is about to begin.
    pub(super) due: Vec<Action>,
}

impl Watch {
    /// A stopwatch for a window that plays `rehearsal`, if it was started for one.
    pub fn new(rehearsal: Option<Rehearsal>) -> Self {
        Self {
            rehearsal,
            ..Self::default()
        }
    }

    /// Begin timing a pass of the window. `again` says the interface is drawing the frame's
    /// pass a second time before showing it, which is still the same frame. `whole` is how
    /// long the window library says the frame before took, in seconds, without the wait for
    /// the screen. Gives the frame before, finished, when this begins a new one.
    pub fn begin(&mut self, again: bool, whole: Option<f32>) -> Option<Frame> {
        let now = Instant::now();
        if again {
            self.recorder.again(now);
            return None;
        }
        let whole = whole.and_then(|seconds| Duration::try_from_secs_f32(seconds).ok());
        self.recorder.begin(now, whole)
    }

    /// Charge the time since the last lap to `phase`.
    pub fn lap(&mut self, phase: Phase) {
        self.recorder.lap(phase, Instant::now());
    }

    /// Charge the time since the last lap to the pictures, but for what they spent handing
    /// data to the graphics card, which is charged to the uploads.
    pub fn pictures(&mut self) {
        self.recorder
            .within(Phase::Uploads, stopwatch::take_handed());
        self.lap(Phase::Pictures);
    }

    /// End the frame, charging the time since the last lap to `phase`.
    pub fn end(&mut self, phase: Phase) {
        self.recorder.end(phase, Instant::now());
    }

    /// Show the speed line, or hide it.
    pub fn toggle_line(&mut self) {
        self.shown = !self.shown;
    }

    /// What the speed line says of the frames kept, while it is shown.
    pub fn line(&mut self) -> Option<Summary> {
        self.shown.then(|| self.recorder.summary())
    }
}

impl VolsaApp {
    /// Begin timing a pass of the window, and, in a rehearsal, do what its script does in this
    /// frame before anything else, so that the whole of what it costs is in the frame.
    pub(super) fn begin_frame(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let again = ctx.current_pass_index() > 0;
        let finished = self.watch.begin(again, frame.info().cpu_usage);
        if again || self.watch.rehearsal.is_none() {
            return;
        }
        self.rehearsed(finished);
        self.watch.lap(Phase::Actions);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows ST-06.
    #[test]
    fn the_speed_line_is_off_until_it_is_switched_on_and_goes_off_again() {
        let mut watch = Watch::default();
        assert_eq!(watch.line(), None, "off as Volsa starts");
        let _ = watch.begin(false, None);
        watch.lap(Phase::Bars);
        watch.end(Phase::Actions);
        assert_eq!(watch.line(), None, "frames are timed all the same");
        watch.toggle_line();
        let said = watch.line().expect("shown");
        assert_eq!(said.frames, 1);
        watch.toggle_line();
        assert_eq!(watch.line(), None);
    }

    /// Shows ST-06.
    #[test]
    fn the_speed_line_is_one_action_found_by_the_words_of_someone_reporting_slowness() {
        use crate::ui::commands::{self, Does, Request};
        let command = commands::find("speed.show").expect("listed");
        assert!(matches!(command.does, Does::Ask(Request::SpeedLine)));
        for word in ["speed", "slow", "frame"] {
            assert!(command.words.contains(&word), "{word}");
        }
        let state = crate::state::AppState::default();
        assert_eq!((command.why_not)(&state), None, "with or without a scan");
        assert!(commands::offered(command, &state));
        // No other action asks for it, and it is on no key to be pressed by mistake.
        let asking =
            |command: &&commands::Command| matches!(command.does, Does::Ask(Request::SpeedLine));
        assert_eq!(commands::all().iter().filter(asking).count(), 1);
        assert_eq!(command.key, None);
    }

    /// Shows ST-04.
    #[test]
    fn a_pass_drawn_again_is_the_same_frame_and_the_whole_comes_with_the_next() {
        let mut watch = Watch::default();
        watch.toggle_line();
        assert_eq!(watch.begin(false, None), None);
        watch.end(Phase::Actions);
        assert_eq!(watch.begin(true, Some(0.5)), None, "no frame is finished");
        watch.pictures();
        watch.end(Phase::Actions);
        assert_eq!(watch.line().map(|said| said.frames), Some(1));
        // A second and a half, as the window library gives it; what is no time is not taken.
        let finished = watch.begin(false, Some(1.5)).expect("finished");
        assert_eq!(finished.whole(), Duration::from_secs_f32(1.5));
        watch.end(Phase::Actions);
        let finished = watch.begin(false, Some(f32::NAN)).expect("finished");
        assert_eq!(finished.took(Phase::Painting), Duration::ZERO);
    }
}
