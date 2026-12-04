//! The search held to where the scans overlap and to how far it looks, and scans of one
//! sitting left as scanned, on made-up pairs at 3 mm a voxel.

use super::cases::{faint, run, turned};
use super::cases_more::{noisy_thin_slab, thin_slab, thin_slab_second};
use super::setup::Setup;
use super::*;

const APART: f64 = 3.0;

/// Shows WP-F10.
#[test]
fn the_likeness_the_search_climbs_falls_as_the_overlap_does() {
    let case = turned(APART);
    let setup = Setup::new(&case.first, &case.second, None, None, &|| false)
        .expect("made")
        .expect("no mask");
    let truth = case.truth.expect("a truth");
    let along = |up: f64| {
        let [x, y, z] = truth.shift;
        setup
            .on_finest(&[x, y, z + up, 0.0, 0.0, 0.0])
            .expect("a size")
    };
    let ((half, held_half), (sliver, held_sliver)) = (along(100.0), along(160.0));
    // The likeness itself rises as the overlap falls to a sliver: alike by chance.
    assert!(
        sliver.covered < 0.2 && half.covered > 0.3,
        "{half:?} {sliver:?}"
    );
    assert!(
        sliver.value > half.value,
        "{} then {}",
        half.value,
        sliver.value
    );
    // What the search climbs does not.
    assert!(held_sliver < held_half, "{held_half} then {held_sliver}");
    assert!(held_sliver < 0.5 * sliver.value, "{held_sliver}");
    // And at the true fit it is the likeness itself.
    let (true_fit, held) = setup.on_finest(&setup.numbers_of(&truth)).expect("a size");
    assert!(
        (held - true_fit.value).abs() < 1e-12,
        "{held} for {}",
        true_fit.value
    );
}

/// Shows WP-F10.
#[test]
fn the_search_looks_no_farther_than_its_bounds_from_every_start() {
    let case = turned(APART);
    let setup = Setup::new(&case.first, &case.second, None, None, &|| false)
        .expect("made")
        .expect("no mask");
    assert!(setup.within(&[0.0; 6]));
    assert!(setup.within(&[30.0, -20.0, 10.0, 0.0, 0.0, 0.0]));
    // A half turn about one axis, or a move of 200 mm (the scans are about 200 mm long).
    assert!(!setup.within(&[0.0, 0.0, 0.0, 400.0, 0.0, 0.0]));
    assert!(!setup.within(&[0.0, 0.0, 200.0, 0.0, 0.0, 0.0]));
}

/// The worst corner of the first scan, in millimetres, from where the window would show it.
fn shown_off(case: &cases::Case) -> f64 {
    let done = run(case);
    assert!(
        done.outcome.to_use().is_some(),
        "{}: {:?}",
        case.name,
        done.outcome
    );
    done.worst_mm.expect("a truth")
}

/// Shows WP-F3.
#[test]
fn a_thin_slab_and_a_whole_head_of_one_sitting_stay_as_scanned() {
    for case in [
        thin_slab(APART),
        thin_slab_second(APART),
        noisy_thin_slab(APART),
    ] {
        let off = shown_off(&case);
        assert!(off <= 1.0, "{}: {off} mm", case.name);
    }
    let done = run(&thin_slab(APART));
    assert!(done.outcome.already_lined_up(), "{:?}", done.outcome);
}

/// Shows WP-F2.
#[test]
fn scans_of_two_kinds_little_alike_are_lined_up() {
    let case = faint(APART);
    let off = shown_off(&case);
    assert!(off <= 1.0, "{off} mm");
}
