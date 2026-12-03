//! The rehearsal's stage of lining the scan compared up by hand: begun, dragged, dragged with
//! Shift held, and cancelled, so that the comparison is left as it was.

use egui::Modifiers;

use crate::action::Action;
use crate::compare::{CompareAction, HandAction};
use crate::reducer::reduce;
use crate::testing::{FINE_SCAN, THICK_SCAN, id, thick_scan_compared};
use crate::ui::rehearse::script::{self, Scan, Step};

const STAGE: &str = "line the scan compared up by hand";

#[test]
fn the_rehearsal_lines_the_scan_compared_up_by_hand_and_cancels() {
    let scan = Scan {
        series: id(THICK_SCAN),
        slices: 30,
        other: Some(id(FINE_SCAN)),
    };
    let stages = script::of(&scan);
    let names: Vec<&str> = stages.iter().map(|stage| stage.name).collect();
    let at = names
        .iter()
        .position(|name| *name == STAGE)
        .expect("listed");
    let after_the_line = names.iter().position(|name| *name == "drag the line");
    assert_eq!(after_the_line.map(|place| place + 1), Some(at), "{names:?}");
    let steps = &stages[at].steps;
    let begin = Action::Compare(CompareAction::Hand(HandAction::Begin(0)));
    assert_eq!(steps.first(), Some(&Step::act(begin)));
    let held: Vec<&Step> = steps
        .iter()
        .filter(|step| matches!(step, Step::Hold(_)))
        .collect();
    assert_eq!(
        held,
        [&Step::Hold(Modifiers::SHIFT), &Step::Hold(Modifiers::NONE)],
        "Shift held for the second drag, and let go"
    );
    let presses = steps
        .iter()
        .filter(|step| {
            matches!(
                step,
                Step::Point {
                    button: Some(true),
                    ..
                }
            )
        })
        .count();
    assert_eq!(presses, 2, "two drags");
    // What it does to the state, played on a comparison: nothing is left adjusting.
    let mut state = thick_scan_compared(false);
    for step in steps {
        if let Step::Act(action) = step {
            let _ = reduce(&mut state, (**action).clone());
        }
    }
    let it = state.comparing(0).expect("still comparing");
    assert_eq!(it.hand, None);
}
