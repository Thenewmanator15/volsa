//! How long the graphics device takes over the scene's picture drawn in full, found without
//! the window's thread ever waiting for the device: a picture is handed over to be timed, and
//! its time is taken in at a later frame, when the device has said. Which pictures are timed
//! is as it was when the window waited: the first in full after a coarser one, any of a kind
//! not timed yet, and every so often while the moving scene is drawn in full. A picture lit
//! from the side is a kind of its own, timed apart from an even one, and one drawn with rough
//! shadows is not one in full (`gpu/sharpen.rs` says which a scene's picture is).

use std::time::Duration;

use egui_wgpu::{RenderState, wgpu};
use volsa_render::{CardTimer, Look};

use super::pace::{TIME_EVERY, TIMING_TRIES};

/// What a timing is of: the picture's size in pixels, the look, whether it was drawn as
/// labelled solids, and whether it was lit from the side, which takes longer.
pub(super) type Timed = ([u32; 2], Look, bool, bool);

/// How long the device takes over a picture drawn in full.
pub(super) struct Timing {
    /// What times a picture without waiting for it.
    timer: CardTimer,
    /// The last time taken in, and what picture it was of.
    took: Option<(Timed, Duration)>,
    /// What the picture being timed is of, until its time comes; `None` once the scene's
    /// volume has changed, and the time is of nothing drawn any more.
    asked: Option<Timed>,
    /// How many pictures in full have been drawn since one was timed, and how many
    /// times a picture could not be timed because the device was busy.
    untimed: u32,
    tries: u32,
    /// Whether the picture before this one was drawn in full.
    was_full: bool,
}

impl Timing {
    /// Nothing timed yet, on the window's device.
    pub(super) fn new(render: &RenderState) -> Self {
        Self {
            timer: CardTimer::new(&render.device, &render.queue),
            took: None,
            asked: None,
            untimed: 0,
            tries: 0,
            was_full: false,
        }
    }

    /// Forget every time: the device holds another volume. A time still on its way is of
    /// the volume before, and is dropped when it comes.
    pub(super) fn forget(&mut self) {
        (self.took, self.asked) = (None, None);
        (self.untimed, self.tries, self.was_full) = (0, 0, false);
    }

    /// Take in the time of the picture being timed, if the device has said: never waits.
    pub(super) fn settle(&mut self, device: &wgpu::Device) {
        let was_waiting = self.is_waiting();
        let took = self.timer.took(device);
        let given_up = was_waiting && !self.is_waiting() && took.is_none();
        self.take_in(took, given_up);
    }

    /// What the timer said of the picture being timed: how long it took, or that it has
    /// `given_up` without a time, its stamps not to be read. A picture given up counts as a
    /// try at timing its kind, as one handed over while the device was busy does: a device
    /// whose stamps can never be read would otherwise have a window at rest draw its picture
    /// again, to time it, for ever.
    fn take_in(&mut self, took: Option<Duration>, given_up: bool) {
        let Some(of) = self.asked.take_if(|_| given_up || took.is_some()) else {
            return;
        };
        if let Some(took) = took.filter(|_| !given_up) {
            self.took = Some((of, took));
            (self.untimed, self.tries) = (0, 0);
        } else {
            self.tries += u32::from(self.is_stale(&of));
        }
    }

    /// How long the device took over the last picture like `wanted` it was timed over.
    pub(super) fn full_took(&self, wanted: &Timed) -> Option<Duration> {
        let (timed, took) = self.took.as_ref()?;
        (timed == wanted).then_some(*took)
    }

    /// Whether a picture's time is on its way, to be taken in at a later frame.
    pub(super) fn is_waiting(&self) -> bool {
        self.timer.is_waiting()
    }

    /// Whether a picture in full like `wanted` has been drawn and not timed, the device
    /// having been busy, and it is worth drawing one again to time it.
    pub(super) fn wants(&self, wanted: &Timed, quality: f32) -> bool {
        let untimed = self.full_took(wanted).is_none();
        quality >= 1.0 && untimed && self.tries < TIMING_TRIES && !self.is_waiting()
    }

    /// Whether the picture about to be drawn is to be timed: one in full that is the first
    /// after a coarser one, or of a kind not timed yet, or the next of every so many while
    /// the moving scene is drawn in full; and none while another's time is on its way.
    pub(super) fn is_due(&mut self, of: &Timed, quality: f32) -> bool {
        let full = quality >= 1.0;
        let stale = self.is_stale(of);
        let due = full && (stale || !self.was_full || self.untimed >= TIME_EVERY);
        self.was_full = full;
        if !due || self.is_waiting() {
            self.untimed += u32::from(full && !due);
            return false;
        }
        true
    }

    /// Whether no picture like `of` has been timed.
    fn is_stale(&self, of: &Timed) -> bool {
        self.took.as_ref().is_none_or(|(timed, _)| timed != of)
    }

    /// What the pass of a picture that is due is given, so that the device stamps its start
    /// and end; `None` on a device that does not.
    pub(super) fn stamps(&self) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.timer.pass_stamps()
    }

    /// Hand a picture's drawing to the device and come straight back; one that is `due` is
    /// to be timed, and its time is taken in by [`Timing::settle`] at a later frame.
    pub(super) fn submit(
        &mut self,
        render: &RenderState,
        work: wgpu::CommandEncoder,
        of: Timed,
        due: bool,
    ) {
        if !due {
            render.queue.submit([work.finish()]);
            return;
        }
        let stale = self.is_stale(&of);
        if self.timer.submit(&render.device, &render.queue, work) {
            self.asked = Some(of);
        } else {
            // The device was busy: this picture says nothing of how long one takes.
            self.tries += u32::from(stale);
        }
    }
}

#[cfg(test)]
mod tests;
