//! The made-up 30-slice scan compared with the fine one in the first view, Volsa having found
//! nothing to use, and, if asked, being lined up by hand.

use crate::action::Action;
use crate::compare::{CompareAction, FitFound, HandAction};
use crate::reducer::reduce;
use crate::state::AppState;

use super::{FINE_SCAN, THICK_SCAN, id, thick_scan_ready};

/// The thick scan compared with the fine one in the first view, ready on the card, Volsa's
/// line-up refused; with `adjusting`, lined up by hand from there.
pub fn thick_scan_compared(adjusting: bool) -> AppState {
    let mut state = thick_scan_ready();
    let act = |state: &mut AppState, action| {
        let _ = reduce(state, Action::Compare(action));
    };
    let (of, with) = (id(THICK_SCAN), id(FINE_SCAN));
    let viewport = 0;
    act(
        &mut state,
        CompareAction::Start {
            viewport,
            with: with.clone(),
        },
    );
    let series = with.clone();
    act(&mut state, CompareAction::Ready { series, halved: 0 });
    let found = FitFound::Failed;
    act(&mut state, CompareAction::Fitted { of, with, found });
    if adjusting {
        act(&mut state, CompareAction::Hand(HandAction::Begin(0)));
    }
    state
}
