//! Locking a line-up for two dates: kept for every scan of the two, either way round, over
//! Volsa's own; unlocked, forgotten, and said truthfully. Every number is made up.

use volsa_core::{FrameOfReference, Point};
use volsa_volume::Rigid;

use super::compare_fit_tests::{
    Kind, act, fitted_on_the_t1s, lined, ready, two_visits, uid, words,
};
use super::guess_tests::guesses;
use super::*;
use crate::compare::{
    BY_HAND, ByHand, CompareAction, FAIR, FINE_TUNED, FitFound, GUESS_LOCKED, HandAction, HandStep,
    LINED_UP, NOT_LINED_UP, Tuned, VOLSA_LOCKED, Who, why_not_adjust,
};
use crate::testing::{FINE_SCAN, THICK_SCAN, id, thick_scan_ready};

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

fn fit_rigid() -> Rigid {
    Rigid::from_degrees([2.0, -1.0, 3.0], [0.0; 3], [6.0, -4.0, 2.0])
}

/// The made-up Frame of Reference of visit `visit`.
fn frame(visit: u8) -> FrameOfReference {
    FrameOfReference::of(&format!("1.2.826.0.1.3680043.9.9999.4{visit}.900"))
}

/// The phase scans of two made-up visits compared, Volsa's line-up `found` on their T1s.
fn compared(found: &FitFound) -> AppState {
    let mut state = two_visits(Kind::Phase, true);
    ready(&mut state, &uid(2, Kind::Phase));
    act(&mut state, fitted_on_the_t1s(found));
    state
}

/// Lined up by hand 3 mm from Volsa's failure, and locked; the effects of the lock.
fn locked() -> (AppState, Vec<Effect>) {
    let mut state = compared(&FitFound::Failed);
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, step_by(3.0));
    let effects = act(&mut state, hand(HandAction::Lock(0)));
    (state, effects)
}

/// Shows WP-H7.
#[test]
fn locking_keeps_the_line_up_for_every_scan_of_the_two_dates_and_asks_for_it_to_be_kept() {
    let (mut state, effects) = locked();
    let placed = placement(&state).expect("locked");
    let kept = Effect::KeepLock {
        frames: (frame(1), frame(2)),
        lock: Some(ByHand {
            placement: placed,
            who: Who::Hand,
        }),
    };
    assert_eq!(effects, [kept]);
    assert_eq!(words(&state), [BY_HAND]);
    assert_eq!(state.comparing(0).expect("comparing").hand, None);
    // Any other scan of the two dates rides on the lock, asked of no one.
    act(&mut state, CompareAction::Stop(0));
    reduce(
        &mut state,
        Action::SelectSeries {
            viewport: 0,
            series: uid(1, Kind::T1),
        },
    );
    assert_eq!(ready(&mut state, &uid(2, Kind::T1)), []);
    assert_eq!(placement(&state), Some(placed));
    assert_eq!(words(&state), [BY_HAND]);
}

/// Shows WP-H7 and WP-H8.
#[test]
fn a_lock_wins_over_volsa_and_nothing_moves_it() {
    let mut state = compared(&lined(fit_rigid(), false));
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, step_by(3.0));
    act(&mut state, hand(HandAction::Lock(0)));
    let placed = placement(&state);
    assert_ne!(placed, Some(fit_rigid()));
    act(&mut state, step_by(5.0));
    assert_eq!(placement(&state), placed, "a step does nothing locked");
    act(&mut state, fitted_on_the_t1s(&lined(Rigid::NONE, false)));
    assert_eq!(
        placement(&state),
        placed,
        "a late fit leaves the lock shown"
    );
    assert_eq!(
        why_not_adjust(&state, 0),
        Some("This line-up is locked: unlock it to adjust it.")
    );
    act(&mut state, hand(HandAction::Begin(0)));
    assert_eq!(state.comparing(0).expect("comparing").hand, None);
}

/// Shows WP-H12.
#[test]
fn who_is_said_as_it_was_locked() {
    let mut state = compared(&FitFound::Guessed(guesses(2)));
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, hand(HandAction::Lock(0)));
    assert_eq!(words(&state), [GUESS_LOCKED]);

    let mut state = compared(&lined(fit_rigid(), false));
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, hand(HandAction::Lock(0)));
    assert_eq!(words(&state), [VOLSA_LOCKED]);

    let mut state = compared(&lined(fit_rigid(), false));
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, step_by(3.0));
    act(&mut state, hand(HandAction::Undo(0)));
    act(&mut state, hand(HandAction::Lock(0)));
    assert_eq!(words(&state), [VOLSA_LOCKED], "back where it began");

    let mut state = compared(&FitFound::Failed);
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, hand(HandAction::FineTune(0)));
    let found = Tuned::Confirmed {
        rigid: fit_rigid(),
        fair: true,
    };
    act(
        &mut state,
        hand(HandAction::Tuned {
            of: uid(1, Kind::Phase),
            with: uid(2, Kind::Phase),
            from: Rigid::NONE,
            found,
        }),
    );
    act(&mut state, hand(HandAction::Lock(0)));
    assert_eq!(words(&state), [FINE_TUNED, FAIR]);
}

/// Shows WP-H7.
#[test]
fn the_switch_shows_a_locked_pair_as_scanned_and_back() {
    let (mut state, _) = locked();
    let placed = placement(&state);
    assert_eq!(act(&mut state, CompareAction::ToggleFit(0)), []);
    assert_eq!(words(&state), [NOT_LINED_UP]);
    let lined_up = state.comparing(0).expect("comparing").lined_up();
    assert_eq!(lined_up, volsa_core::Affine::identity());
    assert_eq!(act(&mut state, CompareAction::ToggleFit(0)), []);
    assert_eq!(words(&state), [BY_HAND]);
    assert_eq!(placement(&state), placed);
}

/// Shows WP-H7.
#[test]
fn unlock_adjusts_from_the_lock_and_cancel_leaves_it_locked_as_it_was() {
    let (mut state, _) = locked();
    let placed = placement(&state);
    act(&mut state, hand(HandAction::Unlock(0)));
    let go = state.comparing(0).expect("comparing").hand.clone();
    let go = go.expect("adjusting");
    assert_eq!(
        (Some(go.placement), go.began_who),
        (placed, Some(Who::Hand))
    );
    act(&mut state, step_by(4.0));
    act(&mut state, hand(HandAction::Cancel(0)));
    assert_eq!(words(&state), [BY_HAND]);
    assert_eq!(placement(&state), placed);
}

/// Shows WP-H8.
#[test]
fn forget_gives_volsas_line_up_back_and_forgets_the_lock() {
    let mut state = compared(&lined(fit_rigid(), false));
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, step_by(3.0));
    act(&mut state, hand(HandAction::Lock(0)));
    let effects = act(&mut state, hand(HandAction::Forget(0)));
    let forgotten = Effect::KeepLock {
        frames: (frame(1), frame(2)),
        lock: None,
    };
    assert_eq!(effects, [forgotten]);
    assert_eq!(words(&state)[0], LINED_UP);
    assert_eq!(placement(&state), Some(fit_rigid()));
    assert_eq!(state.besides.locks, []);

    let (mut state, _) = locked();
    // With no fit kept for the two dates, Forget asks for one.
    state.besides.fits.clear();
    let effects = act(&mut state, hand(HandAction::Forget(0)));
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::FitSecond { .. })),
        "{effects:?}"
    );
}

/// Shows WP-H7.
#[test]
fn a_lock_holds_when_the_two_dates_are_compared_the_other_way_round() {
    let (mut state, _) = locked();
    let placed = placement(&state).expect("locked");
    act(&mut state, CompareAction::Stop(0));
    reduce(
        &mut state,
        Action::SelectSeries {
            viewport: 0,
            series: uid(2, Kind::T1),
        },
    );
    assert_eq!(ready(&mut state, &uid(1, Kind::T1)), [], "no fit asked");
    let back = placement(&state).expect("locked");
    let p = Point::new(30.0, -20.0, 45.0);
    let there = placed.first_to_second().apply(p);
    let home = back.first_to_second().apply(there);
    let apart = (home.x - p.x).hypot(home.y - p.y).hypot(home.z - p.z);
    assert!(apart < 1e-9, "{apart}");
}

/// Shows WP-H9.
#[test]
fn dates_with_no_frame_of_reference_are_locked_while_the_export_is_open_only() {
    let mut state = thick_scan_ready();
    let (of, with) = (id(THICK_SCAN), id(FINE_SCAN));
    let start = CompareAction::Start {
        viewport: 0,
        with: with.clone(),
    };
    act(&mut state, start);
    let series = with.clone();
    act(&mut state, CompareAction::Ready { series, halved: 0 });
    let found = FitFound::Failed;
    act(&mut state, CompareAction::Fitted { of, with, found });
    act(&mut state, hand(HandAction::Begin(0)));
    act(&mut state, step_by(2.0));
    let effects = act(&mut state, hand(HandAction::Lock(0)));
    assert_eq!(effects, [], "nothing to keep it under");
    assert_eq!(words(&state), [BY_HAND]);
    assert_eq!(state.besides.locks.len(), 1);
    reduce(&mut state, Action::OpenPath("made-up".into()));
    assert_eq!(state.besides.locks, []);
}

fn read_from_this_computer(state: &mut AppState, by_hand: ByHand) -> Vec<Effect> {
    let loaded = crate::places::PlacesAction::Loaded {
        opened: state.opened,
        places: Vec::new(),
        first: None,
        locks: vec![((frame(1), frame(2)), by_hand)],
    };
    reduce(state, Action::Places(loaded))
}

/// Shows WP-H9.
#[test]
fn a_lock_read_from_this_computer_shows_the_two_dates_locked_as_they_were() {
    let mut state = two_visits(Kind::Phase, true);
    ready(&mut state, &uid(2, Kind::Phase));
    let by_hand = ByHand {
        placement: fit_rigid(),
        who: Who::FineTuned { fair: false },
    };
    let effects = read_from_this_computer(&mut state, by_hand);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::FitSecond { .. })),
        "{effects:?}"
    );
    assert_eq!(words(&state), [FINE_TUNED]);
    assert_eq!(placement(&state), Some(fit_rigid()));
    // And again, from scratch, for scans of the two dates compared later.
    act(&mut state, CompareAction::Stop(0));
    assert_eq!(ready(&mut state, &uid(2, Kind::Phase)), [], "no fit asked");
    assert_eq!(placement(&state), Some(fit_rigid()));
}

/// Shows WP-H9.
#[test]
fn a_lock_made_in_this_run_is_not_replaced_by_what_the_file_held() {
    let (mut state, _) = locked();
    let placed = placement(&state);
    let by_hand = ByHand {
        placement: fit_rigid(),
        who: Who::Volsa,
    };
    read_from_this_computer(&mut state, by_hand);
    assert_eq!(placement(&state), placed);
    assert_eq!(words(&state), [BY_HAND]);
    assert_eq!(state.besides.locks.len(), 1);
}
