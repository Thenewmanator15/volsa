//! Lining the scan compared up by hand: begun from what is shown, stepped, taken back one drag
//! at a time, and cancelled back exactly. Every number is made up.

use volsa_core::Affine;
use volsa_volume::Rigid;

use super::compare_fit_tests::{
    Kind, act, fitted_on_the_t1s, lined, lined_up, ready, two_visits, uid, words,
};
use super::guess_tests::guesses;
use super::*;
use crate::compare::{
    ADJUSTING, CompareAction, FitFound, HandAction, HandStep, MOST_STEPS, Who, stepped,
    why_not_switch,
};

fn fit_rigid() -> Rigid {
    Rigid::from_degrees([2.0, -1.0, 3.0], [0.0; 3], [6.0, -4.0, 2.0])
}

fn hand(action: HandAction) -> CompareAction {
    CompareAction::Hand(action)
}

fn step(step: HandStep, starts: bool) -> CompareAction {
    hand(HandAction::Step {
        viewport: 0,
        step,
        starts,
    })
}

fn placement(state: &AppState) -> Option<Rigid> {
    state.comparing(0).expect("comparing").placement()
}

fn adjusting(state: &AppState) -> Option<&crate::compare::Adjusting> {
    state.comparing(0)?.hand.as_ref()
}

/// Two made-up visits compared on their T1s, with Volsa's line-up found as `found`.
fn compared(found: &FitFound) -> AppState {
    let mut state = two_visits(Kind::T1, true);
    ready(&mut state, &uid(2, Kind::T1));
    act(&mut state, fitted_on_the_t1s(found));
    state
}

fn adjusting_a_fit() -> AppState {
    let mut state = compared(&lined(fit_rigid(), false));
    act(&mut state, hand(HandAction::Begin(0)));
    state
}

/// Shows WP-H6.
#[test]
fn adjusting_starts_from_what_is_shown() {
    let state = adjusting_a_fit();
    let go = adjusting(&state).expect("adjusting");
    assert_eq!(
        (go.placement, go.began_who),
        (fit_rigid(), Some(Who::Volsa))
    );
    assert_eq!(words(&state), [ADJUSTING]);

    let mut state = compared(&FitFound::Guessed(guesses(3)));
    act(&mut state, CompareAction::NextGuess(0));
    act(&mut state, hand(HandAction::Begin(0)));
    let go = adjusting(&state).expect("adjusting");
    let second = guesses(3).get(1).map(|g| g.rigid);
    assert_eq!(
        (Some(go.placement), go.began_who),
        (second, Some(Who::Guess))
    );

    let mut state = compared(&FitFound::Failed);
    act(&mut state, hand(HandAction::Begin(0)));
    let go = adjusting(&state).expect("adjusting");
    assert_eq!((go.placement, go.began_who), (Rigid::NONE, None));

    let mut state = compared(&lined(fit_rigid(), false));
    act(&mut state, CompareAction::ToggleFit(0));
    act(&mut state, hand(HandAction::Begin(0)));
    let go = adjusting(&state).expect("adjusting");
    assert_eq!((go.placement, go.began_who), (Rigid::NONE, None));
    assert!(state.comparing(0).expect("comparing").fit_on);
    assert_eq!(placement(&state), Some(Rigid::NONE));
}

/// Shows WP-H6 and WP-H13.
#[test]
fn a_step_moves_the_scan_and_asks_nothing_of_the_workers() {
    let mut state = adjusting_a_fit();
    let by = HandStep::Move {
        mm: [2.0, 0.0, 0.0],
    };
    let effects = act(&mut state, step(by, true));
    assert_eq!(effects, []);
    let moved = stepped(&fit_rigid(), &by);
    assert_eq!(placement(&state), Some(moved));
    assert_eq!(lined_up(&state), moved.first_to_second());
}

/// Shows WP-H6.
#[test]
fn undo_steps_back_one_drag_at_a_time() {
    let mut state = adjusting_a_fit();
    let by = |x| HandStep::Move { mm: [x, 0.0, 0.0] };
    // A drag: one step that starts, then three that do not.
    act(&mut state, step(by(0.0), true));
    for _ in 0..3 {
        act(&mut state, step(by(1.0), false));
    }
    let after_the_drag = placement(&state);
    // Then a key: one step that starts.
    act(&mut state, step(by(5.0), true));
    act(&mut state, hand(HandAction::Undo(0)));
    assert_eq!(placement(&state), after_the_drag);
    act(&mut state, hand(HandAction::Undo(0)));
    assert_eq!(placement(&state), Some(fit_rigid()), "exactly as it began");
    let before = state.clone();
    act(&mut state, hand(HandAction::Undo(0)));
    assert_eq!(state, before, "nothing to take back changes nothing");
}

/// Shows WP-H6.
#[test]
fn cancel_puts_the_placement_and_the_switch_back_exactly() {
    let mut state = compared(&lined(fit_rigid(), false));
    act(&mut state, CompareAction::ToggleFit(0));
    let lining = state.comparing(0).expect("comparing").lining;
    act(&mut state, hand(HandAction::Begin(0)));
    let turn = HandStep::Turn {
        about: [1.0, 2.0, 3.0],
        axis: [0.0, 0.0, 1.0],
        degrees: 12.0,
    };
    act(&mut state, step(HandStep::Move { mm: [3.0; 3] }, true));
    act(&mut state, step(turn, true));
    act(&mut state, hand(HandAction::Cancel(0)));
    let it = state.comparing(0).expect("comparing");
    assert_eq!(it.hand, None);
    assert!(!it.fit_on);
    assert_eq!(it.lining, lining);
    assert_eq!(it.lined_up(), Affine::identity());
}

/// Shows WP-H6.
#[test]
fn the_steps_of_a_go_are_bounded() {
    let mut state = adjusting_a_fit();
    for _ in 0..=MOST_STEPS {
        act(
            &mut state,
            step(
                HandStep::Move {
                    mm: [0.1, 0.0, 0.0],
                },
                true,
            ),
        );
    }
    assert_eq!(
        adjusting(&state).expect("adjusting").steps.len(),
        MOST_STEPS
    );
}

/// Shows WP-H6.
#[test]
fn the_switch_and_a_second_begin_do_nothing_while_adjusting() {
    let mut state = adjusting_a_fit();
    act(&mut state, step(HandStep::Move { mm: [1.0; 3] }, true));
    let before = state.clone();
    assert_eq!(act(&mut state, CompareAction::ToggleFit(0)), []);
    act(&mut state, hand(HandAction::Begin(0)));
    assert_eq!(state, before);
    assert_eq!(
        why_not_switch(&state, 0),
        Some("Lock or cancel the line-up by hand first.")
    );
}

/// Shows WP-H6.
#[test]
fn stopping_the_comparison_drops_the_go() {
    let mut state = adjusting_a_fit();
    act(&mut state, CompareAction::Stop(0));
    act(
        &mut state,
        CompareAction::Start {
            viewport: 0,
            with: uid(2, Kind::T1),
        },
    );
    assert_eq!(adjusting(&state), None);
}

/// Shows WP-H6.
#[test]
fn two_scans_of_one_sitting_are_not_lined_up_by_hand_and_say_why() {
    let mut state = two_visits(Kind::Phase, true);
    // The first visit's two scans share its Frame of Reference.
    ready(&mut state, &uid(1, Kind::T1));
    let why = crate::compare::why_not_adjust(&state, 0);
    assert!(
        why.is_some_and(|why| why.contains("one sitting") && why.ends_with('.')),
        "{why:?}"
    );
    act(&mut state, hand(HandAction::Begin(0)));
    assert_eq!(adjusting(&state), None);
}
