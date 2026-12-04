//! The guesses a fit hands back: up to three, best first, far apart, none where there is
//! nothing to offer.

use super::super::cases::{flat, turned};
use super::super::{FitOutcome, Unfit, fit, fit_guessing};
use super::*;

const APART: f64 = 3.0;

/// Shows WP-H1.
#[test]
fn places_within_16_mm_of_a_better_one_are_left_out() {
    let ranked = [
        [0.0; 6],
        [10.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [20.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 30.0, 0.0],
    ];
    assert_eq!(far_apart(&ranked), vec![ranked[0], ranked[2], ranked[3]]);
}

/// Shows WP-H1.
#[test]
fn a_used_fit_keeps_its_guesses_the_one_used_first() {
    let case = turned(APART);
    let done = fit_guessing(&case.first, &case.second, None, &|| false, &mut |_| {});
    let FitOutcome::Fitted(used) = done.outcome else {
        panic!("{:?}", done.outcome)
    };
    assert!((1..=MOST_GUESSES).contains(&done.guesses.len()));
    assert_eq!(done.guesses.get(0).map(|g| g.rigid), Some(used.rigid));
    let likenesses: Vec<f64> = done.guesses.iter().skip(1).map(|g| g.likeness).collect();
    assert!(
        likenesses.windows(2).all(|w| w[0] >= w[1]),
        "best first: {likenesses:?}"
    );
    assert!(
        done.guesses
            .iter()
            .all(|g| (0.0..=1.0).contains(&g.likeness))
    );
}

/// Shows WP-H1.
#[test]
fn a_refused_fit_keeps_its_guesses_and_nothing_to_offer_has_none() {
    let case = flat(APART);
    let done = fit_guessing(&case.first, &case.second, None, &|| false, &mut |_| {});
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
    assert!(
        !done.guesses.is_empty(),
        "a refusal that is not for want of overlap keeps them"
    );
    let coarse = turned(8.0);
    let none = fit_guessing(&case.first, &coarse.second, None, &|| false, &mut |_| {});
    assert!(matches!(
        none.outcome,
        FitOutcome::Failed {
            why: Unfit::TooCoarse,
            ..
        }
    ));
    assert_eq!(none.guesses, Guesses::NONE);
}

/// Shows WP-H1.
#[test]
fn fit_is_the_outcome_of_fit_guessing() {
    let case = turned(APART);
    let one = fit(&case.first, &case.second, None, &|| false, &mut |_| {});
    let other = fit_guessing(&case.first, &case.second, None, &|| false, &mut |_| {});
    assert_eq!(one, other.outcome);
}
