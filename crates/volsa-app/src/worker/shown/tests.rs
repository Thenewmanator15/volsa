//! A slice's preset windows are worked out when it is shown, not when it is decoded for a
//! volume.

use crate::action::Action;
use crate::effect::Effect;
use crate::testing::{THICK_SCAN, id};
use crate::worker::tests::{Bench, folder_of};
use crate::worker::volume_tests::{build, counted, stored, until_the_volume_ends};
use volsa_volume::PRESETS;

#[test]
fn volume_slices_report_no_windows_while_building() {
    let bench = Bench::with_budget(1 << 20);
    let folder = folder_of(&counted(THICK_SCAN, 30, |_, _| {}));
    let index = bench.index(folder.path()).expect("indexes");
    build(&bench, &index, THICK_SCAN);
    let reports = until_the_volume_ends(&bench);
    let frames = reports
        .iter()
        .filter(|report| matches!(report, Action::FrameReady { .. }))
        .count();
    assert_eq!(frames, 0, "{reports:?}");
}

/// Shows LS-06.
#[test]
fn a_held_series_reports_windows_for_the_slice_shown() {
    let bench = Bench::with_budget(1 << 20);
    let folder = folder_of(&counted(THICK_SCAN, 30, |_, _| {}));
    let index = bench.index(folder.path()).expect("indexes");
    build(&bench, &index, THICK_SCAN);
    until_the_volume_ends(&bench);
    let shown = Effect::RequestFrames {
        series: id(THICK_SCAN),
        around: 7,
    };
    bench.workers.run(shown, Some(&index));
    let volume = stored(&bench, THICK_SCAN).expect("kept");
    let values = volume.slice_values(7).expect("there is such a slice");
    let windows = PRESETS.map(|preset| preset.window(&values));
    let wanted = Action::FrameReady {
        series: id(THICK_SCAN),
        slice: 7,
        windows,
    };
    assert_eq!(bench.next(), wanted);
    assert!(bench.is_quiet(), "and nothing else: {:?}", bench.drain());
}

/// The 30-slice series held as its volume, and the index it was built from.
fn holding_the_thick_scan() -> (Bench, tempfile::TempDir, volsa_dicom::Index) {
    let bench = Bench::with_budget(1 << 20);
    let folder = folder_of(&counted(THICK_SCAN, 30, |_, _| {}));
    let index = bench.index(folder.path()).expect("indexes");
    build(&bench, &index, THICK_SCAN);
    until_the_volume_ends(&bench);
    (bench, folder, index)
}

/// Step to a slice of the 30-slice series and give the windows said of it.
fn step_to(
    bench: &Bench,
    index: &volsa_dicom::Index,
    around: usize,
) -> crate::state::PresetWindows {
    let series = id(THICK_SCAN);
    bench
        .workers
        .run(Effect::RequestFrames { series, around }, Some(index));
    match bench.next() {
        Action::FrameReady { slice, windows, .. } if slice == around => windows,
        other => panic!("{other:?}"),
    }
}

fn worked_out(bench: &Bench) -> usize {
    use std::sync::atomic::Ordering;
    bench
        .workers
        .shared
        .windows
        .worked_out
        .load(Ordering::SeqCst)
}

/// Shows NV-07.
#[test]
fn a_step_back_to_a_slice_already_seen_works_nothing_out_and_says_the_same_windows() {
    let (bench, _folder, index) = holding_the_thick_scan();
    let first = step_to(&bench, &index, 7);
    let second = step_to(&bench, &index, 9);
    assert_ne!(first, second, "each slice has its own");
    assert_eq!(worked_out(&bench), 2);
    assert_eq!(step_to(&bench, &index, 7), first, "said again as it was");
    assert_eq!(step_to(&bench, &index, 9), second);
    assert_eq!(worked_out(&bench), 2, "and nothing was worked out for it");
    assert!(
        bench.is_quiet(),
        "nor anything else said: {:?}",
        bench.drain()
    );
}

/// Shows NV-07.
#[test]
fn the_windows_remembered_are_those_of_one_volume_and_not_of_the_next() {
    let (bench, _folder, index) = holding_the_thick_scan();
    let first = step_to(&bench, &index, 7);
    // Built again, the series is held as another volume: nothing is remembered of it.
    build(&bench, &index, THICK_SCAN);
    until_the_volume_ends(&bench);
    assert_eq!(step_to(&bench, &index, 7), first, "the same values");
    assert_eq!(worked_out(&bench), 2, "worked out for the new volume");
}

/// Shows NV-08.
#[test]
fn windows_asked_for_a_slice_stepped_past_are_not_worked_out() {
    let (bench, _folder, _index) = holding_the_thick_scan();
    let shared = &bench.workers.shared;
    let (series, volume) = (id(THICK_SCAN), stored(&bench, THICK_SCAN));
    let kit = &shared.windows;
    let ask = || kit.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let (older, newer) = (ask(), ask());
    // Until the session says what is shown, nothing is stale.
    assert!(!kit.is_stale(older, &series, 7));
    bench.workers.showing(vec![(series.clone(), 9)]);
    assert!(
        kit.is_stale(older, &series, 7),
        "overtaken and out of sight"
    );
    assert!(!kit.is_stale(newer, &series, 9), "the newest step");
    assert!(
        !kit.is_stale(newer, &series, 7),
        "the newest is never stale"
    );
    // A second viewport still on the older slice keeps it worth working out.
    bench
        .workers
        .showing(vec![(series.clone(), 9), (series.clone(), 7)]);
    assert!(!kit.is_stale(older, &series, 7));
    bench.workers.showing(vec![(series.clone(), 9)]);
    shared.work_out_windows((volume.clone(), None), (series.clone(), 7), older);
    assert_eq!(worked_out(&bench), 0, "the stale one is passed over");
    assert!(bench.is_quiet(), "and nothing is said of it");
    shared.work_out_windows((volume, None), (series, 9), newer);
    assert!(matches!(bench.next(), Action::FrameReady { slice: 9, .. }));
    assert_eq!(worked_out(&bench), 1);
}
