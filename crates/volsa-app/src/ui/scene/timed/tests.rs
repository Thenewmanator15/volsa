use volsa_render::Look;

use super::super::pace::moving_quality;
use super::*;
use crate::testing::a_render_state;

const VR: Timed = ([64, 48], Look::Vr, false, false);

/// A piece of work with nothing in it, for the device to be timed over.
fn nothing(render: &RenderState) -> wgpu::CommandEncoder {
    let describe = wgpu::CommandEncoderDescriptor::default();
    render.device.create_command_encoder(&describe)
}

/// Let the device finish what it has in hand, as the frames of a window give it time to.
fn rest(render: &RenderState) {
    let _ = render.device.poll(wgpu::PollType::wait_indefinitely());
}

/// Hand over a picture in full like `of`, to be timed if it is due; whether it was due.
fn full_picture(timing: &mut Timing, render: &RenderState, of: Timed) -> bool {
    let due = timing.is_due(&of, 1.0);
    timing.submit(render, nothing(render), of, due);
    due
}

/// Take in the time on its way, asking as each frame would: the asking never waits. A busy
/// device takes longer to give it, so this asks for as long as a minute, not so many times.
fn until_settled(timing: &mut Timing, render: &RenderState) {
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(60) {
        timing.settle(&render.device);
        if !timing.is_waiting() {
            return;
        }
        std::thread::yield_now();
    }
    panic!("the time never came");
}

/// Shows NW-06.
#[test]
fn a_picture_in_full_is_timed_without_waiting_and_the_moving_scene_is_paced_by_its_time() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut timing = Timing::new(&render);
    assert!(!timing.is_due(&VR, 0.5), "a coarse picture is not timed");
    rest(&render);
    assert!(
        full_picture(&mut timing, &render, VR),
        "the first in full is"
    );
    assert!(timing.is_waiting(), "its time is on its way");
    assert_eq!(
        timing.full_took(&VR),
        None,
        "and is not known yet: nothing waited"
    );
    assert_eq!(
        moving_quality(timing.full_took(&VR)),
        0.5,
        "so the moving scene is drawn as if nothing had been timed"
    );
    assert!(
        !timing.wants(&VR, 1.0),
        "no picture is drawn again to be timed while one is"
    );
    assert!(
        !full_picture(&mut timing, &render, VR),
        "and none is timed meanwhile"
    );
    until_settled(&mut timing, &render);
    let took = timing.full_took(&VR).expect("taken in at a later frame");
    assert_eq!(
        moving_quality(timing.full_took(&VR)),
        moving_quality(Some(took)),
        "the pace is chosen from the time, as it was when the device was waited for"
    );
    assert_eq!(timing.full_took(&([64, 48], Look::Mip, false, false)), None);
    assert!(!timing.wants(&VR, 1.0), "timed: no need to draw it again");
}

/// Shows NW-06.
#[test]
fn pictures_in_full_are_timed_again_every_so_often_and_after_a_coarser_one() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut timing = Timing::new(&render);
    rest(&render);
    assert!(full_picture(&mut timing, &render, VR));
    until_settled(&mut timing, &render);
    assert!(timing.full_took(&VR).is_some());
    for picture in 0..TIME_EVERY {
        assert!(!full_picture(&mut timing, &render, VR), "picture {picture}");
    }
    rest(&render);
    assert!(
        full_picture(&mut timing, &render, VR),
        "one in every so many is timed"
    );
    until_settled(&mut timing, &render);
    assert!(!full_picture(&mut timing, &render, VR));
    assert!(!timing.is_due(&VR, 0.75), "a coarser one is never timed");
    rest(&render);
    assert!(
        full_picture(&mut timing, &render, VR),
        "the first in full after it is"
    );
    until_settled(&mut timing, &render);
    let other = ([64, 48], Look::Mip, false, false);
    rest(&render);
    assert!(
        full_picture(&mut timing, &render, other),
        "and one of another kind"
    );
}

/// Shows NW-06.
#[test]
fn a_time_on_its_way_when_the_volume_changes_is_dropped_when_it_comes() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut timing = Timing::new(&render);
    rest(&render);
    assert!(full_picture(&mut timing, &render, VR));
    timing.forget();
    until_settled(&mut timing, &render);
    assert_eq!(timing.full_took(&VR), None, "it was of the volume before");
    assert!(
        timing.wants(&VR, 1.0),
        "a picture of this one is still to be timed"
    );
}

/// Shows LT-10.
#[test]
fn a_lit_picture_is_timed_apart_from_an_even_one_and_not_at_all_with_rough_shadows() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut timing = Timing::new(&render);
    let even: Timed = ([64, 48], Look::Surface, false, false);
    let lit: Timed = ([64, 48], Look::Surface, false, true);
    rest(&render);
    assert!(full_picture(&mut timing, &render, even));
    until_settled(&mut timing, &render);
    assert!(timing.full_took(&even).is_some());
    assert_eq!(
        timing.full_took(&lit),
        None,
        "an even picture's time says nothing of a lit one, which takes longer"
    );
    assert_eq!(
        moving_quality(timing.full_took(&lit)),
        0.5,
        "so a moving lit picture is drawn as if nothing had been timed"
    );
    assert!(
        timing.wants(&lit, 1.0),
        "and a lit one in full is still to be timed"
    );
    rest(&render);
    assert!(
        full_picture(&mut timing, &render, lit),
        "the first lit picture in full is timed, though an even one just was"
    );
    assert_eq!(timing.full_took(&lit), None, "and nothing waited for it");
    until_settled(&mut timing, &render);
    assert!(timing.full_took(&lit).is_some());
    assert_eq!(
        timing.full_took(&even),
        None,
        "nor is its time an even one's"
    );
    // A lit picture with rough shadows is not one in full, however large (it is handed to
    // the timing as no fineness at all): it is not timed, nor drawn again to be, and the
    // first with its shadows whole after it is timed as the first after a coarser one.
    assert!(!timing.is_due(&lit, 0.0) && !timing.wants(&lit, 0.0));
    rest(&render);
    assert!(full_picture(&mut timing, &render, lit));
}

/// Shows NW-06.
#[test]
fn a_picture_the_card_gives_up_without_a_time_is_a_try_and_the_tries_come_to_an_end() {
    let Some(render) = a_render_state() else {
        return;
    };
    let mut timing = Timing::new(&render);
    for nth in 0..TIMING_TRIES {
        assert!(
            timing.wants(&VR, 1.0),
            "try {nth}: worth drawing one again to time it"
        );
        // Handed over to be timed, and given up without a time: its stamps cannot be read.
        timing.asked = Some(VR);
        timing.take_in(None, true);
        assert_eq!(timing.full_took(&VR), None);
    }
    assert!(
        !timing.wants(&VR, 1.0),
        "given up: a window at rest is not drawn again for it, every quarter of a second"
    );
    // Pictures in full are still handed over to be timed as they are drawn, and a time
    // that does come is taken in and starts the count again.
    rest(&render);
    assert!(full_picture(&mut timing, &render, VR));
    until_settled(&mut timing, &render);
    assert!(timing.full_took(&VR).is_some());
    timing.forget();
    assert!(
        timing.wants(&VR, 1.0),
        "another volume: its pictures are to be timed"
    );
}
