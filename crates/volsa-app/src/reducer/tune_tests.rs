//! Volsa fine-tuning a line-up by hand: asked of a worker from the person's placement on the
//! dates' anatomical pairs, its answer taken only by the go that asked, and said truthfully.
//! Every number is made up.

use volsa_volume::Rigid;

use super::compare_fit_tests::{Kind, act, fitted_on_the_t1s, ready, two_visits, uid, words};
use super::*;
use crate::compare::{
    ADJUSTING, CompareAction, ELSEWHERE, FAIR, FINE_TUNE_NEEDS, FINE_TUNED, FINE_TUNING, FitFound,
    HandAction, HandStep, NOT_CONFIRMED, TUNING_NOW, Tuned, stepped, why_not_tune,
    why_not_while_adjusting,
};

fn hand(action: HandAction) -> CompareAction {
    CompareAction::Hand(action)
}

fn step_by(x: f64) -> CompareAction {
    hand(HandAction::Step {
        viewport: 0,
        step: HandStep::Move { mm: [x, 0.0, 0.0] },
        starts: true,
    })
}

fn placement(state: &AppState) -> Option<Rigid> {
    state.comparing(0).expect("comparing").placement()
}

fn found_by_volsa() -> Rigid {
    Rigid::from_degrees([1.0, 0.0, -2.0], [0.0; 3], [4.0, 1.0, -3.0])
}

/// What a worker says when it has fine-tuned on the two visits' anatomical scans.
/// The person's placement in [`adjusting_the_phase_scans`]: 3 mm from the two as scanned.
fn person() -> Rigid {
    stepped(
        &Rigid::NONE,
        &HandStep::Move {
            mm: [3.0, 0.0, 0.0],
        },
    )
}

fn tuned_on_the_t1s(found: Tuned) -> CompareAction {
    tuned_from(person(), found)
}

/// What a worker says when it has fine-tuned from `from` on the two visits' anatomical scans.
fn tuned_from(from: Rigid, found: Tuned) -> CompareAction {
    hand(HandAction::Tuned {
        of: uid(1, Kind::T1),
        with: uid(2, Kind::T1),
        from,
        found,
    })
}

/// The phase scans of two made-up visits compared, Volsa having found nothing to use, and the
/// person lining them up by hand, moved 3 mm.
fn adjusting_the_phase_scans() -> AppState {
    let mut state = two_visits(Kind::Phase, true);
    ready(&mut state, &uid(2, Kind::Phase));
    act(&mut state, fitted_on_the_t1s(&FitFound::Failed));
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, step_by(3.0));
    state
}

#[test]
fn fine_tune_asks_a_worker_from_the_persons_placement_on_the_anatomical_pairs() {
    let mut state = adjusting_the_phase_scans();
    let asked = act(&mut state, hand(HandAction::FineTune(0)));
    let pairs = vec![(uid(1, Kind::T1), uid(2, Kind::T1))];
    let start = placement(&state).expect("placed");
    assert_eq!(asked, [Effect::FineTuneSecond { pairs, start }]);
    assert_eq!(words(&state), [ADJUSTING, FINE_TUNING]);
}

#[test]
fn a_confirmed_fine_tune_moves_the_scan_and_says_so_and_a_refused_one_leaves_it() {
    let mut state = adjusting_the_phase_scans();
    let person = placement(&state);
    act(&mut state, hand(HandAction::FineTune(0)));
    let confirmed = Tuned::Confirmed {
        rigid: found_by_volsa(),
        fair: true,
    };
    act(&mut state, tuned_on_the_t1s(confirmed));
    assert_eq!(placement(&state), Some(found_by_volsa()));
    assert_eq!(words(&state), [ADJUSTING, FINE_TUNED, ELSEWHERE, FAIR]);
    act(&mut state, hand(HandAction::Undo(0)));
    assert_eq!(placement(&state), person, "the person's placement back");
    assert_eq!(words(&state), [ADJUSTING]);

    act(&mut state, hand(HandAction::FineTune(0)));
    act(&mut state, tuned_on_the_t1s(Tuned::Refused));
    assert_eq!(placement(&state), person);
    assert_eq!(words(&state), [ADJUSTING, NOT_CONFIRMED]);
    act(&mut state, step_by(1.0));
    assert_eq!(words(&state), [ADJUSTING]);
}

#[test]
fn while_fine_tuning_nothing_is_stepped_undone_or_tuned_again() {
    let mut state = adjusting_the_phase_scans();
    act(&mut state, hand(HandAction::FineTune(0)));
    let before = state.clone();
    assert_eq!(act(&mut state, step_by(2.0)), []);
    assert_eq!(act(&mut state, hand(HandAction::Undo(0))), []);
    assert_eq!(act(&mut state, hand(HandAction::FineTune(0))), []);
    assert_eq!(state, before);
    assert_eq!(why_not_while_adjusting(&state, 0), Some(TUNING_NOW));
}

#[test]
fn a_late_answer_after_cancel_or_for_other_dates_changes_nothing() {
    let confirmed = || {
        tuned_on_the_t1s(Tuned::Confirmed {
            rigid: found_by_volsa(),
            fair: false,
        })
    };
    let mut state = adjusting_the_phase_scans();
    act(&mut state, hand(HandAction::FineTune(0)));
    act(&mut state, hand(HandAction::Cancel(0)));
    let cancelled = state.clone();
    act(&mut state, confirmed());
    assert_eq!(state, cancelled);
    assert_eq!(state.comparing(0).expect("comparing").hand, None);

    let mut state = adjusting_the_phase_scans();
    act(&mut state, hand(HandAction::FineTune(0)));
    act(&mut state, CompareAction::Stop(0));
    ready(&mut state, &uid(2, Kind::Phase));
    let again = state.clone();
    act(&mut state, confirmed());
    assert_eq!(state, again, "nothing of it is taken");

    let mut state = adjusting_the_phase_scans();
    act(&mut state, hand(HandAction::FineTune(0)));
    let running = state.clone();
    // Two scans of the first visit alone: other sittings than the two compared.
    act(
        &mut state,
        hand(HandAction::Tuned {
            of: uid(1, Kind::T1),
            with: uid(1, Kind::Phase),
            from: person(),
            found: Tuned::Refused,
        }),
    );
    assert_eq!(state, running, "still fine-tuning");
}

#[test]
fn fine_tune_cannot_be_used_on_dates_with_no_anatomical_pair_and_says_why() {
    let mut state = two_visits(Kind::Phase, false);
    ready(&mut state, &uid(2, Kind::Phase));
    act(&mut state, hand(HandAction::Begin(0)));
    assert_eq!(why_not_tune(&state, 0), Some(FINE_TUNE_NEEDS));
    assert_eq!(act(&mut state, hand(HandAction::FineTune(0))), []);
    assert_eq!(words(&state), [ADJUSTING]);
}

/// Shows WP-H11.
#[test]
fn an_answer_for_a_go_cancelled_is_not_taken_by_the_next() {
    let mut state = adjusting_the_phase_scans();
    act(&mut state, hand(HandAction::FineTune(0)));
    act(&mut state, hand(HandAction::Cancel(0)));
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, step_by(5.0));
    act(&mut state, hand(HandAction::FineTune(0)));
    let running = state.clone();
    let confirmed = Tuned::Confirmed {
        rigid: found_by_volsa(),
        fair: false,
    };
    // The first go's answer, from the placement it was asked from, comes late.
    act(&mut state, tuned_from(person(), confirmed));
    assert_eq!(state, running, "taken by no go but its own");
    let now = placement(&state).expect("placed");
    act(&mut state, tuned_from(now, confirmed));
    assert_eq!(
        placement(&state),
        Some(found_by_volsa()),
        "its own answer is"
    );
}
