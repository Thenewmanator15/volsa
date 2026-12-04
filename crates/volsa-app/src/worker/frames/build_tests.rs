//! A slice already decoded into the volume being built is shown from it: nothing is read
//! from the export and decoded a second time, and each slice asked for is its own.

use volsa_volume::preset_windows;

use crate::action::Action;
use crate::effect::Effect;
use crate::testing::{THICK_SCAN, id};
use crate::worker::lock;
use crate::worker::tests::{Bench, folder_of};
use crate::worker::volume_tests::{build, counted, until_the_volume_ends};

/// Ask for a slice of the 30-slice series and give the windows said of it, passing over
/// what the build says of its own progress meanwhile.
fn shown(bench: &Bench, index: &volsa_dicom::Index, around: usize) -> crate::state::PresetWindows {
    let series = id(THICK_SCAN);
    bench
        .workers
        .run(Effect::RequestFrames { series, around }, Some(index));
    loop {
        match bench.next() {
            Action::FrameReady { slice, windows, .. } if slice == around => return windows,
            Action::VolumeProgress { .. } => {}
            other => panic!("{other:?}"),
        }
    }
}

/// Shows NV-10.
#[test]
fn a_slice_already_in_the_volume_being_built_is_shown_from_it_and_not_decoded_again() {
    let bench = Bench::with_budget(1 << 20);
    let files = counted(THICK_SCAN, 30, |_, _| {});
    let folder = folder_of(&files);
    let index = bench.index(folder.path()).expect("indexes");
    let shared = &bench.workers.shared;
    // The build is held where every slice is in its volume and the volume is not yet kept:
    // it waits to be told the card's room, which this test holds on to.
    let room = lock(&shared.card_room);
    build(&bench, &index, THICK_SCAN);
    bench.until(|bench| bench.workers.shared.underway_is_complete());
    assert!(
        lock(&bench.volumes).get(&id(THICK_SCAN)).is_none(),
        "not kept"
    );
    // With the files gone, a slice can only come from the volume: decoding one would fail.
    for (name, _) in &files {
        std::fs::remove_file(folder.path().join(name)).expect("removes");
    }
    for (around, first) in [(7_usize, 112.0_f32), (9, 144.0), (29, 464.0)] {
        let windows = shown(&bench, &index, around);
        let frame = bench.cached(THICK_SCAN, around).expect("held to be shown");
        let values = frame.values.floats();
        let own: Vec<f32> = (0..16_u8).map(|at| first + f32::from(at)).collect();
        assert_eq!(values.as_ref(), own, "slice {around} is its own");
        assert_eq!(windows, preset_windows(&values), "slice {around}");
    }
    // Let go, the build keeps its volume, which is then no longer one being built.
    drop(room);
    let reports = until_the_volume_ends(&bench);
    assert!(matches!(reports.last(), Some(Action::VolumeReady { .. })));
    bench.until(|bench| lock(&bench.workers.shared.underway).is_none());
}
