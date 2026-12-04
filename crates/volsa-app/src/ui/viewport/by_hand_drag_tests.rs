//! Lining up by hand in a view: the pointer's drags and the view's keys turned into steps, the
//! amber guess and the padlock. Every number is made up.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Sense, Ui, pos2, vec2};
use volsa_render::ViewTransform;

use super::by_hand::view_axes;
use super::by_hand_tests::viewed;
use super::*;
use crate::compare::{
    ADJUSTING, BY_HAND, CompareAction, GUESS, HandAction, HandStep, LINED_UP, NOT_CONFIRMED, NUDGE,
    guess_count,
};
use crate::testing::thick_scan_compared;
use crate::ui::hand::Hand;

const SIDE: f32 = 400.0;

/// Draw the line of view 0 over the whole window, as a view drawn with both scans does, and
/// keep what it asks.
fn drawn<'a>(state: &'a AppState, asked: &'a mut Vec<Action>) -> impl FnMut(&mut Ui) + 'a {
    move |ui: &mut Ui| {
        let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
        let view = ui.interact(cell, ui.id().with("the view"), Sense::click_and_drag());
        asked.extend(wipe::line(ui, &pane(state, 0, cell), &view, true));
    }
}

/// The sides of the picture of view 0 drawn over the whole window, in the patient per point.
fn sides_of(state: &AppState) -> [[f64; 3]; 2] {
    let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
    from_card::picture_in_patient(&pane(state, 0, cell))
        .expect("placed")
        .1
}

fn steps(asked: &[Action]) -> Vec<(HandStep, bool)> {
    let step = |action: &Action| match action {
        Action::Compare(CompareAction::Hand(HandAction::Step { step, starts, .. })) => {
            Some((*step, *starts))
        }
        _ => None,
    };
    asked.iter().filter_map(step).collect()
}

fn moved_by(asked: &[Action]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for (step, _) in steps(asked) {
        if let HandStep::Move { mm } = step {
            for (part, add) in sum.iter_mut().zip(mm) {
                *part += add;
            }
        }
    }
    sum
}

fn turned_by(asked: &[Action]) -> f64 {
    let turns = steps(asked).into_iter().filter_map(|(step, _)| match step {
        HandStep::Turn { degrees, .. } => Some(degrees),
        HandStep::Move { .. } => None,
    });
    turns.sum()
}

/// Press at `from`, move through `through`, and let go, with `held` held throughout.
fn drag(state: &AppState, held: Modifiers, from: Pos2, through: &[Pos2]) -> Vec<Action> {
    let mut asked = Vec::new();
    let hand = Hand::new(SIDE, SIDE);
    let mut draw = drawn(state, &mut asked);
    let _ = hand.settle(&mut draw);
    let press = vec![Event::PointerMoved(from), pressed(from, true, held)];
    let _ = hand.pass_with(held, press, &mut draw);
    for at in through {
        let _ = hand.pass_with(held, vec![Event::PointerMoved(*at)], &mut draw);
    }
    let last = through.last().copied().unwrap_or(from);
    let _ = hand.pass_with(held, vec![pressed(last, false, held)], &mut draw);
    drop(draw);
    asked
}

fn pressed(at: Pos2, down: bool, modifiers: Modifiers) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: down,
        modifiers,
    }
}

fn close_by(a: [f64; 3], b: [f64; 3], within: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < within)
}

/// Shows WP-H3.
#[test]
fn a_drag_moves_the_scan_as_far_as_the_pointer_at_any_zoom() {
    for zoom in [1.0, 2.0] {
        let state = viewed(
            ViewTransform {
                zoom,
                ..ViewTransform::fit()
            },
            false,
        );
        let asked = drag(
            &state,
            Modifiers::NONE,
            pos2(100.0, 200.0),
            &[pos2(150.0, 200.0)],
        );
        let [across, _] = sides_of(&state);
        let wanted = across.map(|part| part * 50.0);
        assert!(
            close_by(moved_by(&asked), wanted, 1e-6),
            "{zoom}: {asked:?}"
        );
        let first = steps(&asked).first().copied();
        let still = HandStep::Move { mm: [0.0; 3] };
        assert_eq!(first, Some((still, true)), "a zero move that starts");
    }
}

/// Shows WP-H4.
#[test]
fn a_shift_drag_turns_the_scan_about_where_the_drag_began_about_the_axis_out_of_the_screen() {
    let state = thick_scan_compared(true);
    let p = pos2(100.0, 200.0);
    let through = [p + vec2(40.0, 0.0), p + vec2(0.0, -40.0)];
    let asked = drag(&state, Modifiers::SHIFT, p, &through);
    assert!((turned_by(&asked) - 90.0).abs() < 1e-3, "{asked:?}");
    let cell = Rect::from_min_size(Pos2::ZERO, vec2(SIDE, SIDE));
    let (corner, [across, along]) =
        from_card::picture_in_patient(&pane(&state, 0, cell)).expect("placed");
    let under = [
        corner.x + 100.0 * across[0] + 200.0 * along[0],
        corner.y + 100.0 * across[1] + 200.0 * along[1],
        corner.z + 100.0 * across[2] + 200.0 * along[2],
    ];
    let out = view_axes(&state, 0).expect("placed").out;
    for (step, _) in steps(&asked) {
        if let HandStep::Turn { about, axis, .. } = step {
            assert!(close_by(about, under, 1e-6), "{about:?} {under:?}");
            assert!(close_by(axis, out, 1e-9));
        }
    }
}

/// Shows WP-H4.
#[test]
fn a_turn_waits_until_the_pointer_is_clear_of_where_the_drag_began() {
    let state = thick_scan_compared(true);
    let p = pos2(100.0, 200.0);
    let near = [p + vec2(3.0, 1.0), p + vec2(-2.0, 4.0)];
    let asked = drag(&state, Modifiers::SHIFT, p, &near);
    assert_eq!(turned_by(&asked), 0.0, "{asked:?}");
    // Clear of it, and then a quarter turn anticlockwise as seen: only that is counted.
    let far = [near[0], near[1], p + vec2(40.0, 0.0), p + vec2(0.0, -40.0)];
    let asked = drag(&state, Modifiers::SHIFT, p, &far);
    assert!((turned_by(&asked) - 90.0).abs() < 1e-3, "{asked:?}");
    for (step, _) in steps(&asked) {
        let numbers: Vec<f64> = match step {
            HandStep::Move { mm } => mm.to_vec(),
            HandStep::Turn {
                about,
                axis,
                degrees,
            } => about
                .iter()
                .chain(&axis)
                .copied()
                .chain([degrees])
                .collect(),
        };
        assert!(numbers.iter().all(|n| n.is_finite()), "{step:?}");
    }
}

/// Shows WP-H3.
#[test]
fn a_drag_follows_the_pointer_in_a_mirrored_and_turned_view() {
    let view = ViewTransform {
        flip_h: true,
        quarter_turns: 1,
        ..ViewTransform::fit()
    };
    let state = viewed(view, false);
    let asked = drag(
        &state,
        Modifiers::NONE,
        pos2(100.0, 200.0),
        &[pos2(150.0, 200.0)],
    );
    let [across, _] = sides_of(&state);
    assert!(close_by(
        moved_by(&asked),
        across.map(|part| part * 50.0),
        1e-6
    ));
    let p = pos2(100.0, 200.0);
    let through = [p + vec2(40.0, 0.0), p + vec2(0.0, -40.0)];
    let asked = drag(&state, Modifiers::SHIFT, p, &through);
    assert!(turned_by(&asked) > 0.0, "anticlockwise as seen: {asked:?}");
}

/// Shows WP-H15.
#[test]
fn a_drag_on_the_lines_grip_moves_the_line_and_not_the_scan() {
    let state = thick_scan_compared(true);
    let grip = pos2(SIDE / 2.0, SIDE / 2.0);
    let asked = drag(&state, Modifiers::NONE, grip, &[pos2(120.0, 200.0)]);
    let line = |action: &Action| matches!(action, Action::Compare(CompareAction::Line { .. }));
    assert!(asked.iter().any(line), "{asked:?}");
    assert_eq!(steps(&asked), [], "{asked:?}");
}

/// Shows WP-H15.
#[test]
fn right_and_middle_drags_and_the_wheel_are_left_as_they_were() {
    let state = thick_scan_compared(true);
    for button in [PointerButton::Secondary, PointerButton::Middle] {
        let mut asked = Vec::new();
        let hand = Hand::new(SIDE, SIDE);
        let mut draw = drawn(&state, &mut asked);
        let _ = hand.settle(&mut draw);
        let at = pos2(100.0, 200.0);
        let press = |pressed| Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let _ = hand.pass(vec![Event::PointerMoved(at), press(true)], &mut draw);
        let _ = hand.pass(vec![Event::PointerMoved(pos2(160.0, 240.0))], &mut draw);
        let _ = hand.pass(vec![press(false)], &mut draw);
        drop(draw);
        assert_eq!(steps(&asked), [], "{button:?}");
    }
}

/// Shows WP-H15.
#[test]
fn with_a_ruler_in_hand_a_drag_while_lining_up_by_hand_moves_the_scan_and_draws_nothing() {
    let state = AppState {
        tool: crate::annotations::Tool::Ruler,
        ..thick_scan_compared(true)
    };
    let asked = drag(
        &state,
        Modifiers::NONE,
        pos2(100.0, 200.0),
        &[pos2(150.0, 200.0)],
    );
    assert!(!steps(&asked).is_empty(), "{asked:?}");
    assert!(!tools::drawing(&state, 0), "the ruler draws nothing");
    let measuring = AppState {
        tool: crate::annotations::Tool::Ruler,
        ..thick_scan_compared(false)
    };
    assert!(tools::drawing(&measuring, 0));
}

/// Shows WP-H4.
#[test]
fn a_shift_drag_that_passes_over_where_it_began_in_one_frame_turns_nothing_for_it() {
    let state = thick_scan_compared(true);
    let p = pos2(100.0, 200.0);
    // Up, then round to the left (a quarter turn anticlockwise), then straight across the
    // start to the right in one frame: an angle no hand made.
    let through = [
        p + vec2(0.0, -20.0),
        p + vec2(-20.0, 0.0),
        p + vec2(20.0, 0.0),
    ];
    let asked = drag(&state, Modifiers::SHIFT, p, &through);
    assert!((turned_by(&asked) - 90.0).abs() < 1e-3, "{asked:?}");
}

/// Shows WP-H5.
#[test]
fn the_view_leaves_enter_and_the_arrows_to_a_button_that_has_the_keyboard() {
    let state = thick_scan_compared(true);
    let mut asked = Vec::new();
    let hand = Hand::new(SIDE, SIDE);
    let mut view_drawn = drawn(&state, &mut asked);
    let mut draw = |ui: &mut Ui| {
        let button = ui.put(
            Rect::from_min_size(pos2(10.0, SIDE + 10.0), vec2(80.0, 20.0)),
            egui::Button::new("Elsewhere"),
        );
        ui.memory_mut(|memory| memory.request_focus(button.id));
        view_drawn(ui);
    };
    let _ = hand.settle(&mut draw);
    for key in [Key::Enter, Key::ArrowRight] {
        let event = Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let _ = hand.pass(vec![event], &mut draw);
    }
    drop(draw);
    drop(view_drawn);
    assert_eq!(hand_of(&asked), [], "{asked:?}");
}

/// Shows WP-H5.
#[test]
fn ctrl_z_while_volsa_fine_tunes_takes_nothing_back_of_the_measurements() {
    let mut state = thick_scan_compared(true);
    let comparing = state.viewports[0]
        .compare
        .as_deref_mut()
        .expect("comparing");
    let go = comparing.hand.as_mut().expect("adjusting");
    go.tuning = Some(crate::compare::Tuning::Running);
    let mut asked = Vec::new();
    let mut left = false;
    let hand = Hand::new(SIDE, SIDE);
    let mut view_drawn = drawn(&state, &mut asked);
    let mut draw = |ui: &mut Ui| {
        view_drawn(ui);
        // What the keys of the list would see after the view.
        left |= ui.input(|input| {
            let z = |event: &Event| matches!(event, Event::Key { key: Key::Z, .. });
            input.events.iter().any(z)
        });
    };
    let _ = hand.settle(&mut draw);
    let _ = hand.pass(vec![Event::PointerMoved(pos2(100.0, 200.0))], &mut draw);
    let event = Event::Key {
        key: Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    let _ = hand.pass_with(Modifiers::COMMAND, vec![event], &mut draw);
    drop(draw);
    drop(view_drawn);
    assert!(!left, "Ctrl+Z is the view's while it is lined up by hand");
    assert_eq!(
        hand_of(&asked),
        [],
        "nothing to take back while fine-tuning"
    );
}

mod keys;
use keys::hand_of;
