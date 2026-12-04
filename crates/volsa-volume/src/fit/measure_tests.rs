//! The fit measured at full size on every made-up pair, against the budgets: run with
//! `cargo test --release -p volsa-volume measure_the_fit -- --ignored --nocapture`.

use super::FitOutcome;
use super::cases::{
    Case, Run, aligned, bent_neck, faint, far_turned, flat, inverted, run, slab, thick_slices,
    turned, unrelated,
};
use super::cases_more::{
    ghosts, noisy_thin_slab, sagittal_axial, thick_axial, thin_slab, thin_slab_second,
};

/// Fit every pair at `apart` millimetres a voxel, print a row for each, and hand back the
/// runs by name.
fn table(apart: f64) -> Vec<(&'static str, Run)> {
    let makers: [&dyn Fn() -> Case; 17] = [
        &|| turned(apart),
        &|| inverted(apart),
        &|| thick_slices(apart),
        &|| slab(apart),
        &|| aligned(apart),
        &|| thin_slab(apart),
        &|| thin_slab_second(apart),
        &|| noisy_thin_slab(apart),
        &|| faint(apart),
        &|| ghosts(apart),
        &|| thick_axial(apart),
        &|| sagittal_axial(apart),
        &|| far_turned(apart),
        &|| bent_neck(apart, true),
        &|| bent_neck(apart, false),
        &|| unrelated(apart),
        &|| flat(apart),
    ];
    println!(
        "| pair | outcome | worst corner mm | smaller box mm | degrees | before | after | covered | standout | s |"
    );
    let mut runs = Vec::new();
    for make in makers {
        let case = make();
        let done = run(&case);
        let (word, fit) = match done.outcome {
            FitOutcome::Fitted(fit) => (format!("fitted, {:?}", fit.confidence()), Some(fit)),
            FitOutcome::AsScanned(fit) => {
                (format!("as scanned, {:?}", fit.confidence()), Some(fit))
            }
            FitOutcome::Failed { found, why } => (format!("failed: {why:?}"), Some(found)),
            FitOutcome::GivenUp => ("given up".to_owned(), None),
        };
        let number = |value: Option<f64>| value.map_or("-".to_owned(), |v| format!("{v:.3}"));
        println!(
            "| {} | {word} | {} | {} | {} | {} | {} | {} | {} | {:.2} |",
            case.name,
            number(done.worst_mm),
            number(done.shared_mm),
            number(done.degrees),
            number(fit.map(|f| f.before)),
            number(fit.map(|f| f.after)),
            number(fit.map(|f| f.covered)),
            number(fit.map(|f| f.standout)),
            done.seconds,
        );
        runs.push((case.name, done));
    }
    runs
}

/// Shows WP-F1 and WP-F2.
#[test]
#[ignore = "a measurement at full size: run in a release build with --nocapture"]
fn measure_the_fit_at_full_size() {
    for (name, done) in table(1.0) {
        assert!(done.seconds < 3.0, "{name}: {} s", done.seconds);
        let fitted = matches!(
            done.outcome,
            FitOutcome::Fitted(_) | FitOutcome::AsScanned(_)
        );
        match name {
            "unrelated shapes" | "one value" => assert!(!fitted, "{name}"),
            "bent neck, no mask" => {}
            _ => {
                let worst = done.worst_mm.unwrap_or(f64::INFINITY);
                // A slab 60 mm thick is held at its own corners: its tilt, set less finely than a
                // whole head's, moves the far corners of the head outside it more.
                let within = if name == "already lined up" { 0.2 } else { 1.0 };
                let worst = if name == "a slab of the second" {
                    done.shared_mm.unwrap_or(f64::INFINITY)
                } else {
                    worst
                };
                assert!(fitted && worst <= within, "{name}: {worst} mm");
                assert!(done.degrees.unwrap_or(f64::INFINITY) <= 1.0, "{name}");
            }
        }
    }
}

#[test]
#[ignore = "a measurement at the size the tests run at: run with --nocapture"]
fn measure_the_fit_at_test_size() {
    table(3.0);
}

/// Shows WP-F8.
#[test]
#[ignore = "a measurement at full size: run in a release build with --nocapture"]
fn measure_giving_up_at_full_size() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};
    let case = turned(1.0);
    let mut latest = Duration::ZERO;
    for wait in [0, 50, 150, 300, 500] {
        let stop = AtomicBool::new(false);
        let late = std::thread::scope(|scope| {
            let asked = scope.spawn(|| {
                std::thread::sleep(Duration::from_millis(wait));
                stop.store(true, Ordering::SeqCst);
                Instant::now()
            });
            let give_up = || stop.load(Ordering::SeqCst);
            let outcome = super::fit(&case.first, &case.second, None, &give_up, &mut |_| {});
            let ended = Instant::now();
            assert_eq!(outcome, FitOutcome::GivenUp, "after {wait} ms");
            ended.saturating_duration_since(asked.join().expect("the clock"))
        });
        println!("given up after {wait} ms: ended {late:?} later");
        latest = latest.max(late);
    }
    assert!(latest < Duration::from_millis(50), "{latest:?}");
}

#[test]
#[ignore = "a measurement at full size: run in a release build with --nocapture"]
fn measure_finding_the_head() {
    let case = turned(1.0);
    let copy = super::copies::reduced(&case.first, [2, 2, 2], &|| false).expect("a copy");
    let start = std::time::Instant::now();
    let head = super::head::head_of(&copy, &|| false).expect("not given up");
    let shading = super::shading::evened(&copy, head.as_ref(), &|| false).expect("not given up");
    println!(
        "head and shading on {} voxels: {:?} ({} of head)",
        copy.values().len(),
        start.elapsed(),
        head.map_or(0, |head| head.values().iter().filter(|w| **w > 0.5).count())
    );
    assert_eq!(shading.dims(), copy.dims());
}
