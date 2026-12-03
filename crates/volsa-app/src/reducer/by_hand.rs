//! Lining the scan compared up by hand: begun from what is shown, stepped, taken back and
//! cancelled. Every arm changes six numbers at most and asks nothing of the workers, except
//! the fine-tune.

use volsa_volume::Rigid;

use crate::action::Effect;
use crate::compare::{
    Adjusting, Comparing, HandAction, HandStep, Lining, MOST_STEPS, Who, stepped, why_not_adjust,
    why_not_cancel, why_not_undo, why_not_while_adjusting,
};
use crate::state::AppState;

/// Apply something done while lining up by hand.
pub(super) fn reduce(state: &mut AppState, action: &HandAction) -> Vec<Effect> {
    match *action {
        HandAction::Begin(at) => {
            if why_not_adjust(state, at).is_none() {
                change(state, at, begin);
            }
        }
        HandAction::Step {
            viewport,
            step,
            starts,
        } => {
            if why_not_while_adjusting(state, viewport).is_none() {
                go_of(state, viewport, |go| step_by(go, &step, starts));
            }
        }
        HandAction::Undo(at) => {
            if why_not_undo(state, at).is_none() {
                go_of(state, at, undo);
            }
        }
        HandAction::Cancel(at) => {
            if why_not_cancel(state, at).is_none() {
                change(state, at, cancel);
            }
        }
        HandAction::FineTune(_)
        | HandAction::Tuned { .. }
        | HandAction::Lock(_)
        | HandAction::Forget(_) => {}
    }
    Vec::new()
}

/// Begin a go from what is shown: Volsa's line-up or guess, or the two as scanned.
fn begin(it: &mut Comparing) {
    let began = it.placement().unwrap_or(Rigid::NONE);
    let began_who = match (it.lining, it.fit_on) {
        (Lining::Fitted(_), true) => Some(Who::Volsa),
        (Lining::Guessed { .. }, true) => Some(Who::Guess),
        _ => None,
    };
    it.hand = Some(Adjusting {
        began,
        began_who,
        fit_was: it.fit_on,
        placement: began,
        steps: Vec::new(),
        tuning: None,
    });
    it.fit_on = true;
}

/// A step of a drag or a key; one that starts a drag or is a key can be taken back.
fn step_by(go: &mut Adjusting, step: &HandStep, starts: bool) {
    if starts {
        if go.steps.len() >= MOST_STEPS {
            go.steps.remove(0);
        }
        go.steps.push(go.placement);
    }
    go.placement = stepped(&go.placement, step);
    go.tuning = None;
}

/// Take back the last drag or key.
fn undo(go: &mut Adjusting) {
    if let Some(before) = go.steps.pop() {
        go.placement = before;
        go.tuning = None;
    }
}

/// End the go, the switch as it was before it.
fn cancel(it: &mut Comparing) {
    if let Some(go) = it.hand.take() {
        it.fit_on = go.fit_was;
    }
}

/// Change the comparison viewport `at` shows.
fn change(state: &mut AppState, at: usize, how: impl FnOnce(&mut Comparing)) {
    let comparing = state
        .viewports
        .get_mut(at)
        .and_then(|shown| shown.compare.as_deref_mut());
    if let Some(comparing) = comparing {
        how(comparing);
    }
}

/// Change the go of the comparison viewport `at` shows, if there is one.
fn go_of(state: &mut AppState, at: usize, how: impl FnOnce(&mut Adjusting)) {
    change(state, at, |it| {
        if let Some(go) = it.hand.as_mut() {
            how(go);
        }
    });
}
