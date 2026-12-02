//! Saving the 3D scene to a file from the window: a picture, or a turntable drawn a picture
//! a frame. Either is drawn once the whole of the scene's volume is on the graphics device,
//! which is not hurried for it, and its file is made and written on a worker.

use egui_wgpu::RenderState;

use super::VolsaApp;
use super::scene::{self, export};
use crate::action::Action;

impl VolsaApp {
    /// Save the 3D scene as the person asked: a picture, or a turntable a picture a frame
    /// with its progress shown and a way to stop. Where to save is asked at once; the
    /// drawing begins when the whole volume is on the device, at this frame or a later one.
    /// How it went is posted as a notice.
    pub(super) fn save_scene(
        &mut self,
        ctx: &egui::Context,
        render: Option<&RenderState>,
        asked: Option<export::Asked>,
        actions: &mut Vec<Action>,
    ) {
        let drawable = scene::scene_params(self.session.state(), 1.0).is_some();
        if let Some(asked) = asked.filter(|_| drawable)
            && let Some(path) = export::choose(asked)
        {
            self.scene.save_when_held(asked, path);
        }
        if !self.scene.has_saving() && self.turntable.is_none() {
            return;
        }
        if !self.scene_is_held(render, ctx, actions) {
            // Its volume is on its way to the device, a little each frame: looked at again
            // at the next frame, and never waited for here.
            ctx.request_repaint();
            return;
        }
        if self.save_what_was_asked(ctx, render, actions) {
            self.turn_the_table(ctx, render, actions);
        }
    }

    /// Begin what was asked to be saved, now that the volume is on the device: a picture is
    /// drawn and handed to a worker to be made into its file; a turntable is set going.
    /// False when there is no device to draw with.
    fn save_what_was_asked(
        &mut self,
        ctx: &egui::Context,
        render: Option<&RenderState>,
        actions: &mut Vec<Action>,
    ) -> bool {
        let state = self.session.state();
        let viewport = state.scene.viewport;
        let asked = self.scene.take_saving();
        let Some(((asked, path), scene)) = asked.zip(scene::scene_params(state, 1.0)) else {
            return true;
        };
        if asked == export::Asked::Turntable {
            self.turntable = Some(export::Turntable::new(path, &scene, viewport));
            return true;
        }
        let pixels = scene::pixels(viewport, ctx.pixels_per_point());
        let notice = match self.scene.snapshot(render, &scene, viewport, pixels) {
            Some(Ok(rgba)) => {
                // A lit picture says so in the file as it does on the screen.
                let rgba = scene::stamp::noted(ctx, &scene, rgba, pixels);
                export::save_picture_on(self.session.workers(), path, rgba, pixels)
            }
            Some(Err(why)) => export::not_drawn(&why),
            None => return false,
        };
        actions.push(Action::Post(notice));
        true
    }

    /// Draw the next picture of the turntable being made, if one is; with every picture
    /// drawn, a worker puts them together and says how it went.
    fn turn_the_table(
        &mut self,
        ctx: &egui::Context,
        render: Option<&RenderState>,
        actions: &mut Vec<Action>,
    ) {
        let Some(mut making) = self.turntable.take() else {
            return;
        };
        if export::progress(ctx, &making) {
            return;
        }
        let next = making
            .next()
            .map(|(scene, viewport, size)| (scene.clone(), viewport, size));
        let Some((scene, viewport, size)) = next else {
            // Putting the pictures together takes a moment: a worker does it, and says how
            // it went.
            let meanwhile = export::finish_on(self.session.workers(), making);
            actions.push(Action::Post(meanwhile));
            return;
        };
        match self.scene.snapshot(render, &scene, viewport, size) {
            Some(Ok(rgba)) => {
                making.take(scene::stamp::noted(ctx, &scene, rgba, size));
                self.turntable = Some(making);
                ctx.request_repaint();
            }
            Some(Err(why)) => actions.push(Action::Post(export::not_drawn(&why))),
            None => {}
        }
    }

    /// Whether the whole of the scene's volume is on the graphics device, for a picture of
    /// it to be drawn. The pictures put it there a little each frame; with nothing yet begun
    /// (no picture has been laid out since the volume was built) the handing over begins
    /// here. A scene with no volume has nothing to wait for, and neither has one whose volume
    /// the device turned down for good: its picture is drawn from what the device holds, as
    /// the 3D view is. One a worker is making a smaller copy of is waited for.
    fn scene_is_held(
        &mut self,
        render: Option<&RenderState>,
        ctx: &egui::Context,
        actions: &mut Vec<Action>,
    ) -> bool {
        let shown = self.session.state().scene.series.as_ref();
        let volume = shown.and_then(|series| self.session.volume(series));
        let Some(volume) = volume else {
            return true;
        };
        if self.scene.needs(&volume) {
            let halved = self.scene.keep_on_card(render, Some(&volume), ctx);
            actions.extend(halved.map(|halved| Action::SceneUploaded { halved }));
        }
        !self.scene.awaits(&volume)
    }
}

#[cfg(test)]
mod tests;
