//! The script's pointer: put where the window draws each part of the pictures, and taken by
//! the planes as a person's is.

use egui::{Event, Rect, pos2, vec2};

use crate::action::Action;
use crate::pictures::Pictures;
use crate::ui::hand::Hand;
use crate::ui::rehearse::script::{self, Cell, Scan, Step};
use crate::ui::rehearse::window::{cell_in, pointed};
use crate::ui::{layout, planes, viewport};

/// Where the pictures are in a made-up window: beside a rail and a panel, under a bar.
fn pictures() -> Rect {
    Rect::from_min_size(pos2(260.0, 30.0), vec2(860.0, 800.0))
}

/// Shows ST-07.
#[test]
fn each_part_of_the_pictures_is_where_the_window_draws_it() {
    let inside = pictures().shrink(viewport::GAP);
    let (strip, rest) = layout::strip_and_pictures(inside);
    let slices = cell_in(pictures(), Cell::Slices).expect("the slices");
    assert_eq!(slices, rest, "all of the pictures under the strip");
    assert!(slices.top() > strip.bottom());
    let drawn = layout::areas(Pictures::Planes, rest)
        .planes
        .expect("planes");
    for (place, plane) in drawn.into_iter().enumerate() {
        assert_eq!(cell_in(pictures(), Cell::Plane(place)), Some(plane));
        assert!(inside.contains_rect(plane));
    }
    assert_eq!(cell_in(pictures(), Cell::Plane(3)), None, "there are three");
}

/// Shows ST-07.
#[test]
fn the_pointer_is_moved_to_a_share_of_a_part_and_the_button_goes_down_or_up_there() {
    let cell = Rect::from_min_size(pos2(100.0, 200.0), vec2(400.0, 300.0));
    let at = pos2(200.0, 350.0);
    assert_eq!(pointed(cell, [0.25, 0.5], None), [Event::PointerMoved(at)]);
    let pressed = pointed(cell, [0.25, 0.5], Some(true));
    assert_eq!(pressed.len(), 2, "moved there, then pressed there");
    let down = matches!(
        pressed[1],
        Event::PointerButton { pos, pressed: true, button: egui::PointerButton::Primary, .. }
            if pos == at
    );
    assert!(down, "{pressed:?}");
    let released = pointed(cell, [0.25, 0.5], Some(false));
    assert!(matches!(
        released[1],
        Event::PointerButton { pressed: false, .. }
    ));
}

/// Shows ST-07.
#[test]
fn the_pointer_stays_on_the_pictures_and_the_button_is_held_only_to_move_the_position() {
    let scan = Scan {
        series: crate::testing::id(crate::testing::THICK_SCAN),
        slices: 30,
        other: None,
    };
    let mut pointed_in = Vec::new();
    for stage in script::of(&scan) {
        let mut down = false;
        let mut presses = 0;
        for step in &stage.steps {
            match step {
                Step::Point { cell, at, button } => {
                    assert!(at.iter().all(|share| (0.1..=0.9).contains(share)));
                    assert!(cell_in(pictures(), *cell).is_some());
                    presses += usize::from(*button == Some(true));
                    down = button.unwrap_or(down);
                }
                Step::Leave => assert!(!down, "the button is let go before leaving"),
                _ => {}
            }
        }
        assert!(!down, "{}", stage.name);
        if presses > 0 || stage.steps.contains(&Step::Leave) {
            pointed_in.push((stage.name, presses));
        }
    }
    let expected = [
        ("move the pointer over a slice", 0),
        ("move the pointer over each plane", 0),
        ("move the position on each plane", 3),
    ];
    assert_eq!(pointed_in, expected);
}

/// What the three planes did and wrote when drawn after `events`, with nothing behind them
/// to draw on: the 30-slice scan in the scene, and a cube of the value 5 to read from.
fn planes_after(events: Vec<Event>) -> (Vec<Action>, Vec<String>) {
    let state = crate::testing::thick_scan_ready();
    let scan = crate::testing::cube(80, 5.0);
    let hand = Hand::new(1400.0, 900.0);
    let cells = [0, 1, 2].map(|place| cell_in(pictures(), Cell::Plane(place)).expect("a plane"));
    let mut view = planes::PlanesView::new(None);
    let mut actions = Vec::new();
    let mut draw = |ui: &mut egui::Ui| {
        actions.clear();
        let read = |[c, r, s]: [u32; 3]| scan.value_in_memory(c, r, s).ok().flatten();
        let scan = planes::Scan {
            volume: &scan,
            value: &read,
        };
        let sources = (None, Some(scan), None);
        planes::show(ui, cells, &state, sources, &mut view, &mut actions);
    };
    let _ = hand.settle(&mut draw);
    let seen = hand.pass(events, &mut draw);
    (actions, seen.words)
}

/// Shows ST-07.
#[test]
fn the_planes_take_the_scripts_pointer_as_they_take_a_persons() {
    for place in 0..3 {
        let cell = cell_in(pictures(), Cell::Plane(place)).expect("a plane");
        // Over a plane, the value under the pointer is read and written.
        let (actions, words) = planes_after(pointed(cell, [0.5, 0.5], None));
        assert_eq!(actions, [], "moving the pointer changes nothing");
        assert!(
            words.iter().any(|word| word.starts_with("Value 5")),
            "plane {place} wrote {words:?}"
        );
        // With the button held on it, the position is moved to where the pointer is.
        let (actions, _) = planes_after(pointed(cell, [0.5, 0.5], Some(true)));
        assert!(
            matches!(actions.as_slice(), [Action::SetPosition(_)]),
            "plane {place} asked for {actions:?}"
        );
    }
    // Off the planes nothing is read and nothing moved.
    let (actions, words) = planes_after(vec![Event::PointerGone]);
    assert_eq!(actions, []);
    assert!(!words.iter().any(|word| word.starts_with("Value")));
}
