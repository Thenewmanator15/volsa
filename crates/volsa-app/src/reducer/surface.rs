//! Clicks in the 3D scene whose surface a worker finds: asked, answered, and acted on.

use crate::action::Effect;
use crate::state::AppState;
use crate::surface::{Ask, SurfaceAction, Surfaces};

/// Ask a worker for the surface under a click, keep its answer until the window has acted on
/// it, and let go of the answers it has. An answer to a click on a series the scene no longer
/// shows, or made with a tool no longer in hand, is dropped: it would place a point nobody
/// asked for.
pub(super) fn reduce(state: &mut AppState, action: SurfaceAction) -> Vec<Effect> {
    match action {
        SurfaceAction::Ask(click) => {
            let Some(series) = state.scene.series.clone() else {
                return Vec::new();
            };
            state.surfaces.asked += 1;
            let ask = Ask {
                number: state.surfaces.asked,
                series,
                tool: state.tool,
                click: *click,
            };
            return vec![Effect::FindSurface(Box::new(ask))];
        }
        SurfaceAction::Found(found) => {
            let shown = state.scene.series.as_ref() == Some(&found.series);
            if shown && found.tool == state.tool {
                state.surfaces.found.push(found);
            }
        }
        SurfaceAction::Taken(up_to) => {
            state.surfaces.found.retain(|found| found.number > up_to);
        }
    }
    Vec::new()
}

/// What is kept of the clicks when another export is opened: how many have been asked, so
/// that the number of a click is never used twice in a run, and no answer.
pub(super) fn emptied(surfaces: &Surfaces) -> Surfaces {
    Surfaces {
        asked: surfaces.asked,
        found: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use volsa_core::{Point, WindowLevel};
    use volsa_render::{Camera, Look, NamedView, SceneParams};

    use super::*;
    use crate::action::Action;
    use crate::annotations::Tool;
    use crate::reducer::reduce as reduce_all;
    use crate::surface::{Click, Found, answers};
    use crate::testing::{FINE_SCAN, THICK_SCAN, id, thick_scan_ready};

    fn click(twice: bool) -> Action {
        let scene = SceneParams {
            camera: Camera::looking(NamedView::Anterior, Point::new(0.0, 0.0, 0.0), 1.0),
            window: WindowLevel::new(50.0, 100.0),
            look: Look::Surface,
            cuts: Vec::new(),
            slice: None,
            quality: 1.0,
            skip_empty: true,
            light: volsa_render::Light::Even,
        };
        let click = Click {
            scene,
            viewport: [200.0, 100.0],
            at: [20.0, 30.0],
            twice,
        };
        Action::Surface(SurfaceAction::Ask(Box::new(click)))
    }

    fn found(number: u64, series: &str, tool: Tool) -> Found {
        Found {
            number,
            series: id(series),
            tool,
            surface: Some(Point::new(1.0, 2.0, 3.0)),
            twice: false,
        }
    }

    fn answer(found: Found) -> Action {
        Action::Surface(SurfaceAction::Found(found))
    }

    /// Shows NV-04.
    #[test]
    fn a_click_is_handed_to_a_worker_with_its_number_series_and_tool() {
        let mut state = thick_scan_ready();
        reduce_all(&mut state, Action::SetTool(Tool::Ruler));
        let first = reduce_all(&mut state, click(false));
        let second = reduce_all(&mut state, click(true));
        let asked = |effects: &[Effect]| match effects {
            [Effect::FindSurface(ask)] => {
                (ask.number, ask.series.clone(), ask.tool, ask.click.twice)
            }
            other => panic!("{other:?}"),
        };
        assert_eq!(asked(&first), (1, id(THICK_SCAN), Tool::Ruler, false));
        assert_eq!(asked(&second), (2, id(THICK_SCAN), Tool::Ruler, true));
        let mut empty = AppState::default();
        assert_eq!(
            reduce_all(&mut empty, click(false)),
            [],
            "no scan in the scene"
        );
    }

    /// Shows NV-04.
    #[test]
    fn answers_wait_in_order_until_the_window_has_acted_on_them() {
        let mut state = thick_scan_ready();
        let tool = state.tool;
        for number in 1..=3 {
            reduce_all(&mut state, answer(found(number, THICK_SCAN, tool)));
        }
        let waiting = |state: &AppState, after| -> Vec<u64> {
            answers(state, after).map(|found| found.number).collect()
        };
        assert_eq!(waiting(&state, 0), [1, 2, 3]);
        assert_eq!(
            waiting(&state, 2),
            [3],
            "those the window has not yet acted on"
        );
        reduce_all(&mut state, Action::Surface(SurfaceAction::Taken(2)));
        assert_eq!(waiting(&state, 0), [3]);
        reduce_all(&mut state, Action::Surface(SurfaceAction::Taken(3)));
        assert_eq!(state.surfaces.found, []);
    }

    /// Shows NV-04.
    #[test]
    fn an_answer_for_another_series_or_another_tool_places_nothing() {
        let mut state = thick_scan_ready();
        let tool = state.tool;
        reduce_all(&mut state, answer(found(1, FINE_SCAN, tool)));
        reduce_all(&mut state, answer(found(2, THICK_SCAN, Tool::Marker)));
        assert_eq!(state.surfaces.found, [], "neither is kept");
        // One that was kept is passed over once the tool in hand has changed.
        reduce_all(&mut state, answer(found(3, THICK_SCAN, tool)));
        assert_eq!(answers(&state, 0).count(), 1);
        reduce_all(&mut state, Action::SetTool(Tool::Marker));
        assert_eq!(answers(&state, 0).count(), 0);
    }
}
