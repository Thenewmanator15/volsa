//! The surface under a click in the 3D scene, found off the window's thread. Following a line
//! of sight through a volume reads values all the way along it, and a volume the graphics card
//! holds has been put away on disk: so the window asks, a worker follows the line, reading each
//! value where it lies, and the answer comes back as an action, in the order of the clicks.

use volsa_core::{Patient, Point, SeriesId};
use volsa_render::SceneParams;

use crate::annotations::Tool;
use crate::state::AppState;

/// A click on the scan's picture in the scene, as the window saw it.
#[derive(Debug, Clone, PartialEq)]
pub struct Click {
    /// What the picture was drawn from when it was clicked.
    pub scene: SceneParams,
    /// The size the picture was laid out at, in points.
    pub viewport: [f32; 2],
    /// Where in the picture, in points from its top left corner.
    pub at: [f32; 2],
    /// Whether it was the second click of a double-click while navigating, which also puts
    /// the point found in the middle of the picture.
    pub twice: bool,
}

/// A click for a worker to find the surface under.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// Which click this is, as the state counts them: the answer is given with it.
    pub number: u64,
    /// The series the scene showed.
    pub series: SeriesId,
    /// The tool that was in hand.
    pub tool: Tool,
    /// The click itself.
    pub click: Click,
}

/// What a worker found under a click.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// Which click it answers.
    pub number: u64,
    /// The series the scene showed when it was clicked.
    pub series: SeriesId,
    /// The tool that was in hand then.
    pub tool: Tool,
    /// The point of the patient on the surface there; `None` where the picture shows nothing.
    pub surface: Option<Point<Patient>>,
    /// Whether the click was the second of a double-click while navigating.
    pub twice: bool,
}

/// Something about finding the surface under a click in the scene.
#[derive(Debug, Clone, PartialEq)]
pub enum SurfaceAction {
    /// The scan's picture in the scene was clicked: have a worker find the surface there.
    Ask(Box<Click>),
    /// A worker has followed the line of sight of a click.
    Found(Found),
    /// The window has acted on every answer up to this click's.
    Taken(u64),
}

/// The clicks in the scene asked of the workers, and their answers until the window acts on
/// them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Surfaces {
    /// How many clicks have been asked in this run.
    pub asked: u64,
    /// The answers the window has still to act on, in the order of their clicks.
    pub found: Vec<Found>,
}

/// The answers the window is to act on now: those to clicks after click `after`, made on the
/// series the scene still shows with the tool still in hand. An answer to a click on another
/// series, or with another tool, is nobody's any more, and is passed over.
pub fn answers(state: &AppState, after: u64) -> impl Iterator<Item = &Found> {
    let shown = state.scene.series.as_ref();
    let still = move |found: &&Found| Some(&found.series) == shown && found.tool == state.tool;
    let found = state.surfaces.found.iter();
    found
        .filter(move |found| found.number > after)
        .filter(still)
}
