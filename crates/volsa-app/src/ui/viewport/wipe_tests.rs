//! The line of a view that compares two scans: dragged by its grip, moved with Alt and the
//! arrows, and the side the pointer is over noted; with the words each top corner says.

use egui::{Event, Key, Modifiers, Pos2, Rect, Sense, Ui, pos2, vec2};

use super::{pane, wipe};
use crate::action::Action;
use crate::compare::{COMPARED, CompareAction, NEWER, NUDGE, OLDER, SHOWN};
use crate::reducer::reduce;
use crate::state::AppState;
use crate::testing::{FINE_SCAN, id, thick_scan_ready};
use crate::ui::hand::{Hand, button};

const SIDE: f32 = 400.0;

fn comparing() -> AppState {
    let mut state = thick_scan_ready();
    let with = id(FINE_SCAN);
    reduce(
        &mut state,
        Action::Compare(CompareAction::Start { viewport: 0, with }),
    );
    state
}

/// Draw the line of view 0 over the whole window, as a view drawn with both scans does, and
/// keep what it asks.
fn drawn<'a>(state: &'a AppState, asked: &'a mut Vec<Action>) -> impl FnMut(&mut Ui) + 'a {
    move |ui: &mut Ui| {
        let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
        let view = ui.interact(cell, ui.id().with("the view"), Sense::click_and_drag());
        asked.extend(wipe::line(ui, &pane(state, 0, cell), &view, true));
    }
}

fn lines(asked: &[Action]) -> Vec<f32> {
    let line = |action: &Action| match action {
        Action::Compare(CompareAction::Line { at, .. }) => Some(*at),
        _ => None,
    };
    asked.iter().filter_map(line).collect()
}

/// Shows WP-10.
#[test]
fn the_line_is_dragged_by_its_grip_and_follows_the_pointer() {
    let state = comparing();
    let mut asked = Vec::new();
    let hand = Hand::new(SIDE, SIDE);
    let mut draw = drawn(&state, &mut asked);
    let middle = pos2(SIDE / 2.0, SIDE / 2.0);
    let _ = hand.settle(&mut draw);
    let _ = hand.pass(
        vec![Event::PointerMoved(middle), button(middle, true)],
        &mut draw,
    );
    for x in [180.0, 120.0, 80.0] {
        let _ = hand.pass(vec![Event::PointerMoved(pos2(x, 200.0))], &mut draw);
    }
    let _ = hand.pass(vec![button(pos2(80.0, 200.0), false)], &mut draw);
    drop(draw);
    let moved = lines(&asked);
    assert_eq!(moved.last().copied(), Some(80.0 / SIDE), "{asked:?}");
}

/// Shows WP-10.
#[test]
fn a_drag_away_from_the_line_is_not_the_lines() {
    let state = comparing();
    let mut asked = Vec::new();
    let hand = Hand::new(SIDE, SIDE);
    let mut draw = drawn(&state, &mut asked);
    let away = pos2(60.0, 200.0);
    let _ = hand.settle(&mut draw);
    let _ = hand.pass(
        vec![Event::PointerMoved(away), button(away, true)],
        &mut draw,
    );
    let _ = hand.pass(vec![Event::PointerMoved(pos2(10.0, 200.0))], &mut draw);
    let _ = hand.pass(vec![button(pos2(10.0, 200.0), false)], &mut draw);
    drop(draw);
    assert_eq!(lines(&asked), Vec::<f32>::new(), "{asked:?}");
}

/// Shows WP-10.
#[test]
fn alt_with_an_arrow_moves_the_line_and_the_side_pointed_at_is_noted() {
    let state = comparing();
    let mut asked = Vec::new();
    let hand = Hand::new(SIDE, SIDE);
    let mut draw = drawn(&state, &mut asked);
    let right = pos2(300.0, 100.0);
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::ALT,
    };
    let _ = hand.settle(&mut draw);
    let _ = hand.pass(vec![Event::PointerMoved(right)], &mut draw);
    let _ = hand.pass(vec![key(Key::ArrowLeft)], &mut draw);
    drop(draw);
    let nudged = Action::Compare(CompareAction::Nudge {
        viewport: 0,
        by: -NUDGE,
    });
    assert!(asked.contains(&nudged), "{asked:?}");
    let side = Action::Compare(CompareAction::Side {
        viewport: 0,
        right: true,
    });
    assert!(asked.contains(&side), "{asked:?}");
}

/// Shows WP-12.
#[test]
fn each_top_corner_names_its_scan_and_the_left_says_how_they_were_lined_up() {
    let state = comparing();
    let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
    let [left, right, _] = wipe::corners(&pane(&state, 0, cell)).expect("comparing");
    // The two made-up scans are of one study and one date.
    assert!(left[0].starts_with(SHOWN), "{left:?}");
    assert!(
        right.first().is_some_and(|line| line.starts_with(COMPARED)),
        "{right:?}"
    );
    assert!(
        left.iter().any(|line| line.contains("lined up")),
        "{left:?}"
    );
    assert_ne!(OLDER, NEWER);
}

/// Shows WP-18.
#[test]
fn no_value_is_read_right_of_the_line() {
    let state = comparing();
    let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
    let mut pane = pane(&state, 0, cell);
    pane.both = true;
    let (left, right) = (pos2(100.0, 200.0), pos2(300.0, 200.0));
    assert_eq!(wipe::over_the_shown(&pane, Some(left)), Some(left));
    assert_eq!(wipe::over_the_shown(&pane, Some(right)), None);
    let alone = thick_scan_ready();
    let pane = super::pane(&alone, 0, cell);
    assert_eq!(
        wipe::over_the_shown(&pane, Some(right)),
        Some(right),
        "not comparing"
    );
    let pane = super::pane(&state, 0, cell);
    assert_eq!(
        wipe::over_the_shown(&pane, Some(right)),
        Some(right),
        "comparing, the scan compared not drawn yet: all of the picture is the scan shown"
    );
}

/// Shows WP-18.
#[test]
fn the_grip_is_whole_inside_the_view_wherever_the_line_is() {
    let cell = Rect::from_min_size(pos2(10.0, 20.0), vec2(SIDE, SIDE));
    for x in [
        cell.left(),
        cell.left() + 1.0,
        cell.center().x,
        cell.right() - 1.0,
        cell.right(),
    ] {
        let grip = wipe::grip_at(cell, x);
        let round = Rect::from_center_size(grip, vec2(18.0, 18.0));
        assert!(cell.contains_rect(round), "{x}: {round:?} in {cell:?}");
    }
    assert_eq!(
        wipe::grip_at(cell, cell.center().x).x,
        cell.center().x,
        "on the line"
    );
}

/// Shows WP-18.
#[test]
fn the_window_numbers_are_those_of_the_scan_under_them() {
    let mut state = comparing();
    let shown = crate::ui::overlay::window_number(state.viewports[0].wl.width);
    let set = |state: &mut AppState, at| {
        let line = CompareAction::Line { viewport: 0, at };
        reduce(state, Action::Compare(line));
    };
    let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
    let window =
        |state: &AppState| wipe::corners(&pane(state, 0, cell)).expect("comparing")[2].clone();
    set(&mut state, 1.0);
    assert_eq!(window(&state).len(), 1);
    assert!(
        window(&state)[0].starts_with(&format!("W {shown}")),
        "{:?}",
        window(&state)
    );
    reduce(
        &mut state,
        Action::Compare(CompareAction::Side {
            viewport: 0,
            right: true,
        }),
    );
    let wl = volsa_core::WindowLevel::new(700.0, 1234.0);
    reduce(&mut state, Action::SetWindow { viewport: 0, wl });
    set(&mut state, 0.0);
    assert_eq!(
        window(&state),
        ["W 1234  L 700"],
        "all of the scan compared"
    );
    set(&mut state, 0.5);
    let both = window(&state);
    assert!(
        both[0].starts_with("Left W") && both[1] == "Right W 1234  L 700",
        "{both:?}"
    );
}

/// Shows WP-18.
#[test]
fn right_of_the_line_the_value_is_the_scan_compareds_read_in_its_own_place() {
    let state = comparing();
    let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
    let asked = std::cell::RefCell::new(Vec::new());
    let value_at = |series: &volsa_core::SeriesId, slice, pixel| {
        asked.borrow_mut().push((series.clone(), slice, pixel));
        Some(42.0)
    };
    let mut pane = pane(&state, 0, cell);
    pane.both = true;
    let right = wipe::value_under(&mut pane, &value_at, Some(pos2(300.0, 200.0)));
    assert_eq!(right, Some(42.0));
    assert!(pane.of_compared);
    let (series, _, (col, row)) = asked.borrow()[0].clone();
    assert_eq!(series, id(FINE_SCAN), "the scan compared, in its own place");
    assert!(col < 8 && row < 8, "{col} {row}");
    asked.borrow_mut().clear();
    let mut pane = super::pane(&state, 0, cell);
    pane.both = true;
    let left = wipe::value_under(&mut pane, &value_at, Some(pos2(100.0, 200.0)));
    assert_eq!(left, Some(42.0));
    assert!(!pane.of_compared);
    assert_eq!(
        asked.borrow()[0].0,
        id(crate::testing::THICK_SCAN),
        "the scan shown"
    );
}
