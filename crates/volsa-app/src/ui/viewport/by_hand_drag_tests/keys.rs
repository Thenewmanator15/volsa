//! The view's keys, the amber guess and the padlock while lining up by hand.

use super::*;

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

pub(super) fn hand_of(asked: &[Action]) -> Vec<HandAction> {
    let of = |action: &Action| match action {
        Action::Compare(CompareAction::Hand(hand)) => Some(hand.clone()),
        _ => None,
    };
    asked.iter().filter_map(of).collect()
}

/// Shows WP-H5.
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

/// Shows WP-H5.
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

/// Shows WP-H15.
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

/// Shows WP-H2.
#[test]
fn the_best_guess_is_written_in_amber_and_nothing_else_is() {
    assert_eq!(wipe::ink_of(GUESS), theme::WARNING);
    assert_eq!(wipe::ink_of(&guess_count(1, 3)), theme::WARNING);
    for line in [LINED_UP, BY_HAND, ADJUSTING, NOT_CONFIRMED] {
        assert_eq!(wipe::ink_of(line), crate::ui::pen::INK, "{line}");
    }
}

/// Shows WP-H15.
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
