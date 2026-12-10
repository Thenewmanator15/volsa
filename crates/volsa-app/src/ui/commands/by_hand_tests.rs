//! The buttons and keys of lining up by hand: each an entry of the list, greyed with a reason
//! while it cannot be used, found by its words, and the keys turning and moving the scan
//! compared five times as far with Shift. Every number is made up.

use egui::Key;

use super::super::keys::{self, Held};
use super::super::viewport::view_axes;
use super::*;
use crate::compare::{CompareAction, HandAction, HandStep};
use crate::testing::{thick_scan_compared, thick_scan_ready};

const IDS: [&str; 19] = [
    "compare.adjust",
    "compare.adjust.card",
    "compare.next_guess",
    "compare.finetune",
    "compare.lock",
    "compare.cancel",
    "compare.hand_undo",
    "compare.unlock",
    "compare.unlock.card",
    "compare.forget",
    "compare.hand.turn_left",
    "compare.hand.turn_left_more",
    "compare.hand.turn_right",
    "compare.hand.turn_right_more",
    "compare.hand.away",
    "compare.hand.away_more",
    "compare.hand.towards",
    "compare.hand.towards_more",
    "compare.fit",
];

const NONE: Held = Held {
    command: false,
    shift: false,
};
const SHIFT: Held = Held {
    command: false,
    shift: true,
};

/// Shows WP-H14.
#[test]
fn every_button_and_key_of_lining_up_by_hand_is_an_entry_greyed_with_a_reason_when_not_comparing() {
    let state = thick_scan_ready();
    for id in IDS {
        let command = find(id).expect(id);
        let why = (command.why_not)(&state);
        assert!(why.is_some_and(|why| why.ends_with('.')), "{id}");
    }
}

/// Shows WP-H14.
#[test]
fn line_up_by_hand_is_found_by_its_words() {
    let words = find("compare.adjust").expect("listed").words;
    for word in ["line up", "align", "adjust", "by hand", "move"] {
        assert!(words.contains(&word), "{word}");
    }
}

/// What a key gives in `state`: the action, if it can be used now.
fn pressed(key: Key, held: Held, state: &AppState) -> Option<Action> {
    let does = keys::pressed(key, held, state)?;
    let mut actions = Vec::new();
    let _ = does.run(state, &mut actions);
    actions.pop()
}

fn step(step: HandStep) -> Action {
    let viewport = 0;
    let starts = true;
    let action = HandAction::Step {
        viewport,
        step,
        starts,
    };
    Action::Compare(CompareAction::Hand(action))
}

/// Shows WP-H5.
#[test]
fn q_e_a_and_z_turn_and_move_the_scan_and_five_times_as_far_with_shift() {
    let state = thick_scan_compared(true);
    let axes = view_axes(&state, 0).expect("a slice shown");
    let turn = |degrees| HandStep::Turn {
        about: axes.middle,
        axis: axes.out,
        degrees,
    };
    let along = |mm: f64| HandStep::Move {
        mm: axes.out.map(|part| part * mm),
    };
    let cases = [
        (Key::Q, NONE, turn(1.0)),
        (Key::Q, SHIFT, turn(5.0)),
        (Key::E, NONE, turn(-1.0)),
        (Key::E, SHIFT, turn(-5.0)),
        (Key::A, NONE, along(-1.0)),
        (Key::A, SHIFT, along(-5.0)),
        (Key::Z, NONE, along(1.0)),
        (Key::Z, SHIFT, along(5.0)),
    ];
    let not_adjusting = thick_scan_compared(false);
    for (key, held, wanted) in cases {
        assert_eq!(
            pressed(key, held, &state),
            Some(step(wanted)),
            "{key:?} {held:?}"
        );
        assert_eq!(pressed(key, held, &not_adjusting), None, "{key:?} {held:?}");
    }
}

/// Shows WP-H14.
#[test]
fn the_switch_is_greyed_while_lining_up_by_hand() {
    let fit = find("compare.fit").expect("listed");
    assert_eq!((fit.why_not)(&thick_scan_compared(false)), None);
    let why = (fit.why_not)(&thick_scan_compared(true));
    assert_eq!(
        why.as_deref(),
        Some("Lock or cancel the line-up by hand first.")
    );
}

/// Shows WP-H5 and WP-H14.
#[test]
fn the_hints_of_cancel_and_lock_say_when_what_they_promise_holds() {
    let cancel = find("compare.cancel").expect("listed").explains;
    assert!(
        cancel.contains("Esc")
            && cancel.contains("pointer over the picture")
            && cancel.contains("no measuring tool in hand"),
        "{cancel}"
    );
    let lock = find("compare.lock").expect("listed").explains;
    assert!(lock.contains("on this computer"), "{lock}");
    assert!(
        lock.contains("until they are closed"),
        "dates whose files say not: {lock}"
    );
}
