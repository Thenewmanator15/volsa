//! Fine-tuning a placement made by hand: from it alone, within its bounds, judged by the fit's
//! floors and by the person's placement. Every pair is made up.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::super::cases::{moved, turned, unrelated};
use super::super::verdict::verdict_near;
use super::super::{Fit, FitOutcome, Rigid, Unfit};
use super::*;

const APART: f64 = 3.0;

/// The truth moved by `by` and turned about z by `degrees`, as a person leaves it by eye.
fn off(by: [f64; 3], degrees: f64) -> Rigid {
    let truth = moved();
    let map = Rigid::from_degrees([0.0, 0.0, degrees], [0.0; 3], by)
        .first_to_second()
        .then(&truth.first_to_second());
    Rigid::from_affine(&map, truth.about).expect("a turn")
}

/// Shows WP-H10.
#[test]
fn a_rough_placement_by_hand_is_fine_tuned_to_the_truth() {
    let case = turned(APART);
    let start = off([8.0, -5.0, 0.0], 4.0);
    let outcome = fine_tune(
        &case.first,
        &case.second,
        None,
        &start,
        &|| false,
        &mut |_| {},
    );
    let FitOutcome::Fitted(fit) = outcome else {
        panic!("{outcome:?}")
    };
    let worst = moved().farthest_apart(&fit.rigid, &case.first.corners());
    assert!(worst <= 1.0, "{worst} mm");
    assert!(moved().degrees_from(&fit.rigid) <= 1.0);
}

/// Shows WP-H10.
#[test]
fn a_placement_right_already_is_confirmed_not_refused() {
    let case = turned(APART);
    let outcome = fine_tune(
        &case.first,
        &case.second,
        None,
        &moved(),
        &|| false,
        &mut |_| {},
    );
    assert!(matches!(outcome, FitOutcome::Fitted(_)), "{outcome:?}");
}

/// Shows WP-H10.
#[test]
fn fine_tuning_stays_within_its_bounds_of_the_start() {
    let case = turned(APART);
    let start = off([40.0, 0.0, 0.0], 0.0);
    let outcome = fine_tune(
        &case.first,
        &case.second,
        None,
        &start,
        &|| false,
        &mut |_| {},
    );
    let (FitOutcome::Fitted(found) | FitOutcome::Failed { found, .. }) = outcome else {
        panic!("{outcome:?}")
    };
    // The search's own point (the found fit's `about`) moves at most 15 mm from where the start
    // puts it, and each of the three turns stays within 10 degrees of the start's.
    let [x, y, z] = found.rigid.about;
    let moved_mm = start.farthest_apart(&found.rigid, &[volsa_core::Point::new(x, y, z)]);
    assert!(moved_mm <= NEAR_MOVE_MM + 1e-6, "{moved_mm} mm");
    let within = |(f, s): (&f64, &f64)| (f - s).abs() <= NEAR_TURN_DEGREES.to_radians() + 1e-9;
    assert!(found.rigid.turn.iter().zip(&start.turn).all(within));
}

/// Shows WP-H10.
#[test]
fn shapes_that_are_not_a_head_are_not_confirmed_from_any_start() {
    let case = unrelated(APART);
    let outcome = fine_tune(
        &case.first,
        &case.second,
        None,
        &Rigid::NONE,
        &|| false,
        &mut |_| {},
    );
    assert_eq!(outcome.to_use(), None, "{outcome:?}");
}

/// Shows WP-H10.
#[test]
fn a_fine_tune_is_judged_by_the_floors_the_bounds_and_the_persons_placement() {
    let found = |after, covered, standout| Fit {
        rigid: Rigid::NONE,
        before: 0.3,
        after,
        covered,
        standout,
    };
    let good = found(0.30, 0.8, 0.3);
    assert_eq!(
        verdict_near(good, 0.25, true),
        FitOutcome::Fitted(good),
        "no gain over the scans as scanned is asked"
    );
    let why = |outcome| match outcome {
        FitOutcome::Failed { why, .. } => Some(why),
        _ => None,
    };
    let little = found(0.30, 0.05, 0.3);
    assert_eq!(
        why(verdict_near(little, 0.2, true)),
        Some(Unfit::LittleOverlap)
    );
    let unlike = found(0.05, 0.8, 0.3);
    assert_eq!(why(verdict_near(unlike, 0.0, true)), Some(Unfit::Unlike));
    let flat = found(0.30, 0.8, 0.05);
    assert_eq!(why(verdict_near(flat, 0.2, true)), Some(Unfit::NoPeak));
    assert_eq!(
        why(verdict_near(good, 0.2, false)),
        Some(Unfit::FarFromStart)
    );
    assert_eq!(
        why(verdict_near(good, 0.31, true)),
        Some(Unfit::NotBetter),
        "less alike than the person's placement"
    );
}

/// Shows WP-H10.
#[test]
fn a_fine_tune_given_up_does_no_more_work_than_it_takes_to_hear_it() {
    // As `a_fit_given_up_does_no_more_work_than_it_takes_to_hear_it` in the fit's tests.
    let case = turned(APART);
    let start = off([8.0, -5.0, 0.0], 4.0);
    let asked = AtomicUsize::new(0);
    let counting = || {
        asked.fetch_add(1, Ordering::SeqCst);
        false
    };
    fine_tune(
        &case.first,
        &case.second,
        None,
        &start,
        &counting,
        &mut |_| {},
    );
    let whole = asked.load(Ordering::SeqCst);
    for told_at in [1, whole / 10, whole / 2, whole * 9 / 10] {
        let asked = AtomicUsize::new(0);
        let give_up = || asked.fetch_add(1, Ordering::SeqCst) >= told_at;
        let outcome = fine_tune(
            &case.first,
            &case.second,
            None,
            &start,
            &give_up,
            &mut |_| {},
        );
        let after = asked.load(Ordering::SeqCst) - told_at;
        assert_eq!(outcome, FitOutcome::GivenUp, "told at {told_at} of {whole}");
        assert!(
            after <= 64,
            "asked {after} more times after being told at {told_at} of {whole}"
        );
    }
}

/// Shows WP-H10.
#[test]
#[ignore = "a measurement at full size: run in a release build with --nocapture"]
fn measure_fine_tuning_at_full_size() {
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};
    let case = turned(1.0);
    let start = off([8.0, -5.0, 0.0], 4.0);
    let began = Instant::now();
    let outcome = fine_tune(
        &case.first,
        &case.second,
        None,
        &start,
        &|| false,
        &mut |_| {},
    );
    let seconds = began.elapsed().as_secs_f64();
    let worst = outcome
        .to_use()
        .map(|rigid| moved().farthest_apart(&rigid, &case.first.corners()));
    println!("fine-tuned in {seconds:.2} s: {outcome:?}, worst corner {worst:?} mm");
    let half = Duration::from_secs_f64(seconds / 2.0);
    let stop = AtomicBool::new(false);
    let late = std::thread::scope(|scope| {
        let asked = scope.spawn(|| {
            std::thread::sleep(half);
            stop.store(true, Ordering::SeqCst);
            Instant::now()
        });
        let give_up = || stop.load(Ordering::SeqCst);
        let outcome = fine_tune(
            &case.first,
            &case.second,
            None,
            &start,
            &give_up,
            &mut |_| {},
        );
        let ended = Instant::now();
        assert_eq!(outcome, FitOutcome::GivenUp);
        ended.saturating_duration_since(asked.join().expect("the clock"))
    });
    println!("told to give up half way: ended {late:?} later");
    assert!(worst.is_some_and(|mm| mm <= 1.0));
    assert!(late < Duration::from_millis(50), "{late:?}");
}
