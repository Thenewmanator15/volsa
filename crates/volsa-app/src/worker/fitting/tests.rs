//! The fit on the workers: on the scans kept, or on scans built for it alone, said with how
//! far it has got, and given up when the comparison stops.

use volsa_core::{Point, SeriesInfo, Volume};
use volsa_dicom::IndexedSeries;
use volsa_dicom::testkit::{SliceOptions, classic_slice};
use volsa_volume::Rigid;
use volsa_volume::testkit::{Head, centred};

use super::*;
use crate::action::Effect;
use crate::compare::{HandAction, HandStep, Tuned, stepped};
use crate::testing::{FINE_SCAN, THICK_SCAN, held_of, id};
use crate::worker::tests::{Bench, folder_of};

/// How the second made-up visit's head lies against the first's.
fn truth() -> Rigid {
    Rigid::from_degrees([3.0, -2.0, 4.0], [0.0; 3], [8.0, -6.0, 10.0])
}

/// The made-up head on a made-up day: 64 voxels of 4 mm a side, the coarsest a fit takes.
fn head(placed: Rigid, seed: u64) -> Volume {
    let head = Head {
        seed,
        noise: 10.0,
        ..Head::new(placed)
    };
    head.volume([64; 3], centred([64; 3], [4.0; 3]))
        .expect("a volume")
}

/// An index that lists `series` and says nothing else of them.
fn listing(series: &[&str]) -> Index {
    let listed = |uid: &&str| IndexedSeries {
        info: SeriesInfo {
            id: id(uid),
            ..SeriesInfo::default()
        },
        slices: Vec::new(),
    };
    Index {
        series: series.iter().map(listed).collect(),
        ..Index::default()
    }
}

/// Take the reports to the fit's end: how many said how far it had got, and what it found.
fn until_fitted(bench: &Bench) -> (usize, FitFound) {
    let mut fitting = 0;
    loop {
        match bench.next() {
            Action::Compare(CompareAction::Fitting { .. }) => fitting += 1,
            Action::Compare(CompareAction::Fitted { found, .. }) => return (fitting, found),
            // The scans built for the fit say how far they have got too.
            Action::Compare(CompareAction::Progress { .. }) => {}
            other => panic!("{other:?}"),
        }
    }
}

fn within_a_voxel(found: &FitFound) {
    let FitFound::Lined { rigid, .. } = *found else {
        panic!("the made-up pair lines up: {found:?}");
    };
    let first_to_second = rigid.first_to_second();
    let corner = Point::new(100.0, -90.0, 80.0);
    let (a, b) = (
        first_to_second.apply(corner),
        truth().first_to_second().apply(corner),
    );
    let apart = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt();
    assert!(apart < 4.0, "within a voxel of 4 mm: {apart}");
}

fn fit_asked() -> Effect {
    Effect::FitSecond {
        pairs: vec![(id(THICK_SCAN), id(FINE_SCAN))],
    }
}

/// Workers keeping the first day's head as the scan shown and the second's as the scan
/// compared.
fn keeping_a_pair() -> Bench {
    let bench = Bench::with_budget(256 << 20);
    let mut store = lock(&bench.volumes);
    store.put(id(THICK_SCAN), Arc::new(held_of(&head(Rigid::NONE, 1))));
    store.put_second(id(FINE_SCAN), Arc::new(held_of(&head(truth(), 2))), None);
    drop(store);
    bench
}

/// Shows WP-14.
#[test]
fn a_worker_lines_the_scans_kept_up_and_says_how_far_it_has_got() {
    let bench = keeping_a_pair();
    bench
        .workers
        .run(fit_asked(), Some(&listing(&[THICK_SCAN, FINE_SCAN])));
    let (fitting, found) = until_fitted(&bench);
    assert!(
        fitting > 0 && fitting <= 21,
        "said a twentieth at a time: {fitting}"
    );
    within_a_voxel(&found);
}

/// Shows WP-14 and WP-19.
#[test]
fn a_fit_is_given_up_when_the_comparison_stops_and_nothing_of_it_is_said() {
    let bench = keeping_a_pair();
    let index = listing(&[THICK_SCAN, FINE_SCAN]);
    bench.workers.run(fit_asked(), Some(&index));
    bench.workers.run(Effect::DropSecond, None);
    let said = bench.drain();
    let fitted = said
        .iter()
        .any(|said| matches!(said, Action::Compare(CompareAction::Fitted { .. })));
    assert!(!fitted, "{said:?}");
}

/// Shows WP-H11.
#[test]
fn a_worker_fine_tunes_from_the_placement_given_and_says_what_it_found() {
    let bench = keeping_a_pair();
    let start = stepped(
        &truth(),
        &HandStep::Move {
            mm: [6.0, -4.0, 0.0],
        },
    );
    let pairs = vec![(id(THICK_SCAN), id(FINE_SCAN))];
    let index = listing(&[THICK_SCAN, FINE_SCAN]);
    bench
        .workers
        .run(Effect::FineTuneSecond { pairs, start }, Some(&index));
    let found = loop {
        match bench.next() {
            Action::Compare(CompareAction::Hand(HandAction::Tuned { found, .. })) => break found,
            Action::Compare(CompareAction::Progress { .. }) => {}
            other => panic!("{other:?}"),
        }
    };
    let Tuned::Confirmed { rigid, .. } = found else {
        panic!("the made-up pair is fine-tuned: {found:?}");
    };
    within_a_voxel(&FitFound::Lined { rigid, fair: false });
}

/// Shows WP-H11.
#[test]
fn a_fine_tune_is_given_up_when_the_comparison_stops_and_nothing_of_it_is_said() {
    let bench = keeping_a_pair();
    let index = listing(&[THICK_SCAN, FINE_SCAN]);
    let start = stepped(
        &truth(),
        &HandStep::Move {
            mm: [6.0, -4.0, 0.0],
        },
    );
    let pairs = vec![(id(THICK_SCAN), id(FINE_SCAN))];
    bench
        .workers
        .run(Effect::FineTuneSecond { pairs, start }, Some(&index));
    bench.workers.run(Effect::DropSecond, None);
    let said = bench.drain();
    let tuned = said.iter().any(|said| {
        matches!(
            said,
            Action::Compare(CompareAction::Hand(HandAction::Tuned { .. }))
        )
    });
    assert!(!tuned, "{said:?}");
}

/// Shows WP-21.
#[test]
fn a_worker_fine_tunes_the_dates_fit_on_the_two_scans_shown_and_says_what_it_found() {
    let bench = keeping_a_pair();
    let index = listing(&[THICK_SCAN, FINE_SCAN]);
    // The dates' fit, found on other scans of the two dates, a few millimetres off for these.
    let start = stepped(
        &truth(),
        &HandStep::Move {
            mm: [3.0, -2.0, 2.0],
        },
    );
    let (of, with) = (id(THICK_SCAN), id(FINE_SCAN));
    let asked = Effect::TunePair {
        of: of.clone(),
        with: with.clone(),
        start,
    };
    bench.workers.run(asked.clone(), Some(&index));
    // The two scans are kept, so nothing but the answer is said.
    let (said, from, found) = match bench.next() {
        Action::Compare(CompareAction::PairTuned {
            of,
            with,
            from,
            found,
        }) => ((of, with), from, found),
        other => panic!("{other:?}"),
    };
    assert_eq!(said, (of, with));
    assert_eq!(from, start, "said with the fit it began from");
    let Tuned::Confirmed { rigid, .. } = found else {
        panic!("the made-up pair is fine-tuned: {found:?}");
    };
    within_a_voxel(&FitFound::Lined { rigid, fair: false });
    // Given up, as a fit is, when the comparison stops: nothing of it is said.
    bench.workers.run(asked, Some(&index));
    bench.workers.run(Effect::DropSecond, None);
    let said = bench.drain();
    let tuned = said
        .iter()
        .any(|said| matches!(said, Action::Compare(CompareAction::PairTuned { .. })));
    assert!(!tuned, "{said:?}");
}

/// Shows WP-21.
#[test]
fn a_fine_tune_of_scans_that_cannot_be_read_says_nothing_so_it_is_asked_again_later() {
    // Listed with no slices to build them from, and not kept.
    let bench = Bench::with_budget(256 << 20);
    let index = listing(&[THICK_SCAN, FINE_SCAN]);
    let asked = Effect::TunePair {
        of: id(THICK_SCAN),
        with: id(FINE_SCAN),
        start: truth(),
    };
    bench.workers.run(asked, Some(&index));
    let said = bench.drain();
    let tuned = said
        .iter()
        .any(|said| matches!(said, Action::Compare(CompareAction::PairTuned { .. })));
    assert!(!tuned, "not kept as refused: {said:?}");
}

/// The files of the made-up head on a made-up day, as one axial series: in another contrast
/// on the second day.
fn files(volume: &Volume, uid: &str, second_day: bool) -> Vec<(String, Vec<u8>)> {
    let origin = centred([64; 3], [4.0; 3]).origin();
    (0..64_u32)
        .map(|slice| {
            let from = slice as usize * 64 * 64;
            let stored = volume.values()[from..from + 64 * 64]
                .iter()
                .map(|value| {
                    let value = f64::from(value.max(0.0));
                    let shown = if second_day {
                        900.0 * (value / 1200.0).sqrt()
                    } else {
                        value
                    };
                    // Whole numbers from 0 to 4,095: the made-up head's values are within them.
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "held between 0 and 4,095"
                    )]
                    let stored = shown.clamp(0.0, 4095.0) as u16;
                    stored
                })
                .collect();
            let options = SliceOptions {
                series_uid: uid.to_owned(),
                instance_number: i32::try_from(slice).expect("small") + 1,
                rows: 64,
                cols: 64,
                position: Some([origin[0], origin[1], origin[2] + f64::from(slice) * 4.0]),
                pixel_spacing: Some([4.0, 4.0]),
                slice_thickness: Some(4.0),
                stored,
                ..SliceOptions::default()
            };
            (format!("{uid}/I{slice:04}.dcm"), classic_slice(&options))
        })
        .collect()
}

/// Shows WP-15.
#[test]
fn the_pairs_are_tried_in_turn_on_scans_built_for_the_fit_alone_until_one_lines_up() {
    let bench = Bench::with_budget(256 << 20);
    let first = files(&head(Rigid::NONE, 1), "1.2.3.71", false);
    let second = files(&head(truth(), 2), "1.2.3.72", true);
    // Two series of noise alone, as a phase scan of each date might look.
    let noise = |seed: u64| {
        let values = (0..64 * 64 * 64_u64)
            .map(|at| ((at.wrapping_add(seed) * 2_654_435_761) % 1_000) as f32)
            .collect();
        Volume::new([64; 3], values, centred([64; 3], [4.0; 3])).expect("a volume")
    };
    let (one, other) = (
        files(&noise(1), "1.2.3.73", false),
        files(&noise(9), "1.2.3.74", false),
    );
    let folder = folder_of(&[first, second, one, other].concat());
    let index = bench.index(folder.path()).expect("indexes");
    let pairs = Effect::FitSecond {
        pairs: vec![
            (id("1.2.3.73"), id("1.2.3.74")),
            (id("1.2.3.71"), id("1.2.3.72")),
        ],
    };
    bench.workers.run(pairs, Some(&index));
    let (of, found) = loop {
        match bench.next() {
            Action::Compare(CompareAction::Fitted { of, found, .. }) => break (of, found),
            Action::Compare(_) => {}
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(
        of,
        id("1.2.3.71"),
        "the noise could not be lined up; the heads were"
    );
    within_a_voxel(&found);
    let built = lock(&bench.volumes).get(&id("1.2.3.71"));
    assert!(built.is_none(), "built for the fit alone");
}

/// The fit of the made-up pair `write_phantom pair` writes, at its full size (256 x 256 x 200
/// voxels of 1 mm), through the workers as the window asks for it: how long it takes and how
/// far from the truth it lands. For the measurements:
///
/// ```text
/// cargo test --release -p volsa-app --lib measure_the_pair -- --ignored --nocapture
/// ```
///
/// Shows WP-14.
#[test]
#[ignore = "a measurement at full size, for the record"]
fn measure_the_pair() {
    let dims = [256, 256, 200];
    let grid = centred(dims, [1.0; 3]);
    let truth = Rigid::from_degrees([4.0, -3.0, 5.0], [0.0; 3], [12.0, -8.0, 15.0]);
    let day = |head: Head, root: bool| {
        let volume = head.volume(dims, grid).expect("a volume");
        let values = volume.values().iter().map(|value| {
            let value = value.max(0.0);
            if root {
                900.0 * (value / 1200.0).sqrt()
            } else {
                value
            }
        });
        let values = values.collect();
        Arc::new(held_of(&Volume::new(dims, values, grid).expect("a volume")))
    };
    let older = Head {
        noise: 20.0,
        seed: 1,
        ..Head::new(Rigid::NONE)
    };
    let newer = Head {
        bead: true,
        noise: 20.0,
        seed: 2,
        ..Head::new(truth)
    };
    let bench = Bench::with_budget(2 << 30);
    let mut store = lock(&bench.volumes);
    // As the window compares them: the newer scan shown, the older compared.
    store.put(id(THICK_SCAN), day(newer, true));
    store.put_second(id(FINE_SCAN), day(older, false), None);
    drop(store);
    let began = std::time::Instant::now();
    bench
        .workers
        .run(fit_asked(), Some(&listing(&[THICK_SCAN, FINE_SCAN])));
    let (_, found) = until_fitted(&bench);
    let took = began.elapsed();
    let FitFound::Lined { rigid, fair } = found else {
        panic!("{found:?}");
    };
    let first_to_second = rigid.first_to_second();
    let wanted = truth.second_to_first();
    let corners = [-1.0, 1.0].iter().flat_map(|x| {
        [-1.0, 1.0]
            .iter()
            .flat_map(move |y| [-1.0, 1.0].map(move |z| Point::new(x * 127.5, y * 127.5, z * 99.5)))
    });
    let worst = corners
        .map(|corner| {
            let (a, b) = (first_to_second.apply(corner), wanted.apply(corner));
            ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
        })
        .fold(0.0, f64::max);
    println!("the pair: {took:?}, worst corner {worst:.3} mm, fair {fair}");
    assert!(worst < 1.0, "{worst}");
}
