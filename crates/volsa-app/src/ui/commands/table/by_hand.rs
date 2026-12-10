//! The buttons of lining the scan on the right up by hand: begun, Volsa's next guess, fine-tuned,
//! locked, cancelled, taken back, unlocked and forgotten.

use super::super::{Command, Does, Place, Tab, Why};
use super::PLAIN;
use crate::action::Action;
use crate::compare::{
    CompareAction, HandAction, Lining, why_not_adjust, why_not_cancel, why_not_forget,
    why_not_lock, why_not_tune, why_not_undo, why_not_unlock,
};
use crate::state::AppState;

/// The words lining up by hand is found by.
const ADJUSTING: &[&str] = &["line up", "align", "adjust", "by hand", "move"];

/// What lining up by hand says of itself.
const HOW: &str = "Drag the scan on the right to where it belongs; Shift+drag turns it. The \
                   arrows move it a millimetre, five with Shift; A and Z move it through the \
                   slices; Q and E turn it.";

/// Why Volsa's next guess cannot be shown.
const NO_OTHER_GUESS: &str = "There is no other guess of Volsa's to show.";

/// A step of lining up by hand in the active view.
fn hand(action: fn(usize) -> HandAction) -> impl Fn(&AppState) -> Option<Action> {
    move |state| Some(Action::Compare(CompareAction::Hand(action(state.active))))
}

/// A reason of the comparison's, for the active view.
fn why(reason: fn(&AppState, usize) -> Option<&'static str>, state: &AppState) -> Option<Why> {
    reason(state, state.active).map(Why::Borrowed)
}

/// Why Volsa's next guess cannot be shown: the view shows no guess of several.
fn no_other_guess(state: &AppState) -> Option<Why> {
    let several = state.comparing(state.active).is_some_and(|it| {
        let guesses = matches!(it.lining, Lining::Guessed { guesses, .. } if guesses.len() > 1);
        guesses && it.fit_on && it.hand.is_none()
    });
    (!several).then_some(Why::Borrowed(NO_OTHER_GUESS))
}

/// The entries.
pub(super) const COMMANDS: &[Command] = &[
    Command {
        id: "compare.adjust",
        name: "Line up by hand",
        label: "Line up by hand",
        explains: HOW,
        words: ADJUSTING,
        place: Place::Tab(Tab::View),
        why_not: |state| why(why_not_adjust, state),
        does: Does::Act(|state| hand(HandAction::Begin)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.adjust.card",
        name: "Line this scan up by hand",
        label: "Line up by hand",
        explains: HOW,
        words: ADJUSTING,
        place: Place::Card,
        why_not: |state| why(why_not_adjust, state),
        does: Does::Act(|state| hand(HandAction::Begin)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.next_guess",
        name: "Show Volsa's next guess",
        label: "Next guess",
        explains: "Volsa could not confirm a line-up: step through the matches it found, \
                   best first.",
        words: &["guess", "match"],
        place: Place::Tab(Tab::View),
        why_not: no_other_guess,
        does: Does::Act(|state| Some(Action::Compare(CompareAction::NextGuess(state.active)))),
        ..PLAIN
    },
    Command {
        id: "compare.finetune",
        name: "Let Volsa fine-tune from where you put the scan",
        label: "Fine-tune",
        explains: "Volsa searches close to where you put the scan, and says whether it could \
                   confirm the line-up.",
        words: &["fine-tune", "refine"],
        place: Place::Tab(Tab::View),
        why_not: |state| why(why_not_tune, state),
        does: Does::Act(|state| hand(HandAction::FineTune)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.lock",
        name: "Keep the scan on the right where it is",
        label: "Lock",
        explains: "Enter does the same. Nothing moves it until you unlock it. It is kept on \
                   this computer for these two dates; where their files do not say how their \
                   scans were placed, until they are closed.",
        words: &["lock", "padlock"],
        place: Place::Tab(Tab::View),
        why_not: |state| why(why_not_lock, state),
        does: Does::Act(|state| hand(HandAction::Lock)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.cancel",
        name: "Put the scan on the right where it was before adjusting",
        label: "Cancel",
        explains: "Esc does the same, with the pointer over the picture and no measuring tool \
                   in hand.",
        words: &["cancel", "as it was"],
        place: Place::Tab(Tab::View),
        why_not: |state| why(why_not_cancel, state),
        does: Does::Act(|state| hand(HandAction::Cancel)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.hand_undo",
        name: "Undo the last move of the scan",
        label: "Undo",
        explains: "Ctrl+Z does the same while lining up by hand.",
        words: &["undo", "last move"],
        place: Place::Tab(Tab::View),
        why_not: |state| why(why_not_undo, state),
        does: Does::Act(|state| hand(HandAction::Undo)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.unlock",
        name: "Unlock the scan on the right to adjust it again",
        label: "Unlock",
        words: &["unlock", "padlock"],
        place: Place::Tab(Tab::View),
        why_not: |state| why(why_not_unlock, state),
        does: Does::Act(|state| hand(HandAction::Unlock)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.unlock.card",
        name: "Unlock this scan to adjust it again",
        label: "Unlock",
        words: &["unlock", "padlock"],
        place: Place::Card,
        why_not: |state| why(why_not_unlock, state),
        does: Does::Act(|state| hand(HandAction::Unlock)(state)),
        ..PLAIN
    },
    Command {
        id: "compare.forget",
        name: "Forget the lining by hand and use Volsa's again",
        label: "Forget",
        words: &["forget", "Volsa"],
        place: Place::Tab(Tab::View),
        why_not: |state| why(why_not_forget, state),
        does: Does::Act(|state| hand(HandAction::Forget)(state)),
        ..PLAIN
    },
];
