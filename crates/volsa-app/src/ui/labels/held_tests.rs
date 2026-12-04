//! The labels the window keeps on the device are handed over a little each frame, and are
//! there to draw from only once the whole set is.

use std::sync::Arc;

use volsa_labels::LabelSet;

use super::*;
use crate::testing::{a_render_state, halves_of_the_head, labelled_head};

/// The bytes of one slice of [`six_slices`].
const SLICE_BYTES: u64 = 2 * 2;

/// The made-up labels of the head, six slices of them.
fn six_slices() -> Arc<LabelSet> {
    let mut set = halves_of_the_head();
    set.dims = [2, 1, 6];
    set.numbers = [1, 2].repeat(6);
    Arc::new(set)
}

/// Shows NW-02 and NW-04.
#[test]
fn labels_new_to_the_device_are_handed_over_a_slice_a_frame_and_drawn_only_once_whole() {
    let Some(render) = a_render_state() else {
        return;
    };
    let (state, _) = labelled_head();
    let set = six_slices();
    let mut held = Held::default();
    let waiting = held.keep(Some(&render), &state, Some(&set), 0);
    assert_eq!(
        waiting,
        Kept {
            no_room: false,
            coming: true
        },
        "a frame whose bytes are a volume's hands none over"
    );
    assert!(held.on_device().is_none());
    let before = held.stamp();
    for frame in 1..6 {
        let kept = held.keep(Some(&render), &state, Some(&set), SLICE_BYTES);
        assert!(kept.coming && !kept.no_room, "frame {frame}");
        assert!(
            held.on_device().is_none(),
            "frame {frame}: part of a label set is not labels to draw from"
        );
    }
    assert_eq!(held.stamp(), before, "nothing to draw has changed yet");
    let last = held.keep(Some(&render), &state, Some(&set), SLICE_BYTES);
    assert_eq!(last, Kept::default(), "the sixth slice is the last");
    assert!(held.on_device().is_some());
    assert!(
        held.stamp() > before,
        "what is drawn from them is out of date"
    );
    let after = held.keep(Some(&render), &state, Some(&set), SLICE_BYTES);
    assert_eq!(after, Kept::default(), "and they are not handed over again");
}

/// Shows NW-04.
#[test]
fn another_set_takes_the_place_of_one_still_on_its_way() {
    let Some(render) = a_render_state() else {
        return;
    };
    let (state, _) = labelled_head();
    let (first, second) = (six_slices(), six_slices());
    let mut held = Held::default();
    assert!(
        held.keep(Some(&render), &state, Some(&first), SLICE_BYTES)
            .coming
    );
    assert_eq!(Arc::strong_count(&first), 2, "held while it is on its way");
    let all = 6 * SLICE_BYTES;
    let kept = held.keep(Some(&render), &state, Some(&second), all);
    assert_eq!(kept, Kept::default(), "the second is there whole");
    assert_eq!(Arc::strong_count(&first), 1, "and the first is let go");
    assert!(held.on_device().is_some());
    let gone = held.keep(Some(&render), &state, None, all);
    assert_eq!(gone, Kept::default());
    assert!(held.on_device().is_none(), "with no labels, none are drawn");
}

/// Shows BL-15.
#[test]
fn labels_that_wait_are_not_opened_on_a_series_shown_before_the_export_is_read_through() {
    let mut state = crate::testing::thick_scan_ready();
    assert!(
        can_take_labels(&state),
        "a volume is ready and nothing is being read"
    );
    state.opening.underway = true;
    assert!(
        !can_take_labels(&state),
        "the series may yet give way to another"
    );
    assert!(
        !can_take_labels(&AppState::default()),
        "nothing to put them on"
    );
}
