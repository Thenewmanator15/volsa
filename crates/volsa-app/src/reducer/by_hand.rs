//! Lining the scan compared up by hand: begun from what is shown, stepped, taken back,
//! cancelled, fine-tuned, locked, unlocked and forgotten. Every arm changes six numbers at most
//! and asks nothing of the workers, except the fine-tune and keeping a lock.

use volsa_core::{FrameOfReference, SeriesId};
use volsa_volume::Rigid;

use crate::action::Effect;
use crate::compare::{
    Adjusting, ByHand, Comparing, HandAction, HandStep, Lining, Locked, MOST_STEPS, Sitting, Tuned,
    Tuning, Who, locked_for, pairs_to_tune, sitting_of, stepped, why_not_adjust, why_not_cancel,
    why_not_forget, why_not_lock, why_not_tune, why_not_undo, why_not_unlock,
    why_not_while_adjusting,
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
        HandAction::FineTune(at) => return fine_tune(state, at),
        HandAction::Tuned {
            ref of,
            ref with,
            from,
            found,
        } => take_tuned(state, (of, with), &from, found),
        HandAction::Lock(at) => return lock(state, at),
        HandAction::Forget(at) => return forget(state, at),
        HandAction::Unlock(at) => {
            if why_not_unlock(state, at).is_none() {
                change(state, at, unlock);
            }
        }
    }
    Vec::new()
}

/// Lock the go as it is, for every scan of the two dates, and ask for it to be kept on this
/// computer where the two have Frames of Reference.
fn lock(state: &mut AppState, at: usize) -> Vec<Effect> {
    if why_not_lock(state, at).is_some() {
        return Vec::new();
    }
    let Some((it, go)) = state
        .comparing(at)
        .and_then(|it| Some((it, it.hand.as_ref()?)))
    else {
        return Vec::new();
    };
    let who = match go.tuning {
        Some(Tuning::Confirmed { fair, .. }) => Who::FineTuned { fair },
        _ if go.placement == go.began => go.began_who.unwrap_or(Who::Hand),
        _ => Who::Hand,
    };
    let by_hand = ByHand {
        placement: go.placement,
        who,
    };
    let sittings = (sitting_of(state, &it.of), sitting_of(state, &it.with));
    let locks = &mut state.besides.locks;
    locks.retain(|kept| !one_pair(&kept.sittings, &sittings));
    locks.push(Locked {
        sittings: sittings.clone(),
        by_hand,
    });
    change(state, at, |it| {
        it.lining = Lining::ByHand(by_hand);
        it.hand = None;
        it.fit_on = true;
    });
    kept(&sittings, Some(by_hand))
}

/// Forget the lock of the two dates, here and on this computer, and line them up as Volsa
/// does.
fn forget(state: &mut AppState, at: usize) -> Vec<Effect> {
    if why_not_forget(state, at).is_some() {
        return Vec::new();
    }
    let Some(it) = state.comparing(at) else {
        return Vec::new();
    };
    let sittings = (sitting_of(state, &it.of), sitting_of(state, &it.with));
    state
        .besides
        .locks
        .retain(|kept| !one_pair(&kept.sittings, &sittings));
    change(state, at, |it| it.lining = Lining::Unfitted);
    let mut effects = kept(&sittings, None);
    effects.extend(super::compare::line_up(state));
    effects
}

/// Begin a go from the line-up locked: Cancel then leaves it locked as it was.
fn unlock(it: &mut Comparing) {
    if let Lining::ByHand(locked) = it.lining {
        it.hand = Some(Adjusting {
            began: locked.placement,
            began_who: Some(locked.who),
            fit_was: it.fit_on,
            placement: locked.placement,
            steps: Vec::new(),
            tuning: None,
        });
        it.fit_on = true;
    }
}

/// The locks kept on this computer, read with an export's places: each kept for its two
/// dates unless one made in this run is kept for them, and shown at once by a comparison of
/// the two that is not being lined up by hand.
pub(super) fn take_locks(
    state: &mut AppState,
    locks: Vec<((FrameOfReference, FrameOfReference), ByHand)>,
) {
    for ((one, other), by_hand) in locks {
        let sittings = (Sitting::Frame(one), Sitting::Frame(other));
        let kept = &mut state.besides.locks;
        if !kept.iter().any(|it| one_pair(&it.sittings, &sittings)) {
            kept.push(Locked { sittings, by_hand });
        }
    }
    let Some((at, it)) = state.compared().filter(|(_, it)| it.hand.is_none()) else {
        return;
    };
    let sittings = (sitting_of(state, &it.of), sitting_of(state, &it.with));
    if let Some(by_hand) = locked_for(state, &sittings) {
        change(state, at, |it| it.lining = Lining::ByHand(by_hand));
    }
}

/// Whether two pairs of sittings are the same two, either way round.
fn one_pair(one: &(Sitting, Sitting), other: &(Sitting, Sitting)) -> bool {
    one == other || (one.0 == other.1 && one.1 == other.0)
}

/// Ask for a lock to be kept on this computer, or forgotten, where both sittings have a Frame
/// of Reference; a lock of dates without one is kept while the export is open only.
fn kept(sittings: &(Sitting, Sitting), lock: Option<ByHand>) -> Vec<Effect> {
    match sittings {
        (Sitting::Frame(one), Sitting::Frame(other)) => vec![Effect::KeepLock {
            frames: (*one, *other),
            lock,
        }],
        _ => Vec::new(),
    }
}

/// Ask a worker to fine-tune the go from where the person put the scan, on the two dates'
/// anatomical pairs.
fn fine_tune(state: &mut AppState, at: usize) -> Vec<Effect> {
    if why_not_tune(state, at).is_some() {
        return Vec::new();
    }
    let Some(it) = state.comparing(at) else {
        return Vec::new();
    };
    let pairs = pairs_to_tune(state, &it.of, &it.with);
    let Some(start) = it.hand.as_ref().map(|go| go.placement) else {
        return Vec::new();
    };
    go_of(state, at, |go| go.tuning = Some(Tuning::Running));
    vec![Effect::FineTuneSecond { pairs, start }]
}

/// What a worker found when it fine-tuned: taken only by the go still waiting for it, from the
/// placement it was asked from, whose two dates it was found on. A late answer, after Cancel or for other dates, changes nothing.
fn take_tuned(
    state: &mut AppState,
    (of, with): (&SeriesId, &SeriesId),
    from: &Rigid,
    found: Tuned,
) {
    let sittings = (sitting_of(state, of), sitting_of(state, with));
    let waiting = (0..state.viewports.len()).find(|at| {
        state.comparing(*at).is_some_and(|it| {
            // Only the go fine-tuning from the placement it was asked from: a go begun after
            // Cancel, from elsewhere, does not take another's answer.
            let running = it
                .hand
                .as_ref()
                .is_some_and(|go| go.tuning == Some(Tuning::Running) && go.placement == *from);
            running && (sitting_of(state, &it.of), sitting_of(state, &it.with)) == sittings
        })
    });
    let Some(at) = waiting else {
        return;
    };
    change(state, at, |it| {
        let elsewhere = (of, with) != (&it.of, &it.with);
        let Some(go) = it.hand.as_mut() else {
            return;
        };
        match found {
            Tuned::Confirmed { rigid, fair } => {
                keep_step(go);
                go.placement = rigid;
                go.tuning = Some(Tuning::Confirmed { fair, elsewhere });
            }
            Tuned::Refused => go.tuning = Some(Tuning::Refused),
        }
    });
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
        keep_step(go);
    }
    go.placement = stepped(&go.placement, step);
    go.tuning = None;
}

/// Keep the placement now for Undo, letting go of the oldest past [`MOST_STEPS`].
fn keep_step(go: &mut Adjusting) {
    if go.steps.len() >= MOST_STEPS {
        go.steps.remove(0);
    }
    go.steps.push(go.placement);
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
