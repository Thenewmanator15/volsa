//! The verdict on pairs as unclean as real ones: the thresholds are set on these.

use super::cases::run;
use super::unclean::pairs;
use super::verdict::verdict;
use super::{Fit, FitOutcome, Rigid};

/// Shows WP-F15.
#[test]
#[ignore = "a measurement at full size: run in a release build with --nocapture"]
fn measure_the_unclean_pairs() {
    table(1.0);
}

/// Fit every unclean pair at `apart` millimetres a voxel and print a row for each.
fn table(apart: f64) -> Vec<(String, FitOutcome, Option<f64>)> {
    println!("| pair | outcome | worst corner mm | before | after | after / before | standout |");
    let mut rows = Vec::new();
    for case in pairs(apart) {
        let done = run(&case);
        let fit = match done.outcome {
            FitOutcome::Fitted(fit) | FitOutcome::AsScanned(fit) => Some(fit),
            FitOutcome::Failed { found, .. } => Some(found),
            FitOutcome::GivenUp => None,
        };
        let word = match done.outcome {
            FitOutcome::Failed { why, .. } => format!("failed: {why:?}"),
            other => format!("used, {:?}", other.confidence()),
        };
        if let Some(fit) = fit {
            println!(
                "| {} | {word} | {} | {:.3} | {:.3} | {:.1} | {:.3} |",
                case.name,
                done.worst_mm
                    .map_or("-".to_owned(), |mm| format!("{mm:.2}")),
                fit.before,
                fit.after,
                fit.gain_ratio(),
                fit.standout,
            );
        }
        rows.push((case.name.to_owned(), done.outcome, done.worst_mm));
    }
    rows
}

/// Shows WP-F15.
#[test]
fn unclean_pairs_are_used_when_right_and_refused_when_unrelated() {
    for (name, outcome, worst) in table(3.0) {
        let used = outcome.to_use().is_some();
        if name.contains("unrelated") {
            assert!(!used, "{name}: {outcome:?}");
        } else {
            assert!(used, "{name}: {outcome:?}");
            assert!(worst.is_some_and(|mm| mm <= 2.0), "{name}: {worst:?} mm");
        }
    }
}

/// The likeness before and after, the standout, and whether the fit is to be used: made-up
/// fits near the thresholds, where right and wrong fits on scans of real heads were found to
/// lie close together. Every number is made up; no figure from any real scan is here.
const NEAR_THE_THRESHOLDS: [(f64, f64, f64, bool); 14] = [
    (0.04, 0.15, 0.36, true),
    (0.02, 0.11, 0.42, true),
    (0.05, 0.13, 0.29, true),
    (0.03, 0.10, 0.33, true),
    (0.06, 0.12, 0.17, true),
    (0.03, 0.09, 0.25, true),
    (0.04, 0.14, 0.21, true),
    (0.01, 0.02, 0.08, false),
    (0.03, 0.06, 0.07, false),
    (0.02, 0.07, 0.10, false),
    (0.01, 0.03, 0.12, false),
    (0.01, 0.01, 0.13, false),
    (0.02, 0.05, 0.09, false),
    (0.01, 0.04, 0.11, false),
];

/// Shows WP-F15.
#[test]
fn fits_near_the_thresholds_are_judged_right_or_wrong() {
    for (before, after, standout, right) in NEAR_THE_THRESHOLDS {
        let found = Fit {
            rigid: Rigid::from_degrees([3.0, -2.0, 1.5], [0.0; 3], [6.0, 4.0, -5.0]),
            before,
            after,
            covered: 0.8,
            standout,
        };
        // Moved far: none of them is lined up already.
        let outcome = verdict(found, 20.0, false);
        assert_eq!(
            outcome.to_use().is_some(),
            right,
            "{before} -> {after}, standing out by {standout}: {outcome:?}"
        );
        if right {
            assert_ne!(
                outcome.confidence(),
                super::Confidence::Sure,
                "Sure is kept rare"
            );
        }
    }
}
