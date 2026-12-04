//! The menu of the card of the scan compared: Line up by hand, and Unlock once locked.

use super::card::compare_entry;
use crate::action::Action;
use crate::compare::{CompareAction, HandAction};
use crate::state::AppState;
use crate::testing::{FINE_SCAN, THICK_SCAN, id, thick_scan_compared, thick_scan_ready};

fn entry(state: &AppState, series: &str) -> &'static str {
    compare_entry(state, &id(series))
}

/// Shows WP-H14.
#[test]
fn the_scan_compareds_menu_offers_line_up_by_hand_and_unlock_once_locked() {
    let state = thick_scan_ready();
    assert_eq!(entry(&state, FINE_SCAN), "compare.card", "not comparing");
    let mut state = thick_scan_compared(false);
    assert_eq!(entry(&state, FINE_SCAN), "compare.adjust.card");
    assert_eq!(entry(&state, THICK_SCAN), "compare.card", "the scan shown");
    let begin = CompareAction::Hand(HandAction::Begin(0));
    let _ = crate::reducer::reduce(&mut state, Action::Compare(begin));
    let lock = CompareAction::Hand(HandAction::Lock(0));
    let _ = crate::reducer::reduce(&mut state, Action::Compare(lock));
    assert_eq!(entry(&state, FINE_SCAN), "compare.unlock.card");
}
