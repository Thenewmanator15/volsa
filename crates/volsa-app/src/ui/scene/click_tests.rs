//! Clicks on the scan in the 3D scene, drawn with no window: the window's thread asks a worker
//! for the surface and reads nothing of the volume itself, and what the worker answers is
//! acted on with the tool in hand, once.

use std::sync::Arc;

use egui::PointerButton;
use volsa_core::{HeldVolume, Patient, Point};

use super::*;
use crate::annotations::Shape;
use crate::reducer::reduce;
use crate::scene::Scene;
use crate::surface::Found;
use crate::testing::spill::{all_away, put_away};
use crate::testing::{THICK_SCAN, cube, id, thick_scan_ready};

/// The scene drawn frame after frame over one volume, as the window draws it.
struct Drawn {
    ctx: egui::Context,
    view: SceneView,
    volume: Arc<HeldVolume>,
}

impl Drawn {
    fn over(volume: Arc<HeldVolume>) -> Self {
        Self {
            ctx: egui::Context::default(),
            view: SceneView::new(None),
            volume,
        }
    }

    /// Draw one frame in which the mouse does what `events` say, and give what it asked for.
    fn frame(&mut self, state: &AppState, events: Vec<egui::Event>) -> Vec<Action> {
        let area = Rect::from_min_size(pos2(10.0, 20.0), Scene::FIRST_VIEWPORT.into());
        let mut asked = Vec::new();
        let input = egui::RawInput {
            events,
            ..egui::RawInput::default()
        };
        let sources = (Some(&self.volume), None);
        let mut output = self.ctx.run_ui(input, |ui| {
            show(ui, area, state, sources, &mut self.view, None, &mut asked);
        });
        output.textures_delta.clear();
        asked
    }

    /// Click the main button at a point of the window, and give what the click asked for.
    fn click(&mut self, state: &AppState, at: [f32; 2]) -> Vec<Action> {
        let button = |pressed| egui::Event::PointerButton {
            pos: pos2(at[0], at[1]),
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(state, vec![egui::Event::PointerMoved(pos2(at[0], at[1]))]);
        self.frame(state, vec![button(true)]);
        self.frame(state, vec![button(false)])
    }
}

fn answer(number: u64, tool: Tool, surface: Option<[f64; 3]>, twice: bool) -> Action {
    Action::Surface(SurfaceAction::Found(Found {
        number,
        series: id(THICK_SCAN),
        tool,
        surface: surface.map(|[x, y, z]| Point::new(x, y, z)),
        twice,
    }))
}

fn at(x: f64, y: f64, z: f64) -> Point<Patient> {
    Point::new(x, y, z)
}

/// Shows NV-02.
#[test]
fn a_click_on_the_scan_asks_a_worker_and_reads_nothing_of_a_volume_put_away() {
    let state = thick_scan_ready();
    let volume = cube(8, 100.0);
    let store = put_away(&volume);
    let mut drawn = Drawn::over(Arc::clone(&volume));
    let asked = drawn.click(&state, [410.0, 320.0]);
    let [Action::Surface(SurfaceAction::Ask(click))] = &asked[..] else {
        panic!("{asked:?}");
    };
    assert_eq!(click.at, [400.0, 300.0], "from the picture's own corner");
    assert_eq!(click.viewport, Scene::FIRST_VIEWPORT);
    assert_eq!(Some(&click.scene), scene_params(&state, 1.0).as_ref());
    assert!(!click.twice);
    assert_eq!(store.read_here(), [] as [usize; 0], "nothing was read here");
    assert_eq!(store.slabs_brought_back(), 0);
    assert!(all_away(&volume), "and every slab is still away");
}

/// Shows NV-03.
#[test]
fn with_no_volume_yet_a_click_with_the_marker_says_there_is_no_surface_at_once() {
    let mut state = thick_scan_ready();
    reduce(&mut state, Action::SetTool(Tool::Marker));
    let ctx = egui::Context::default();
    let mut view = SceneView::new(None);
    let area = Rect::from_min_size(pos2(10.0, 20.0), Scene::FIRST_VIEWPORT.into());
    let mut last = Vec::new();
    let button = |pressed| egui::Event::PointerButton {
        pos: pos2(410.0, 320.0),
        button: PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let moved = egui::Event::PointerMoved(pos2(410.0, 320.0));
    for events in [vec![moved], vec![button(true)], vec![button(false)]] {
        last.clear();
        let input = egui::RawInput {
            events,
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            show(ui, area, &state, (None, None), &mut view, None, &mut last);
        });
        output.textures_delta.clear();
    }
    let [Action::Post(notice)] = &last[..] else {
        panic!("{last:?}");
    };
    assert_eq!(notice.text, tools::NO_SURFACE);
}

/// Shows NV-03.
#[test]
fn the_answers_to_two_clicks_with_the_ruler_make_one_ruler_between_them() {
    let mut state = thick_scan_ready();
    reduce(&mut state, Action::SetTool(Tool::Ruler));
    let mut drawn = Drawn::over(cube(8, 100.0));
    reduce(
        &mut state,
        answer(1, Tool::Ruler, Some([0.0, 0.0, 0.0]), false),
    );
    let first = drawn.frame(&state, Vec::new());
    assert_eq!(first, [Action::Surface(SurfaceAction::Taken(1))]);
    assert_eq!(drawn.view.ruler_from, Some(at(0.0, 0.0, 0.0)), "one end");
    // Drawn again before the state has let the answer go, it is not acted on twice.
    assert_eq!(drawn.frame(&state, Vec::new()), []);
    reduce(&mut state, Action::Surface(SurfaceAction::Taken(1)));
    // A click that met nothing leaves the ruler open and says so; the next closes it.
    reduce(&mut state, answer(2, Tool::Ruler, None, false));
    reduce(
        &mut state,
        answer(3, Tool::Ruler, Some([3.0, 4.0, 0.0]), false),
    );
    let asked = drawn.frame(&state, Vec::new());
    let ruler = Shape::Ruler {
        a: [0.0; 3],
        b: [3.0, 4.0, 0.0],
    };
    let [Action::Post(notice), added, taken] = &asked[..] else {
        panic!("{asked:?}");
    };
    assert_eq!(notice.text, tools::NO_SURFACE);
    assert_eq!(added, &Action::AnnotationAdd(ruler));
    assert_eq!(taken, &Action::Surface(SurfaceAction::Taken(3)));
    assert_eq!(drawn.view.ruler_from, None, "the ruler is finished");
}

/// Shows NV-03.
#[test]
fn an_answer_places_a_marker_or_moves_the_position_and_a_double_click_centres_it() {
    let mut state = thick_scan_ready();
    let mut drawn = Drawn::over(cube(8, 100.0));
    reduce(
        &mut state,
        answer(1, Tool::Navigate, Some([1.0, 2.0, 3.0]), false),
    );
    reduce(
        &mut state,
        answer(2, Tool::Navigate, Some([1.0, 2.0, 3.0]), true),
    );
    let here = at(1.0, 2.0, 3.0);
    assert_eq!(
        drawn.frame(&state, Vec::new()),
        [
            Action::SetPosition(here),
            Action::SetPosition(here),
            Action::SceneCentre(here),
            Action::Surface(SurfaceAction::Taken(2)),
        ]
    );
    reduce(&mut state, Action::Surface(SurfaceAction::Taken(2)));
    reduce(&mut state, Action::SetTool(Tool::Marker));
    reduce(
        &mut state,
        answer(3, Tool::Marker, Some([4.0, 5.0, 6.0]), false),
    );
    let marker = Shape::Marker {
        at: [4.0, 5.0, 6.0],
    };
    assert_eq!(
        drawn.frame(&state, Vec::new()),
        [
            Action::AnnotationAdd(marker),
            Action::Surface(SurfaceAction::Taken(3)),
        ]
    );
}

/// Shows NV-04.
#[test]
fn an_answer_that_waited_while_the_tool_changed_places_nothing_and_is_let_go() {
    let mut state = thick_scan_ready();
    reduce(&mut state, Action::SetTool(Tool::Marker));
    let mut drawn = Drawn::over(cube(8, 100.0));
    reduce(
        &mut state,
        answer(1, Tool::Marker, Some([4.0, 5.0, 6.0]), false),
    );
    reduce(&mut state, Action::SetTool(Tool::Navigate));
    let asked = drawn.frame(&state, Vec::new());
    assert_eq!(asked, [Action::Surface(SurfaceAction::Taken(1))]);
}
