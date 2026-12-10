//! Two anatomical scans shown, of two dates lined up on another pair of their scans: the
//! dates' fit is shown at once, and fine-tuned on the two shown by a worker, which swaps in what
//! it finds once it is confirmed. A person moves between the scans of one visit, so the dates'
//! fit can be a few millimetres off for scans other than those it was found on.

use volsa_volume::Rigid;

use super::compare_fit_tests::{
    Kind, act, fitted_on_the_t1s, lined, lined_up, moved, ready, uid, visits_of, words,
};
use super::*;
use crate::compare::{
    ALREADY, CompareAction, ELSEWHERE, FitFound, HandAction, LINED_UP, Lining, Tuned,
};

/// Where the fine-tune lands: a little from the dates' fit, as a head that moved between the
/// two scans of a visit would.
fn tuned() -> Rigid {
    Rigid::from_degrees([1.0, 0.0, -0.5], [0.0; 3], [2.5, -2.0, 1.5])
}

/// Two made-up visits of a T1, a T2 and a phase scan, the first visit's scan of `shown`
/// compared with the second's of `with`, ready, and the dates lined up on their T1s; what
/// that asked of the workers.
fn lined_on_the_t1s(shown: Kind, with: Kind) -> (AppState, Vec<Effect>) {
    let mut state = visits_of(&[Kind::Phase, Kind::T1, Kind::T2], shown);
    ready(&mut state, &uid(2, with));
    let asked = act(&mut state, fitted_on_the_t1s(&lined(moved(), false)));
    (state, asked)
}

/// What a worker says once it has fine-tuned the two T2s from the dates' fit.
fn t2s_tuned(found: Tuned) -> CompareAction {
    CompareAction::PairTuned {
        of: uid(1, Kind::T2),
        with: uid(2, Kind::T2),
        from: moved(),
        found,
    }
}

/// Shows WP-21.
#[test]
fn two_anatomical_scans_shown_are_fine_tuned_from_the_dates_fit_and_swapped_in_when_confirmed() {
    let (mut state, asked) = lined_on_the_t1s(Kind::T2, Kind::T2);
    let wanted = Effect::TunePair {
        of: uid(1, Kind::T2),
        with: uid(2, Kind::T2),
        start: moved(),
    };
    assert_eq!(
        asked,
        [wanted],
        "fine-tuned on the two shown, from the dates' fit"
    );
    // Shown at once with the dates' fit, saying nothing new while it is fine-tuned.
    assert_eq!(words(&state), [LINED_UP, ELSEWHERE]);
    assert_eq!(lined_up(&state), moved().first_to_second());
    let confirmed = Tuned::Confirmed {
        rigid: tuned(),
        fair: true,
    };
    assert_eq!(act(&mut state, t2s_tuned(confirmed)), []);
    let lining = state.comparing(0).expect("comparing").lining;
    let Lining::Fitted(lined) = lining else {
        panic!("{lining:?}");
    };
    assert!(lined.fair && !lined.elsewhere, "{lined:?}");
    assert_eq!(lined_up(&state), tuned().first_to_second());
    // Kept while the export is open: compared again, the two are fine-tuned at once.
    act(&mut state, CompareAction::Stop(0));
    assert_eq!(ready(&mut state, &uid(2, Kind::T2)), []);
    assert_eq!(lined_up(&state), tuned().first_to_second());
    // Any other scan of the two dates still rides on the dates' fit.
    act(&mut state, CompareAction::Stop(0));
    assert_eq!(ready(&mut state, &uid(2, Kind::Phase)), []);
    assert_eq!(lined_up(&state), moved().first_to_second());
}

/// Shows WP-21.
#[test]
fn a_refused_fine_tune_keeps_the_dates_fit_says_nothing_new_and_is_not_asked_again() {
    let (mut state, _) = lined_on_the_t1s(Kind::T2, Kind::T2);
    assert_eq!(act(&mut state, t2s_tuned(Tuned::Refused)), []);
    assert_eq!(words(&state), [LINED_UP, ELSEWHERE]);
    assert_eq!(lined_up(&state), moved().first_to_second());
    act(&mut state, CompareAction::Stop(0));
    assert_eq!(ready(&mut state, &uid(2, Kind::T2)), [], "not asked again");
    assert_eq!(lined_up(&state), moved().first_to_second());
}

/// Shows WP-21.
#[test]
fn only_two_anatomical_scans_other_than_the_pair_fitted_are_fine_tuned() {
    // The pair the dates were lined up on, a phase scan, and a T1 against a T2.
    for (shown, with, asks) in [
        (Kind::T1, Kind::T1, false),
        (Kind::T2, Kind::Phase, false),
        (Kind::Phase, Kind::T2, false),
        (Kind::T1, Kind::T2, true),
    ] {
        let (_, asked) = lined_on_the_t1s(shown, with);
        let tunes = matches!(asked[..], [Effect::TunePair { .. }]);
        assert_eq!(tunes, asks, "{asked:?}");
    }
    // Nothing is fine-tuned from a fit that could not be used, nor from a guess.
    for found in [
        FitFound::Failed,
        FitFound::Guessed(volsa_volume::Guesses::of([volsa_volume::Guess {
            rigid: moved(),
            likeness: 0.2,
        }])),
    ] {
        let mut state = visits_of(&[Kind::T1, Kind::T2], Kind::T2);
        ready(&mut state, &uid(2, Kind::T2));
        assert_eq!(act(&mut state, fitted_on_the_t1s(&found)), [], "{found:?}");
    }
}

/// Shows WP-21.
#[test]
fn a_fine_tune_from_another_fit_than_the_dates_changes_nothing_shown() {
    let (mut state, _) = lined_on_the_t1s(Kind::T2, Kind::T2);
    let late = CompareAction::PairTuned {
        of: uid(1, Kind::T2),
        with: uid(2, Kind::T2),
        from: tuned(),
        found: Tuned::Confirmed {
            rigid: Rigid::NONE,
            fair: false,
        },
    };
    act(&mut state, late);
    assert_eq!(lined_up(&state), moved().first_to_second());
    assert_eq!(words(&state), [LINED_UP, ELSEWHERE]);
}

/// Shows WP-21 and WP-H7.
#[test]
fn a_lock_wins_over_a_fine_tune_of_the_pair_shown() {
    let (mut state, _) = lined_on_the_t1s(Kind::T2, Kind::T2);
    act(&mut state, CompareAction::Hand(HandAction::Begin(0)));
    act(&mut state, CompareAction::Hand(HandAction::Lock(0)));
    let locked = lined_up(&state);
    let confirmed = Tuned::Confirmed {
        rigid: tuned(),
        fair: false,
    };
    act(&mut state, t2s_tuned(confirmed));
    assert_eq!(lined_up(&state), locked, "the lock is kept");
    assert!(
        matches!(
            state.comparing(0).expect("comparing").lining,
            Lining::ByHand(_)
        ),
        "still locked"
    );
}

/// Shows WP-21.
#[test]
fn two_dates_found_lined_up_already_are_fine_tuned_on_the_two_shown_from_as_scanned() {
    let mut state = visits_of(&[Kind::T1, Kind::T2], Kind::T2);
    ready(&mut state, &uid(2, Kind::T2));
    let asked = act(&mut state, fitted_on_the_t1s(&FitFound::Already));
    let wanted = Effect::TunePair {
        of: uid(1, Kind::T2),
        with: uid(2, Kind::T2),
        start: Rigid::NONE,
    };
    assert_eq!(asked, [wanted]);
    assert_eq!(words(&state), [ALREADY]);
    let from_as_scanned = |found| CompareAction::PairTuned {
        of: uid(1, Kind::T2),
        with: uid(2, Kind::T2),
        from: Rigid::NONE,
        found,
    };
    let confirmed = Tuned::Confirmed {
        rigid: tuned(),
        fair: false,
    };
    act(&mut state, from_as_scanned(confirmed));
    assert_eq!(words(&state), [LINED_UP]);
    assert_eq!(lined_up(&state), tuned().first_to_second());
}

/// Shows WP-21.
#[test]
fn a_fine_tune_given_up_when_the_comparison_stopped_is_asked_again_next_time() {
    let (mut state, _) = lined_on_the_t1s(Kind::T2, Kind::T2);
    // The worker gives up and says nothing.
    act(&mut state, CompareAction::Stop(0));
    let again = ready(&mut state, &uid(2, Kind::T2));
    assert!(matches!(again[..], [Effect::TunePair { .. }]), "{again:?}");
}

/// Shows WP-21 and WP-H7.
#[test]
fn two_dates_locked_already_are_not_fine_tuned_on_the_two_shown() {
    let (mut state, _) = lined_on_the_t1s(Kind::T2, Kind::T1);
    act(&mut state, CompareAction::Hand(HandAction::Begin(0)));
    act(&mut state, CompareAction::Hand(HandAction::Lock(0)));
    act(&mut state, CompareAction::Stop(0));
    let asked = ready(&mut state, &uid(2, Kind::T2));
    assert!(
        !asked
            .iter()
            .any(|effect| matches!(effect, Effect::TunePair { .. })),
        "{asked:?}"
    );
    let lining = state.comparing(0).expect("comparing").lining;
    assert!(matches!(lining, Lining::ByHand(_)), "{lining:?}");
}

/// Shows WP-H11 and WP-21.
#[test]
fn a_fine_tune_by_hand_of_two_anatomical_scans_searches_on_them_first() {
    let (mut state, _) = lined_on_the_t1s(Kind::T2, Kind::T2);
    act(&mut state, CompareAction::Hand(HandAction::Begin(0)));
    let asked = act(&mut state, CompareAction::Hand(HandAction::FineTune(0)));
    let [Effect::FineTuneSecond { pairs, .. }] = &asked[..] else {
        panic!("{asked:?}");
    };
    assert_eq!(
        pairs[0],
        (uid(1, Kind::T2), uid(2, Kind::T2)),
        "the two shown"
    );
    assert!(
        pairs.contains(&(uid(1, Kind::T1), uid(2, Kind::T1))),
        "then the dates' pairs: {pairs:?}"
    );
    // A phase scan shown is fine-tuned on the dates' pairs alone.
    act(&mut state, CompareAction::Hand(HandAction::Cancel(0)));
    act(&mut state, CompareAction::Stop(0));
    ready(&mut state, &uid(2, Kind::Phase));
    act(&mut state, CompareAction::Hand(HandAction::Begin(0)));
    let asked = act(&mut state, CompareAction::Hand(HandAction::FineTune(0)));
    let [Effect::FineTuneSecond { pairs, .. }] = &asked[..] else {
        panic!("{asked:?}");
    };
    assert!(
        !pairs.contains(&(uid(1, Kind::T2), uid(2, Kind::Phase))),
        "{pairs:?}"
    );
}
