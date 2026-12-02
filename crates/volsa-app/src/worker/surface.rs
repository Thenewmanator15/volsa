//! The surface under a click in the 3D scene, found on a worker: the line of sight is followed
//! through the volume kept, each value read where it lies, so that a volume put away on disk
//! stays there and the window's thread reads none of it.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use volsa_render::pick;

use super::{Shared, Workers, lock};
use crate::action::Action;
use crate::surface::{Ask, Found, SurfaceAction};

/// The clicks waiting for their surface to be found.
#[derive(Default)]
pub(super) struct Kit {
    /// The clicks not yet answered, oldest first.
    waiting: Mutex<VecDeque<Ask>>,
    /// Held while one is answered: one at a time, so that answers come in the order of the
    /// clicks. The two ends of a ruler are two clicks.
    turn: Mutex<()>,
}

impl Workers {
    /// Find the surface under a click in the scene, on a worker, and answer with it. A click
    /// on a series whose volume is not the one kept is answered with no surface.
    pub(super) fn find_surface(&self, ask: Ask) {
        lock(&self.shared.surfaces.waiting).push_back(ask);
        let shared = Arc::clone(&self.shared);
        self.spawn(move || shared.answer_a_click());
    }
}

impl Shared {
    /// Answer the oldest click waiting, once any being answered has been.
    fn answer_a_click(&self) {
        let _turn = lock(&self.surfaces.turn);
        let Some(ask) = lock(&self.surfaces.waiting).pop_front() else {
            return;
        };
        let volume = lock(&self.volumes).get(&ask.series);
        let click = &ask.click;
        let surface = volume
            .and_then(|volume| pick(&volume.in_place(), &click.scene, click.viewport, click.at));
        self.report(Action::Surface(SurfaceAction::Found(Found {
            number: ask.number,
            series: ask.series,
            tool: ask.tool,
            surface,
            twice: ask.click.twice,
        })));
    }
}
