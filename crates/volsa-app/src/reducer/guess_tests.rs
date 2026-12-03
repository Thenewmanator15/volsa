//! Volsa's best guess: where its checks refuse its line-up, the best match it found is shown,
//! labelled, stepped through and switched off in one action. Every number is made up.

use volsa_core::Affine;
use volsa_volume::{Guess, Guesses, Rigid};

use super::compare_fit_tests::{Kind, act, fitted_on_the_t1s, ready, two_visits, uid, words};
use super::*;
use crate::compare::{COULD_NOT, CompareAction, FitFound, GUESS, NOT_LINED_UP, guess_count};

/// `count` made-up guesses, 20 mm apart along x, each less alike than the one before.
pub(super) fn guesses(count: usize) -> Guesses {
    let made_up = [(20.0, 0.2), (40.0, 0.15), (60.0, 0.1)];
    Guesses::of(made_up.into_iter().take(count).map(|(x, likeness)| Guess {
        rigid: Rigid::from_degrees([0.0; 3], [0.0; 3], [x, 0.0, 0.0]),
        likeness,
    }))
}

fn placement(state: &AppState) -> Option<Rigid> {
    state.comparing(0).expect("comparing").placement()
}

fn guessed(count: usize) -> AppState {
    let mut state = two_visits(Kind::T1, true);
    ready(&mut state, &uid(2, Kind::T1));
    act(
        &mut state,
        fitted_on_the_t1s(&FitFound::Guessed(guesses(count))),
    );
    state
}

#[test]
fn a_refused_fit_with_guesses_shows_the_best_and_next_guess_steps_through_them() {
    let mut state = guessed(3);
    assert_eq!(words(&state), [GUESS.to_owned(), guess_count(0, 3)]);
    assert_eq!(placement(&state), guesses(3).get(0).map(|g| g.rigid));
    act(&mut state, CompareAction::NextGuess(0));
    assert_eq!(words(&state)[1], "Guess 2 of 3");
    assert_eq!(placement(&state), guesses(3).get(1).map(|g| g.rigid));
    act(&mut state, CompareAction::NextGuess(0));
    act(&mut state, CompareAction::NextGuess(0));
    assert_eq!(words(&state)[1], "Guess 1 of 3", "round again");
}

#[test]
fn one_guess_says_no_count_and_the_switch_shows_it_as_scanned_in_one_action() {
    let mut state = guessed(1);
    assert_eq!(words(&state), [GUESS]);
    assert_eq!(act(&mut state, CompareAction::ToggleFit(0)), []);
    assert_eq!(words(&state), [NOT_LINED_UP]);
    let lined_up = state.comparing(0).expect("comparing").lined_up();
    assert_eq!(lined_up, Affine::identity());
    assert_eq!(
        act(&mut state, CompareAction::ToggleFit(0)),
        [],
        "a guess is not fitted again"
    );
    assert_eq!(words(&state), [GUESS]);
    let shown = guesses(1).get(0).map(|g| g.rigid.first_to_second());
    assert_eq!(
        Some(state.comparing(0).expect("comparing").lined_up()),
        shown
    );
}

#[test]
fn nothing_to_offer_still_says_it_could_not_line_the_dates_up() {
    for found in [FitFound::Failed, FitFound::Guessed(Guesses::NONE)] {
        let mut state = two_visits(Kind::T1, true);
        ready(&mut state, &uid(2, Kind::T1));
        act(&mut state, fitted_on_the_t1s(&found));
        assert_eq!(words(&state), [COULD_NOT], "{found:?}");
        assert_eq!(placement(&state), None);
    }
}

#[test]
fn next_guess_does_nothing_with_the_switch_off_or_one_guess() {
    let mut state = guessed(1);
    act(&mut state, CompareAction::NextGuess(0));
    assert_eq!(words(&state), [GUESS]);
    let mut state = guessed(3);
    act(&mut state, CompareAction::ToggleFit(0));
    act(&mut state, CompareAction::NextGuess(0));
    act(&mut state, CompareAction::ToggleFit(0));
    assert_eq!(words(&state)[1], "Guess 1 of 3");
}
