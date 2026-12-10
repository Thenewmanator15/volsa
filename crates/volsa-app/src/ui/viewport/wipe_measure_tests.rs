//! Measuring in a view that compares two scans: the tools measure the scan shown, which is
//! left of the line; nothing is measured over the scan compared, right of it, and a person
//! who tries is told why.

use egui::Key;

use super::by_keys_tests::{keyed, press};
use super::tools_tests::{Rig, SIZE, over};
use crate::action::Action;
use crate::annotations::{Shape, Tool};
use crate::compare::{CompareAction, MEASURE_LEFT};
use crate::reducer::reduce;
use crate::state::AppState;
use crate::testing::{FINE_SCAN, id, thick_scan_ready};
use crate::ui::hand::Hand;

/// The 30-slice series shown in the first viewport, compared with the 64-slice one, the line
/// half way across, with `tool` in hand. The line stands at 200 points: columns 0 and 1 of the
/// 4 x 4 slice are left of it, 2 and 3 right of it.
fn comparing_with(tool: Tool) -> AppState {
    let mut state = thick_scan_ready();
    let with = id(FINE_SCAN);
    reduce(
        &mut state,
        Action::Compare(CompareAction::Start { viewport: 0, with }),
    );
    reduce(&mut state, Action::SetTool(tool));
    assert_eq!(state.tool, tool, "taken up while comparing");
    assert!(state.comparing(0).is_some(), "comparing");
    state
}

/// How many times the viewport said that only the scan left of the line is measured.
fn refusals(rig: &Rig) -> usize {
    let refused =
        |action: &&Action| matches!(action, Action::Post(notice) if notice.text == MEASURE_LEFT);
    rig.actions.iter().filter(refused).count()
}

/// Shows WP-20.
#[test]
fn a_ruler_left_of_the_line_is_measured_and_one_that_crosses_it_is_refused_with_a_sentence() {
    let state = comparing_with(Tool::Ruler);
    let hand = Hand::new(SIZE, SIZE);
    let mut rig = drawn_with_both();
    rig.drag(&hand, &state, (over(0.0, 0.0), over(1.0, 3.0)));
    assert!(
        matches!(rig.added()[..], [Shape::Ruler { .. }]),
        "{:?}",
        rig.actions
    );
    assert_eq!(refusals(&rig), 0);
    let mut rig = drawn_with_both();
    rig.drag(&hand, &state, (over(0.0, 1.0), over(3.0, 1.0)));
    assert_eq!(rig.added(), [] as [&Shape; 0], "{:?}", rig.actions);
    assert_eq!(refusals(&rig), 1, "{:?}", rig.actions);
}

/// Shows WP-20.
#[test]
fn a_press_right_of_the_line_begins_nothing_and_says_why() {
    let hand = Hand::new(SIZE, SIZE);
    for tool in [Tool::Marker, Tool::Ruler, Tool::Angle, Tool::Region] {
        let state = comparing_with(tool);
        let mut rig = drawn_with_both();
        rig.click(&hand, &state, 0, over(3.0, 0.0));
        // Whatever the tool, a press left of the line now begins from scratch.
        rig.click(&hand, &state, 0, over(0.0, 0.0));
        rig.click(&hand, &state, 0, over(1.0, 2.0));
        let added = rig.added();
        let begun_right = added.iter().any(|shape| {
            shape
                .points()
                .iter()
                .any(|at| (at[0] - over_x(&state, 3.0)).abs() < 1.0e-6)
        });
        assert!(!begun_right, "{tool:?}: {:?}", rig.actions);
        assert!(refusals(&rig) >= 1, "{tool:?}: {:?}", rig.actions);
    }
}

/// The patient's x of column `col` of the 30-slice series' slice 15.
fn over_x(state: &AppState, col: f64) -> f64 {
    let info = &state
        .series(&id(crate::testing::THICK_SCAN))
        .expect("listed")
        .info;
    let placement = info.voxel_to_patient.expect("placed");
    placement.apply(volsa_core::Point::new(col, 0.0, 15.0)).x
}

/// Shows WP-20.
#[test]
fn a_region_that_reaches_past_the_line_is_refused_and_one_left_of_it_is_measured() {
    let state = comparing_with(Tool::Region);
    let hand = Hand::new(SIZE, SIZE);
    let mut rig = drawn_with_both();
    rig.drag(&hand, &state, (over(0.7, 1.5), over(1.3, 2.5)));
    assert!(
        matches!(rig.added()[..], [Shape::Region { stats: Some(_), .. }]),
        "{:?}",
        rig.actions
    );
    let mut rig = drawn_with_both();
    // Its middle is left of the line; its right edge, 150 points on, is past it.
    rig.drag(&hand, &state, (over(1.0, 1.0), over(2.5, 2.0)));
    assert_eq!(rig.added(), [] as [&Shape; 0], "{:?}", rig.actions);
    assert_eq!(refusals(&rig), 1, "{:?}", rig.actions);
}

/// Shows WP-20.
#[test]
fn enter_right_of_the_line_places_nothing_and_left_of_it_places_the_point() {
    let state = comparing_with(Tool::Marker);
    let hand = Hand::new(SIZE, SIZE);
    let mut rig = keyed(&hand, &state);
    rig.both = true;
    // The keyboard point starts on the middle pixel, column 2: right of the line.
    let _ = press(&mut rig, (&hand, &state), &[Key::Enter]);
    assert_eq!(rig.added(), [] as [&Shape; 0], "{:?}", rig.actions);
    assert_eq!(refusals(&rig), 1, "{:?}", rig.actions);
    let _ = press(&mut rig, (&hand, &state), &[Key::ArrowLeft, Key::Enter]);
    assert!(
        matches!(rig.added()[..], [Shape::Marker { .. }]),
        "{:?}",
        rig.actions
    );
}

/// Shows WP-20.
#[test]
fn with_the_line_at_the_right_edge_the_whole_picture_is_measured_as_before() {
    let mut state = comparing_with(Tool::Ruler);
    let line = CompareAction::Line {
        viewport: 0,
        at: 1.0,
    };
    reduce(&mut state, Action::Compare(line));
    let hand = Hand::new(SIZE, SIZE);
    let mut rig = drawn_with_both();
    rig.drag(&hand, &state, (over(0.0, 1.0), over(3.0, 1.0)));
    assert!(
        matches!(rig.added()[..], [Shape::Ruler { .. }]),
        "{:?}",
        rig.actions
    );
    assert_eq!(refusals(&rig), 0);
}

/// A viewport drawn with both scans it compares, the line between them.
fn drawn_with_both() -> Rig {
    let mut rig = Rig::default();
    rig.both = true;
    rig
}

/// Shows WP-20.
#[test]
fn a_region_whose_middle_and_corner_are_left_of_the_line_but_whose_edge_is_not_is_refused() {
    let state = comparing_with(Tool::Region);
    let hand = Hand::new(SIZE, SIZE);
    let mut rig = drawn_with_both();
    // The middle at 180 points, the corner dragged to 110: its right edge reaches 250.
    rig.drag(&hand, &state, (over(1.3, 1.5), over(0.6, 2.5)));
    assert_eq!(rig.added(), [] as [&Shape; 0], "{:?}", rig.actions);
    assert_eq!(refusals(&rig), 1, "{:?}", rig.actions);
}

/// Shows WP-20.
#[test]
fn while_the_scan_compared_is_not_drawn_the_whole_picture_is_the_scan_shown_and_measured() {
    let state = comparing_with(Tool::Ruler);
    let hand = Hand::new(SIZE, SIZE);
    let mut rig = Rig::default();
    rig.drag(&hand, &state, (over(0.0, 1.0), over(3.0, 1.0)));
    assert!(
        matches!(rig.added()[..], [Shape::Ruler { .. }]),
        "{:?}",
        rig.actions
    );
    assert_eq!(refusals(&rig), 0);
}
