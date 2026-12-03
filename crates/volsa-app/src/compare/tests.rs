//! What a comparison says of itself: how the two were lined up, and whose the files are.

use volsa_volume::Rigid;

use super::*;
use crate::testing::{FINE_SCAN, THICK_SCAN, id, thick_scan_ready};

fn comparing(same_sitting: bool, fit_on: bool, lining: &Lining) -> Comparing {
    Comparing {
        of: id(THICK_SCAN),
        with: id(FINE_SCAN),
        wl: WindowLevel::new(0.0, 1.0),
        wl_pending: false,
        line: HALF,
        right_last: false,
        same_sitting,
        fit_on,
        lining: *lining,
        ready: Readiness::Ready { halved: 0 },
        hand: None,
    }
}

#[test]
fn the_view_says_how_the_two_were_lined_up_and_uses_the_fit_only_when_it_says_so() {
    let rigid = Rigid::from_degrees([0.0; 3], [0.0; 3], [3.0; 3]);
    let moved = rigid.first_to_second();
    let fit = Lining::Fitted(LinedUp {
        rigid,
        fair: false,
        elsewhere: false,
    });
    let cases = [
        (true, false, Lining::Unfitted, AS_SCANNED, false),
        (false, false, Lining::Unfitted, NOT_LINED_UP, false),
        (false, true, Lining::Fitting(0.5), LINING_UP, false),
        (false, true, fit, LINED_UP, true),
        (false, false, fit, NOT_LINED_UP, false),
        (true, false, fit, AS_SCANNED, false),
        (false, true, Lining::Failed, COULD_NOT, false),
        (true, true, Lining::Already, ALREADY, false),
        (false, true, Lining::Already, ALREADY, false),
    ];
    for (same, on, lining, said, used) in cases {
        let it = comparing(same, on, &lining);
        assert_eq!(it.lining_words(), [said], "{same} {on} {lining:?}");
        assert_eq!(it.lined_up() == moved, used, "{same} {on} {lining:?}");
    }
}

#[test]
fn a_fair_fit_and_one_found_on_other_scans_say_so() {
    let fit = Lining::Fitted(LinedUp {
        rigid: Rigid::NONE,
        fair: true,
        elsewhere: true,
    });
    let said = comparing(false, true, &fit).lining_words();
    assert_eq!(said, [LINED_UP, ELSEWHERE, FAIR]);
}

#[test]
fn two_scans_of_one_study_are_one_persons_and_no_frame_of_reference_is_no_sitting() {
    let state = thick_scan_ready();
    assert!(!two_people(&state, &id(THICK_SCAN), &id(FINE_SCAN)));
    assert!(
        !one_sitting(&state, &id(THICK_SCAN), &id(FINE_SCAN)),
        "no frame given"
    );
}
