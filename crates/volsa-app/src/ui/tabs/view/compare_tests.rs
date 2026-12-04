//! The View tab's buttons for two scans compared: what fits what the view is doing.

use volsa_volume::{Guess, Guesses, Rigid};

use super::*;
use crate::compare::{CompareAction, HandAction, Lining};
use crate::testing::{thick_scan_compared, thick_scan_ready};

const NOW: [&str; 4] = [
    "compare.start",
    "compare.flick",
    "compare.fit",
    "compare.stop",
];

fn act(state: &mut AppState, action: CompareAction) {
    let _ = crate::reducer::reduce(state, Action::Compare(action));
}

fn with(more: &[&'static str]) -> Vec<&'static str> {
    NOW.iter().chain(more).copied().collect()
}

/// Shows WP-H14.
#[test]
fn the_compare_section_offers_what_fits_what_the_view_is_doing() {
    assert_eq!(compare_ids(&thick_scan_ready()), with(&[]), "not comparing");
    let comparing = thick_scan_compared(false);
    assert_eq!(compare_ids(&comparing), with(&["compare.adjust"]));

    let mut guessed = thick_scan_compared(false);
    let guess = |x| Guess {
        rigid: Rigid::from_degrees([0.0; 3], [0.0; 3], [x, 0.0, 0.0]),
        likeness: 0.2,
    };
    let three = Guesses::of([guess(10.0), guess(30.0), guess(50.0)]);
    // The made-up scans have no anatomical pair to fit on: the guess is put in place.
    let comparing = guessed.viewports[0].compare.as_deref_mut();
    comparing.expect("comparing").lining = Lining::Guessed {
        guesses: three,
        at: 0,
        elsewhere: false,
    };
    let guess_ids = with(&["compare.next_guess", "compare.adjust"]);
    assert_eq!(compare_ids(&guessed), guess_ids, "a guess of three");

    let adjusting = thick_scan_compared(true);
    let going = [
        "compare.finetune",
        "compare.lock",
        "compare.cancel",
        "compare.hand_undo",
    ];
    assert_eq!(compare_ids(&adjusting), with(&going));

    let mut locked = adjusting;
    act(&mut locked, CompareAction::Hand(HandAction::Lock(0)));
    let unlocking = with(&["compare.unlock", "compare.forget"]);
    assert_eq!(compare_ids(&locked), unlocking, "locked");
}
