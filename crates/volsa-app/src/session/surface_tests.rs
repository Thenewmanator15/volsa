//! A click in the 3D scene on a volume that has been put away on disk: a worker follows the
//! line of sight, and the thread that asked reads nothing and brings nothing back.

use volsa_core::{Patient, Point, WindowLevel};
use volsa_render::{Look, SceneParams, pick};

use super::tests::{open_until, ready_in_3d, session, until, zip_of};
use super::*;
use crate::annotations::Tool;
use crate::surface::{Click, SurfaceAction};
use crate::testing::spill::{all_away, put_away};
use crate::testing::{FINE_SCAN, id, three_series_files};

/// A click in the middle of the scene as the session's state has it, with a window so low
/// that the first voxel on the line of sight counts as a surface.
fn click_in_the_middle(session: &Session, twice: bool) -> Click {
    let scene = &session.state().scene;
    let [wide, high] = scene.viewport;
    Click {
        scene: SceneParams {
            camera: scene.camera,
            window: WindowLevel::new(-1.0e6, 1.0),
            look: Look::Surface,
            cuts: Vec::new(),
            slice: None,
            quality: 1.0,
            skip_empty: true,
            light: volsa_render::Light::Even,
        },
        viewport: scene.viewport,
        at: [wide / 2.0, high / 2.0],
        twice,
    }
}

fn ask(click: &Click) -> Action {
    Action::Surface(SurfaceAction::Ask(Box::new(click.clone())))
}

/// The surfaces found so far, by the number of their click.
fn found(session: &Session) -> Vec<(u64, Option<Point<Patient>>)> {
    let found = session.state().surfaces.found.iter();
    found.map(|found| (found.number, found.surface)).collect()
}

/// Shows NV-02.
#[test]
fn a_click_in_3d_on_a_volume_put_away_is_answered_by_a_worker_and_brings_nothing_back() {
    let mut session = session();
    let (_folder, path) = zip_of(&three_series_files());
    open_until(&mut session, &path, |session| {
        ready_in_3d(session, FINE_SCAN)
    });
    let volume = session.volume(&id(FINE_SCAN)).expect("kept");
    let click = click_in_the_middle(&session, false);
    // What following the line here, through the values in memory, gives.
    let expected = pick(volume.as_ref(), &click.scene, click.viewport, click.at);
    assert!(
        expected.is_some(),
        "the volume is in the middle of the scene"
    );
    let store = put_away(&volume);
    session.dispatch(ask(&click));
    until(&mut session, |session| !found(session).is_empty());
    assert_eq!(found(&session), [(1, expected)], "the same point");
    assert_eq!(
        store.read_here(),
        [] as [usize; 0],
        "the thread that asked read nothing from the store"
    );
    assert!(store.reads_elsewhere() > 0, "a worker read the values");
    assert_eq!(
        store.slabs_brought_back(),
        0,
        "one at a time, where they lie"
    );
    assert!(all_away(&volume), "and every slab is still away");
}

/// Shows NV-03.
#[test]
fn clicks_are_answered_in_the_order_they_were_made() {
    let mut session = session();
    let (_folder, path) = zip_of(&three_series_files());
    open_until(&mut session, &path, |session| {
        ready_in_3d(session, FINE_SCAN)
    });
    session.dispatch(Action::SetTool(Tool::Ruler));
    let middle = click_in_the_middle(&session, false);
    let corner = Click {
        at: [1.0, 1.0],
        ..middle.clone()
    };
    for click in [&middle, &corner, &middle, &corner, &middle, &corner] {
        session.dispatch(ask(click));
    }
    until(&mut session, |session| found(session).len() == 6);
    let answers = found(&session);
    let numbers: Vec<u64> = answers.iter().map(|(number, _)| *number).collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6]);
    let met: Vec<bool> = answers.iter().map(|(_, at)| at.is_some()).collect();
    assert_eq!(met, [true, false, true, false, true, false], "each its own");
}

/// Shows NV-03.
#[test]
fn a_click_on_a_series_whose_volume_is_not_kept_is_answered_with_no_surface() {
    let mut session = session();
    let (_folder, path) = zip_of(&three_series_files());
    open_until(&mut session, &path, |session| {
        ready_in_3d(session, FINE_SCAN)
    });
    let click = click_in_the_middle(&session, true);
    session.volumes.lock().expect("no worker panicked").clear();
    session.dispatch(ask(&click));
    until(&mut session, |session| !found(session).is_empty());
    assert_eq!(found(&session), [(1, None)]);
    assert!(session.state().surfaces.found[0].twice);
}
