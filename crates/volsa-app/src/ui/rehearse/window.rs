//! A rehearsal in the window: what it sees of the window as a frame begins, where the script's
//! pointer goes, and writing the timings down once it is over.

use std::time::Instant;

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, ViewportCommand};
use volsa_core::Grid;

use super::script::{Cell, Scan, Step};
use super::{Next, Seen};
use crate::pictures::Pictures;
use crate::scene::SceneStatus;
use crate::stopwatch::Frame;
use crate::ui::viewport::{GAP, Gpu};
use crate::ui::{VolsaApp, floating, layout};

/// Whether an event is the pointer's, or the wheel's: a person's own are left out of a
/// rehearsal, so that only the script's pointer is in its frames.
fn of_the_pointer(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerMoved(_)
            | Event::MouseMoved(_)
            | Event::PointerButton { .. }
            | Event::PointerGone
            | Event::MouseWheel { .. }
            | Event::Touch { .. }
            | Event::Zoom(_)
    )
}

/// Where a part of the pictures is, when the pictures are in `pictures` and arranged to show
/// it: the same shares of the same area the window gives them.
pub fn cell_in(pictures: Rect, cell: Cell) -> Option<Rect> {
    let (_, rest) = layout::strip_and_pictures(pictures.shrink(GAP));
    match cell {
        Cell::Slices => layout::areas(Pictures::Slices, rest).slices,
        Cell::Plane(place) => {
            let planes = layout::areas(Pictures::Planes, rest).planes?;
            planes.get(place).copied()
        }
    }
}

/// The events that put the pointer `at` a share across and down `cell`, with the main button
/// going down or coming up there if `button` says so.
pub fn pointed(cell: Rect, at: [f32; 2], button: Option<bool>) -> Vec<Event> {
    let [across, down] = at;
    let pos = Pos2::new(
        cell.left() + across * cell.width(),
        cell.top() + down * cell.height(),
    );
    let pressed = button.map(|pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    std::iter::once(Event::PointerMoved(pos))
        .chain(pressed)
        .collect()
}

impl VolsaApp {
    /// What a rehearsal sees of the window as a frame begins.
    fn seen(&self) -> Seen {
        let state = self.session.state();
        let first = state.viewports.first();
        let series = first.and_then(|shown| shown.series.clone());
        let windowed = first.is_some_and(|shown| !shown.wl_pending);
        let volume = series.as_ref().and_then(|id| self.session.volume(id));
        let in_scene = series.is_some() && state.scene.series == series;
        let ready = in_scene && state.scene.status == SceneStatus::Ready;
        let held = volume.as_ref().is_some_and(|it| !self.scene.needs(it));
        let other = state.index.as_ref().and_then(|index| {
            let others = index
                .series
                .iter()
                .filter(|listed| Some(&listed.info.id) != series.as_ref());
            let largest = others.max_by_key(|listed| listed.slices.len());
            largest.map(|listed| listed.info.id.clone())
        });
        Seen {
            slice: windowed && self.gpus.first().is_some_and(Gpu::has_picture),
            on_card: ready && held && !self.scene.is_uploading(),
            no_volume: in_scene && matches!(state.scene.status, SceneStatus::Unavailable(_)),
            dims: volume.map(|volume| volume.dims()),
            compared: self.compared_shown(),
            scan: series.map(|series| Scan {
                slices: state.slices_in(0),
                series,
                other,
            }),
        }
    }

    /// As a frame's input is taken, in a rehearsal: leave the person's own pointer out, and do
    /// the script's next step. Its pointer goes into the input here; its actions wait for the
    /// frame to begin; and once it is over the timings are written and the window closes.
    pub(in crate::ui) fn rehearse(&mut self, ctx: &egui::Context, raw: &mut RawInput) {
        if self.watch.rehearsal.is_none() {
            return;
        }
        raw.events.retain(|event| !of_the_pointer(event));
        let seen = self.seen();
        let Some(rehearsal) = &mut self.watch.rehearsal else {
            return;
        };
        match rehearsal.next(&seen, Instant::now()) {
            Next::Nothing | Next::Step(Step::Rest(_) | Step::UntilShown | Step::UntilCompared) => {}
            Next::Step(Step::Act(action)) => self.watch.due.push(*action),
            Next::Step(Step::Point { cell, at, button }) => {
                let cell = cell_in(floating::area(ctx), cell);
                raw.events
                    .extend(cell.into_iter().flat_map(|cell| pointed(cell, at, button)));
            }
            Next::Step(Step::Leave) => raw.events.push(Event::PointerGone),
            Next::Step(Step::Hold(held)) => raw.events.push(Event::ModifiersChanged(held)),
            Next::Finished => {
                // Nothing can be said to anyone if writing fails: the window is about to close.
                let _ = rehearsal.report().write(rehearsal.path());
                self.watch.rehearsal = None;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
        // A rehearsal is drawn frame after frame until it is over; nothing else asks for this.
        ctx.request_repaint();
    }

    /// As a frame begins, in a rehearsal: `finished`, the frame before, goes to the stage it
    /// was drawn in, and what the script does in this frame is done.
    pub(in crate::ui) fn rehearsed(&mut self, finished: Option<Frame>) {
        if let Some(rehearsal) = &mut self.watch.rehearsal {
            rehearsal.began(finished);
        }
        for action in std::mem::take(&mut self.watch.due) {
            self.dispatch(action);
        }
    }
}
