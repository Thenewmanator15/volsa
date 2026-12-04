//! The fit on made-up pairs at 3 mm a voxel, the size the tests run at: within a millimetre
//! and a degree of the truth where there is one, and not used where there is none. The heads
//! have noise, a brightness that slopes differently on each date, and cover a little more or
//! less at the top and bottom, as real scans do. The same pairs at full size are measured in
//! `measure_tests`.

use std::sync::atomic::{AtomicUsize, Ordering};

use volsa_core::{HeldVolume, Rescale, Stored, Volume};

use super::cases::{
    Case, aligned, bent_neck, far_turned, flat, inverted, run, slab, thick_slices, turned,
    unrelated,
};
use super::verdict::verdict;
use super::*;
use crate::testing::held_from;

const APART: f64 = 3.0;

/// Fit `case`, which must be fitted within `within_mm` at its worst corner and a degree.
fn fitted(case: &Case, within_mm: f64) -> Fit {
    let done = run(case);
    let FitOutcome::Fitted(fit) = done.outcome else {
        panic!("{}: {:?}", case.name, done.outcome);
    };
    let worst = done.worst_mm.expect("a truth");
    assert!(worst <= within_mm, "{}: {worst} mm", case.name);
    assert!(done.degrees.expect("a truth") <= 1.0, "{}", case.name);
    fit
}

fn never() -> bool {
    false
}

/// Shows WP-F1.
#[test]
fn a_turn_and_a_move_between_two_dates_are_found() {
    let fit = fitted(&turned(APART), 1.0);
    assert!(fit.gain() > LEAST_GAIN, "{fit:?}");
    assert!(fit.covered > 0.5, "{fit:?}");
    assert_ne!(fit.confidence(), Confidence::None);
}

/// Shows WP-F2.
#[test]
fn scans_whose_contrast_is_turned_upside_down_are_lined_up() {
    fitted(&inverted(APART), 1.0);
}

/// Shows WP-F2.
#[test]
fn thick_slices_are_lined_up_with_cubes() {
    fitted(&thick_slices(APART), 1.0);
}

/// Shows WP-F2.
#[test]
fn a_slab_is_lined_up_where_it_is() {
    // A known limit at this size, not the budget: a slab twenty voxels thick sets its tilt
    // less finely than a whole head does. Here it is 2.0 mm off at the slab's far corners
    // (0.75 degrees); at full size 0.6 mm (the measurements). This holds it there.
    let done = run(&slab(APART));
    let FitOutcome::Fitted(fit) = done.outcome else {
        panic!("{:?}", done.outcome);
    };
    assert!(fit.covered < 0.5, "a slab covers a part: {fit:?}");
    let off = done.shared_mm.expect("a truth");
    assert!(off <= 2.5, "{off} mm at the slab's corners");
    assert!(done.degrees.expect("a truth") <= 1.5);
}

/// Shows WP-F5.
#[test]
fn a_head_turned_far_is_found_from_a_turned_start() {
    fitted(&far_turned(APART), 1.0);
}

/// Shows WP-F3.
#[test]
fn scans_already_lined_up_are_said_to_be_and_left_as_scanned() {
    let done = run(&aligned(APART));
    assert!(done.outcome.already_lined_up(), "{:?}", done.outcome);
    assert_eq!(done.outcome.to_use(), Some(Rigid::NONE));
    assert_ne!(done.outcome.confidence(), Confidence::None);
}

/// Shows WP-F6.
#[test]
fn a_mask_over_the_head_leaves_out_a_neck_bent_since() {
    // With the head found in each scan and its shading evened out, the bent neck pulls the
    // fit little even without a mask (see the measurements); with one, the head alone, cut
    // 30 mm below its middle, is lined up within half a voxel.
    let masked = run(&bent_neck(APART, true));
    let with = masked.worst_mm.expect("a truth");
    assert!(matches!(masked.outcome, FitOutcome::Fitted(_)));
    assert!(with <= 1.5, "{with} mm with the mask");
}

/// Shows WP-F4.
#[test]
fn a_head_against_shapes_it_is_not_is_not_lined_up() {
    let done = run(&unrelated(APART));
    assert!(done.outcome.to_use().is_none(), "{:?}", done.outcome);
    assert_eq!(done.outcome.confidence(), Confidence::None);
}

/// Shows WP-F4.
#[test]
fn a_head_against_a_scan_of_one_value_is_not_lined_up() {
    let done = run(&flat(APART));
    assert!(
        matches!(
            done.outcome,
            FitOutcome::Failed {
                why: Unfit::Unlike,
                ..
            }
        ),
        "{:?}",
        done.outcome
    );
}

/// Shows WP-F7.
#[test]
fn the_same_pair_gives_the_same_fit_on_any_number_of_threads() {
    let case = turned(APART);
    let on = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("a pool");
        pool.install(|| fit(&case.first, &case.second, None, &never, &mut |_| {}))
    };
    let one = on(1);
    assert_eq!(one, on(7));
    assert_eq!(one, on(1), "and again");
}

/// Shows WP-F7.
#[test]
fn a_held_volume_is_fitted_as_its_values_are() {
    let case = turned(APART);
    let (first, second) = (held_from(&case.first), held_from(&case.second));
    let held = fit(&first, &second, None, &never, &mut |_| {});
    let values = fit(&case.first, &case.second, None, &never, &mut |_| {});
    assert_eq!(held, values);
}

/// Shows WP-F8.
#[test]
fn a_fit_given_up_does_no_more_work_than_it_takes_to_hear_it() {
    // How soon it ends in time is measured alone (`measure_tests`): among the other tests
    // every thread is shared many times over and the clock says more of them than of the
    // fit. Here: once told, at every stage of a fit, the fit stops at the next asking, and is
    // asked only by work that was already under way.
    let case = turned(APART);
    let asked = AtomicUsize::new(0);
    let counting = || {
        asked.fetch_add(1, Ordering::SeqCst);
        false
    };
    fit(&case.first, &case.second, None, &counting, &mut |_| {});
    let whole = asked.load(Ordering::SeqCst);
    for told_at in [1, whole / 10, whole / 2, whole * 9 / 10] {
        let asked = AtomicUsize::new(0);
        let give_up = || asked.fetch_add(1, Ordering::SeqCst) >= told_at;
        let outcome = fit(&case.first, &case.second, None, &give_up, &mut |_| {});
        let after = asked.load(Ordering::SeqCst) - told_at;
        assert_eq!(outcome, FitOutcome::GivenUp, "told at {told_at} of {whole}");
        assert!(
            after <= 64,
            "asked {after} more times after being told at {told_at} of {whole}"
        );
    }
}

#[test]
fn progress_is_told_from_the_coarsest_size_to_the_finest() {
    let case = turned(APART);
    let mut told = Vec::new();
    let outcome = fit(&case.first, &case.second, None, &never, &mut |p| {
        told.push(p);
    });
    assert!(outcome.to_use().is_some());
    let first = told.first().expect("told");
    let last = told.last().expect("told");
    assert_eq!((first.level, last.level), (1, last.levels));
    assert!(told.windows(2).all(|pair| pair[0].level <= pair[1].level));
    assert!(told.iter().all(|p| (0.0..=1.0).contains(&p.likeness)));
}

/// Shows WP-F4.
#[test]
fn a_mask_off_the_first_grid_or_counting_nothing_is_refused() {
    let case = turned(APART);
    let small = Volume::new([2, 2, 2], vec![1.0; 8], case.first.voxel_to_patient()).expect("ok");
    let empty = Volume::new(
        case.first.dims(),
        vec![0.0; case.first.values().len()],
        case.first.voxel_to_patient(),
    )
    .expect("adds up");
    for mask in [&small, &empty] {
        let outcome = fit(&case.first, &case.second, Some(mask), &never, &mut |_| {});
        assert!(
            matches!(
                outcome,
                FitOutcome::Failed {
                    why: Unfit::BadMask,
                    ..
                }
            ),
            "{outcome:?}"
        );
    }
}

/// Shows WP-F4.
#[test]
fn a_scan_too_coarse_or_not_read_whole_is_refused() {
    let case = turned(APART);
    let coarse = turned(8.0);
    let outcome = fit(&case.first, &coarse.second, None, &never, &mut |_| {});
    assert!(matches!(
        outcome,
        FitOutcome::Failed {
            why: Unfit::TooCoarse,
            ..
        }
    ));
    let unread = HeldVolume::new(
        case.second.dims(),
        case.second.voxel_to_patient(),
        Stored::Float32,
        Rescale::default(),
        1 << 16,
    )
    .expect("placed");
    let outcome = fit(&case.first, &unread, None, &never, &mut |_| {});
    assert!(matches!(
        outcome,
        FitOutcome::Failed {
            why: Unfit::Unread,
            ..
        }
    ));
}

fn found(after: f64, covered: f64, standout: f64) -> Fit {
    Fit {
        rigid: Rigid::from_degrees([2.0, 0.0, 0.0], [0.0; 3], [5.0, 0.0, 0.0]),
        before: 0.3,
        after,
        covered,
        standout,
    }
}

/// Shows WP-F4 and WP-F9.
#[test]
fn a_fit_is_used_only_when_it_is_clearly_better_alike_peaked_and_covering() {
    let good = found(0.5, 0.8, 0.3);
    assert_eq!(verdict(good, 6.0, false), FitOutcome::Fitted(good));
    assert_eq!(good.confidence(), Confidence::Sure);
    let why = |fit: Fit, moved: f64| match verdict(fit, moved, false) {
        FitOutcome::Failed { why, .. } => Some(why),
        FitOutcome::Fitted(_) | FitOutcome::AsScanned(_) | FitOutcome::GivenUp => None,
    };
    assert_eq!(why(found(0.5, 0.05, 0.3), 6.0), Some(Unfit::LittleOverlap));
    assert_eq!(why(found(0.05, 0.8, 0.3), 6.0), Some(Unfit::Unlike));
    assert_eq!(why(found(0.5, 0.8, 0.05), 6.0), Some(Unfit::NoPeak));
    assert_eq!(why(found(0.305, 0.8, 0.3), 6.0), Some(Unfit::NotBetter));
    assert_eq!(found(0.5, 0.3, 0.3).confidence(), Confidence::Fair);
}

/// Shows WP-F16.
#[test]
fn a_fit_with_a_rival_far_from_it_nearly_as_alike_is_not_used() {
    let good = found(0.5, 0.8, 0.3);
    assert!(matches!(
        verdict(good, 6.0, true),
        FitOutcome::Failed {
            why: Unfit::NoPeak,
            ..
        }
    ));
    assert!(matches!(
        verdict(good, 6.0, true).confidence(),
        Confidence::None
    ));
}

/// Shows WP-F3 and WP-F9.
#[test]
fn a_fit_that_hardly_moves_and_gains_nothing_finds_the_scans_lined_up_already() {
    let still = found(0.305, 0.9, 0.3);
    let outcome = verdict(still, 3.0, false);
    assert_eq!(
        outcome,
        FitOutcome::AsScanned(still),
        "what was found is kept for the record"
    );
    assert!(outcome.already_lined_up());
    assert_eq!(outcome.to_use(), Some(Rigid::NONE));
    assert_eq!(outcome.confidence(), Confidence::Sure);
    // Moved farther for nothing, it is not lined up already: it is a fit no better.
    assert!(matches!(
        verdict(still, 5.0, false),
        FitOutcome::Failed {
            why: Unfit::NotBetter,
            ..
        }
    ));
    // Lined up already, but not alike: a failure all the same.
    assert!(matches!(
        verdict(found(0.05, 0.9, 0.3), 0.5, false),
        FitOutcome::Failed {
            why: Unfit::Unlike,
            ..
        }
    ));
    // A small move that does gain is kept.
    let small = found(0.4, 0.9, 0.3);
    assert_eq!(verdict(small, 0.6, false), FitOutcome::Fitted(small));
}

/// Shows WP-F4 and WP-F9.
#[test]
fn a_failed_or_given_up_fit_is_never_to_be_used() {
    let failed = FitOutcome::Failed {
        found: found(0.5, 0.8, 0.3),
        why: Unfit::NoPeak,
    };
    assert_eq!(failed.to_use(), None);
    assert_eq!(failed.confidence(), Confidence::None);
    assert_eq!(FitOutcome::GivenUp.to_use(), None);
}
