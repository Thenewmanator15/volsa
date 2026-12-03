//! A picture of the window that compares two scans, asked for with `wipe` in
//! `VOLSA_CAPTURE_SHOW`: the scan shown is compared with the scan most like it from another
//! day once its volume is ready, and the picture waits until the scan compared is on the card
//! and lined up. `first` puts the line at the right edge (all of the scan shown), `second` at
//! the left (all of the scan compared), and `asscanned` switches the fit off.

use super::{VolsaApp, wants};
use crate::action::Action;
use crate::compare::{CompareAction, Lining, other_to_compare};
use crate::scene::SceneStatus;

impl VolsaApp {
    /// Compare, and place the line, as the picture asks: a thing a frame, each done only
    /// while it is not done yet.
    pub(super) fn pose_the_wipe(&mut self) {
        if !wants("wipe") {
            return;
        }
        let state = self.session.state();
        let Some((viewport, comparing)) = state.compared() else {
            let viewport = state.active;
            if let Some(with) = other_to_compare(state, viewport) {
                let start = CompareAction::Start { viewport, with };
                self.session.dispatch(Action::Compare(start));
            }
            return;
        };
        let line = if wants("first") {
            1.0
        } else if wants("second") {
            0.0
        } else {
            comparing.line
        };
        let toggle = wants("asscanned") && comparing.fit_on;
        if (line - comparing.line).abs() > f32::EPSILON {
            let at = CompareAction::Line { viewport, at: line };
            self.session.dispatch(Action::Compare(at));
        }
        if toggle {
            self.session
                .dispatch(Action::Compare(CompareAction::ToggleFit(viewport)));
        }
    }

    /// Whether a picture of the window has the volume in it as it should be: none is to come;
    /// or it is ready and, with the 3D view among the pictures, drawn there whole and sharpened (or,
    /// for a picture of the preview, drawn at all), and the planes, if they are shown and to be
    /// drawn smooth, have the curve they are drawn from. A picture that compares waits for the
    /// scan compared, whole on the card, and for the fit.
    pub(super) fn volume_shown(&self) -> bool {
        let state = self.session.state();
        let preview = wants("preview");
        let shown = match state.scene.status {
            SceneStatus::Building { .. } => preview && self.scene.has_picture(),
            SceneStatus::Ready => {
                let plain = !state.planes.smooth || !crate::planes::in_sight(state);
                let curve = plain || self.planes.is_smooth();
                let busy = self.scene.is_uploading() || self.scene.is_sharpening();
                let full = preview || !busy;
                curve && (!self.scene_in_sight() || self.scene.has_picture() && full)
            }
            SceneStatus::Empty | SceneStatus::Unavailable(_) => true,
        };
        shown && (!wants("wipe") || self.compared_shown())
    }

    /// Whether the comparison a picture asks for is on the screen as it will stay: the scan
    /// compared whole on the card and its lining up done, or it could not be had.
    pub(in crate::ui) fn compared_shown(&self) -> bool {
        let Some((_, comparing)) = self.session.state().compared() else {
            return false;
        };
        let failed = matches!(comparing.ready, crate::compare::Readiness::Failed(_));
        let fitting = comparing.fit_on && matches!(comparing.lining, Lining::Fitting(_));
        failed || (self.compared.on_card().is_some() && !fitting)
    }
}
