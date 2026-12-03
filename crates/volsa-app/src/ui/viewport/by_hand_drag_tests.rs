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

#[test]
fn a_drag_on_the_lines_grip_moves_the_line_and_not_the_scan() {
    let state = thick_scan_compared(true);
    let grip = pos2(SIDE / 2.0, SIDE / 2.0);
    let asked = drag(&state, Modifiers::NONE, grip, &[pos2(120.0, 200.0)]);
    let line = |action: &Action| matches!(action, Action::Compare(CompareAction::Line { .. }));
    assert!(asked.iter().any(line), "{asked:?}");
    assert_eq!(steps(&asked), [], "{asked:?}");
}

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

/// What pressing `key` with `held`, the pointer in the view, asks of the view.
fn key(state: &AppState, key: Key, held: Modifiers) -> Vec<Action> {
    let mut asked = Vec::new();
    let hand = Hand::new(SIDE, SIDE);
    let mut draw = drawn(state, &mut asked);
    let _ = hand.settle(&mut draw);
    let _ = hand.pass(vec![Event::PointerMoved(pos2(100.0, 200.0))], &mut draw);
    let event = Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: held,
    };
    let _ = hand.pass_with(held, vec![event], &mut draw);
    drop(draw);
    asked
}

fn hand_of(asked: &[Action]) -> Vec<HandAction> {
    let of = |action: &Action| match action {
        Action::Compare(CompareAction::Hand(hand)) => Some(hand.clone()),
        _ => None,
    };
    asked.iter().filter_map(of).collect()
}

#[test]
fn the_arrows_move_the_scan_a_millimetre_and_five_with_shift_and_alt_arrows_stay_the_lines() {
    let state = thick_scan_compared(true);
    let axes = view_axes(&state, 0).expect("placed");
    let step = |mm| HandAction::Step {
        viewport: 0,
        step: HandStep::Move { mm },
        starts: true,
    };
    let right = key(&state, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(hand_of(&right), [step(axes.right)]);
    let up = key(&state, Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!(hand_of(&up), [step(axes.down.map(|part| -5.0 * part))]);
    let alt = key(&state, Key::ArrowLeft, Modifiers::ALT);
    let nudged = Action::Compare(CompareAction::Nudge {
        viewport: 0,
        by: -NUDGE,
    });
    assert!(alt.contains(&nudged), "{alt:?}");
    assert_eq!(hand_of(&alt), []);
}

#[test]
fn enter_locks_ctrl_z_takes_back_and_escape_cancels_while_lining_up_by_hand() {
    let state = thick_scan_compared(true);
    assert_eq!(
        hand_of(&key(&state, Key::Enter, Modifiers::NONE)),
        [HandAction::Lock(0)]
    );
    let undo = key(&state, Key::Z, Modifiers::COMMAND);
    assert_eq!(hand_of(&undo), [HandAction::Undo(0)]);
    assert!(!undo.contains(&Action::Undo));
    let escape = key(&state, Key::Escape, Modifiers::NONE);
    assert_eq!(hand_of(&escape), [HandAction::Cancel(0)]);
    assert!(!escape.contains(&Action::Compare(CompareAction::Stop(0))));
}

#[test]
fn nothing_is_dragged_while_volsa_fine_tunes() {
    let mut state = thick_scan_compared(true);
    let comparing = state.viewports[0]
        .compare
        .as_deref_mut()
        .expect("comparing");
    let go = comparing.hand.as_mut().expect("adjusting");
    go.tuning = Some(crate::compare::Tuning::Running);
    let asked = drag(
        &state,
        Modifiers::NONE,
        pos2(100.0, 200.0),
        &[pos2(150.0, 200.0)],
    );
    assert_eq!(steps(&asked), [], "{asked:?}");
}

#[test]
fn the_best_guess_is_written_in_amber_and_nothing_else_is() {
    assert_eq!(wipe::ink_of(GUESS), theme::WARNING);
    assert_eq!(wipe::ink_of(&guess_count(1, 3)), theme::WARNING);
    for line in [LINED_UP, BY_HAND, ADJUSTING, NOT_CONFIRMED] {
        assert_eq!(wipe::ink_of(line), crate::ui::pen::INK, "{line}");
    }
}

#[test]
fn a_locked_line_up_shows_a_padlock_that_unlocks_it() {
    let mut locked = thick_scan_compared(true);
    let lock = Action::Compare(CompareAction::Hand(HandAction::Lock(0)));
    let _ = crate::reducer::reduce(&mut locked, lock);
    let named = "Unlock the line-up";
    let mut asked = Vec::new();
    let hand = Hand::new(SIDE, SIDE);
    let mut draw = drawn(&locked, &mut asked);
    let seen = hand.settle(&mut draw);
    assert!(seen.bounds_of(named).is_some(), "{:?}", seen.named());
    assert!(hand.click_named(named, &mut draw));
    drop(draw);
    assert_eq!(hand_of(&asked), [HandAction::Unlock(0)]);
    let mut off = locked.clone();
    let _ = crate::reducer::reduce(&mut off, Action::Compare(CompareAction::ToggleFit(0)));
    for state in [off, thick_scan_compared(false), thick_scan_compared(true)] {
        let mut asked = Vec::new();
        let mut draw = drawn(&state, &mut asked);
        let seen = Hand::new(SIDE, SIDE).settle(&mut draw);
        assert!(seen.bounds_of(named).is_none(), "{:?}", seen.named());
    }
}
