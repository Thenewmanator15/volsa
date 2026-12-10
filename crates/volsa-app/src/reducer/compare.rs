//! Comparing two scans in one slice view: begun and ended, the line moved, the scan compared's
//! own window, and what the workers say of the scan compared.

use volsa_core::{SeriesId, WindowLevel};
use volsa_volume::{PRESETS, Rigid};

use crate::action::{Action, Effect};
use crate::compare::{
    CompareAction, Comparing, FitFound, Fitted, HALF, Lining, Readiness, Tuned, TunedPair,
    cannot_be_compared, from_kept, locked_for, one_sitting, pairs_to_fit, sitting_of, to_tune,
    tuned_for, why_not, why_not_switch, with_tuned,
};
use crate::state::AppState;

/// Apply something done to a comparison.
pub(super) fn reduce(state: &mut AppState, action: CompareAction) -> Vec<Effect> {
    match action {
        CompareAction::Start { viewport, with } => return start(state, viewport, with),
        CompareAction::Stop(viewport) => {
            if let Some(shown) = state.viewports.get_mut(viewport) {
                shown.compare = None;
            }
        }
        CompareAction::Line { viewport, at } => change(state, viewport, |it| it.line = at),
        CompareAction::Nudge { viewport, by } => change(state, viewport, |it| it.line += by),
        CompareAction::Flick(viewport) => change(state, viewport, |it| it.line = flicked(it.line)),
        CompareAction::Side { viewport, right } => {
            change(state, viewport, |it| it.right_last = right);
        }
        CompareAction::ToggleFit(viewport) => return toggle_fit(state, viewport),
        CompareAction::NextGuess(viewport) => change(state, viewport, next_guess),
        CompareAction::Hand(action) => return super::by_hand::reduce(state, &action),
        said => return said_of_the_scan(state, said),
    }
    Vec::new()
}

/// What a worker says of the scan compared, and of lining it up.
fn said_of_the_scan(state: &mut AppState, said: CompareAction) -> Vec<Effect> {
    let failed =
        |reason: String| move |it: &mut Comparing| it.ready = Readiness::Failed(reason.clone());
    match said {
        CompareAction::Progress { series, done, of } => of_the_scan(state, &series, |it| {
            if matches!(it.ready, Readiness::Reading { .. }) {
                it.ready = Readiness::Reading { done, of };
            }
        }),
        CompareAction::Ready { series, halved } => {
            of_the_scan(state, &series, |it| it.ready = Readiness::Ready { halved });
            return line_up(state);
        }
        CompareAction::Failed { series, reason } => of_the_scan(state, &series, failed(reason)),
        CompareAction::NoRoom => {
            if let Some(series) = state.compared().map(|(_, it)| it.with.clone()) {
                of_the_scan(state, &series, failed(NO_ROOM.to_owned()));
            }
        }
        CompareAction::Fitting { series, done } => of_the_scan(state, &series, |it| {
            if matches!(it.lining, Lining::Fitting(_)) {
                it.lining = Lining::Fitting(done);
            }
        }),
        CompareAction::Fitted { of, with, found } => {
            let sittings = (sitting_of(state, &of), sitting_of(state, &with));
            let fits = &mut state.besides.fits;
            fits.retain(|kept| kept.sittings != sittings);
            let found_on = (of, with);
            fits.push(Fitted {
                sittings,
                found_on,
                found,
            });
            return line_up(state);
        }
        CompareAction::PairTuned {
            of,
            with,
            from,
            found,
        } => take_tuned(state, (of, with), from, found),
        _ => {}
    }
    Vec::new()
}

/// Show the next of Volsa's guesses, shown with the switch on, round to the best after the last.
fn next_guess(it: &mut Comparing) {
    if let (Lining::Guessed { guesses, at, .. }, true) = (&mut it.lining, it.fit_on) {
        *at = (*at + 1) % guesses.len().max(1);
    }
}

/// Switch the lining up off, or on. Switched on where the two dates could not be lined up, it
/// is tried again: the fit that failed is forgotten.
fn toggle_fit(state: &mut AppState, viewport: usize) -> Vec<Effect> {
    if why_not_switch(state, viewport).is_some() {
        return Vec::new();
    }
    change(state, viewport, |it| it.fit_on = !it.fit_on);
    let again = state
        .comparing(viewport)
        .filter(|it| it.fit_on && it.lining == Lining::Failed)
        .map(|it| (sitting_of(state, &it.of), sitting_of(state, &it.with)));
    if let Some(sittings) = again {
        state.besides.fits.retain(|kept| kept.sittings != sittings);
        change(state, viewport, |it| it.lining = Lining::Unfitted);
    }
    line_up(state)
}

/// Line the two scans of the comparison up where the person wants them lined up and the scan
/// compared is ready: with the fit kept for their two sittings, if there is one, and otherwise
/// by asking a worker for one, found on the two sittings' scans most alike.
pub(super) fn line_up(state: &mut AppState) -> Vec<Effect> {
    let Some((at, it)) = state.compared() else {
        return Vec::new();
    };
    let ready = matches!(it.ready, Readiness::Ready { .. });
    let waiting = matches!(it.lining, Lining::Unfitted | Lining::Fitting(_));
    if !it.fit_on || !ready || !waiting {
        return Vec::new();
    }
    let sittings = (sitting_of(state, &it.of), sitting_of(state, &it.with));
    if let Some(by_hand) = locked_for(state, &sittings) {
        // A lock wins over Volsa's line-up, and nothing is asked of the workers.
        change(state, at, |it| it.lining = Lining::ByHand(by_hand));
        return Vec::new();
    }
    let kept = state
        .besides
        .fits
        .iter()
        .find(|kept| kept.sittings == sittings);
    let shown = (it.of.clone(), it.with.clone());
    let (lining, effects) = match kept {
        Some(kept) => kept_lining(state, kept, (&shown.0, &shown.1)),
        None if it.lining == Lining::Unfitted => {
            let pairs = pairs_to_fit(state, &shown.0, &shown.1);
            if pairs.is_empty() {
                // Nothing to line the two dates up on: said at once, and kept as a fit that
                // failed until the person asks again.
                let found = FitFound::Failed;
                let kept = Fitted {
                    sittings,
                    found_on: shown,
                    found,
                };
                state.besides.fits.push(kept);
                (Lining::Failed, Vec::new())
            } else {
                (Lining::Fitting(0.0), vec![Effect::FitSecond { pairs }])
            }
        }
        None => return Vec::new(),
    };
    change(state, at, |it| it.lining = lining);
    effects
}

/// The lining up with the fit kept for the two dates: fine-tuned on the two scans shown where
/// they are to be (see [`to_tune`]), once that is done, and asked of a worker where it is not
/// yet, the dates' fit shown meanwhile.
fn kept_lining(
    state: &AppState,
    kept: &Fitted,
    shown: (&SeriesId, &SeriesId),
) -> (Lining, Vec<Effect>) {
    let lining = from_kept(kept, shown);
    let Some(start) = to_tune(state, kept, shown) else {
        return (lining, Vec::new());
    };
    if let Some(found) = tuned_for(state, shown, &start) {
        return (with_tuned(&lining, found), Vec::new());
    }
    let (of, with) = (shown.0.clone(), shown.1.clone());
    (lining, vec![Effect::TunePair { of, with, start }])
}

/// What a worker found when it fine-tuned the dates' fit `from` on two scans: kept while the
/// export is open, and swapped in where the two are shown lined up by that fit still.
fn take_tuned(state: &mut AppState, pair: (SeriesId, SeriesId), from: Rigid, found: Tuned) {
    for shown in &mut state.viewports {
        let Some(it) = shown.compare.as_deref_mut() else {
            continue;
        };
        let by_that_fit = matches!(it.lining, Lining::Fitted(lined) if lined.rigid == from);
        if by_that_fit && (&it.of, &it.with) == (&pair.0, &pair.1) {
            it.lining = with_tuned(&it.lining, found);
        }
    }
    let tuned = &mut state.besides.tuned;
    tuned.retain(|kept| (&kept.pair, kept.from) != (&pair, from));
    tuned.push(TunedPair { pair, from, found });
}

/// What is said when the graphics card has no room for the scan compared.
pub(crate) const NO_ROOM: &str =
    "There is no room on this graphics card for a second scan beside the one shown.";

/// Begin comparing the scan viewport `at` shows with `with`. Any other comparison ends: one
/// scan at a time is compared. The scan compared is built for the card, and its middle slice
/// decoded, which gives its first window.
fn start(state: &mut AppState, at: usize, with: SeriesId) -> Vec<Effect> {
    if why_not(state, at).is_some() {
        return Vec::new();
    }
    let Some(listed) = state.series(&with) else {
        return Vec::new();
    };
    let middle = listed.slices.len() / 2;
    let of = state
        .viewports
        .get(at)
        .and_then(|shown| shown.series.clone());
    let Some(of) = of.filter(|of| *of != with && cannot_be_compared(&listed.info).is_none()) else {
        return Vec::new();
    };
    let same_sitting = one_sitting(state, &of, &with);
    for shown in &mut state.viewports {
        shown.compare = None;
    }
    let comparing = Comparing {
        of,
        with: with.clone(),
        wl: WindowLevel::new(0.0, 1.0),
        wl_pending: true,
        line: HALF,
        right_last: false,
        same_sitting,
        // Two scans of one sitting are shown as scanned until the person asks for more.
        fit_on: !same_sitting,
        lining: Lining::Unfitted,
        ready: Readiness::Reading { done: 0, of: 0 },
        hand: None,
    };
    if let Some(shown) = state.viewports.get_mut(at) {
        shown.compare = Some(Box::new(comparing));
    }
    let frames = Effect::RequestFrames {
        series: with.clone(),
        around: middle,
    };
    vec![Effect::BuildSecond { series: with }, frames]
}

/// Where the line goes next for the key that flicks: all of the scan shown (the line at the
/// right edge), then all of the scan compared, then half and half.
fn flicked(line: f32) -> f32 {
    if line >= 1.0 {
        0.0
    } else if line <= 0.0 {
        HALF
    } else {
        1.0
    }
}

/// Change the comparison viewport `at` shows, keeping the line within the view.
fn change(state: &mut AppState, at: usize, how: impl FnOnce(&mut Comparing)) {
    let comparing = state
        .viewports
        .get_mut(at)
        .and_then(|shown| shown.compare.as_deref_mut());
    if let Some(comparing) = comparing {
        how(comparing);
        comparing.line = comparing.line.clamp(0.0, 1.0);
    }
}

/// Change the comparison of the scan `series`, if one compares it.
fn of_the_scan(state: &mut AppState, series: &SeriesId, how: impl Fn(&mut Comparing)) {
    for shown in &mut state.viewports {
        if let Some(comparing) = shown.compare.as_deref_mut().filter(|it| it.with == *series) {
            how(comparing);
        }
    }
}

/// Whether a window action is the scan compared's: its viewport compares two scans, and the
/// person last pointed right of the line.
pub(super) fn is_its_window(state: &AppState, action: &Action) -> bool {
    let (Action::AdjustWindow { viewport, .. }
    | Action::SetWindow { viewport, .. }
    | Action::ApplyPreset { viewport, .. }) = action
    else {
        return false;
    };
    state
        .comparing(*viewport)
        .is_some_and(|comparing| comparing.right_last)
}

/// Change the window of the scan compared, as the same action changes a viewport's.
pub(super) fn window(state: &mut AppState, action: &Action) {
    let (Action::AdjustWindow { viewport, .. }
    | Action::SetWindow { viewport, .. }
    | Action::ApplyPreset { viewport, .. }) = *action
    else {
        return;
    };
    let Some(comparing) = state.comparing(viewport) else {
        return;
    };
    let middle = state
        .series(&comparing.with)
        .map(|listed| listed.slices.len() / 2);
    let presets = middle.and_then(|middle| state.windows.get(&(comparing.with.clone(), middle)));
    let presets = presets.copied();
    change(state, viewport, |it| {
        let wl = match *action {
            Action::AdjustWindow {
                d_center, d_width, ..
            } => WindowLevel::new(it.wl.center + d_center, it.wl.width + d_width),
            Action::SetWindow { wl, .. } => wl,
            Action::ApplyPreset { preset, .. } if preset < PRESETS.len() => {
                match presets.and_then(|all| all.get(preset).copied()) {
                    Some(wl) => wl,
                    None => return,
                }
            }
            _ => return,
        };
        it.wl = wl;
        it.wl_pending = false;
    });
}

/// After every action: a comparison ends when its view shows another scan, or the scene,
/// which holds the scan shown on the card, has moved to another; the scan compared is let go
/// of when no comparison is left; and its window is Volsa's choice until its middle slice is
/// decoded. Whether the scan compared is to be let go of.
pub(super) fn keep(state: &mut AppState, before: Option<&SeriesId>) -> Vec<Effect> {
    let scene = state.scene.series.clone();
    for shown in &mut state.viewports {
        let gone = shown.compare.as_ref().is_some_and(|it| {
            shown.series.as_ref() != Some(&it.of) || scene.as_ref() != Some(&it.of)
        });
        if gone {
            shown.compare = None;
        }
    }
    let windows = &state.windows;
    let index = state.index.as_ref();
    for shown in &mut state.viewports {
        let Some(comparing) = shown.compare.as_deref_mut().filter(|it| it.wl_pending) else {
            continue;
        };
        let listed =
            index.and_then(|index| index.series.iter().find(|s| s.info.id == comparing.with));
        let middle = listed.map_or(0, |listed| listed.slices.len() / 2);
        if let Some([automatic, ..]) = windows.get(&(comparing.with.clone(), middle)) {
            comparing.wl = *automatic;
            comparing.wl_pending = false;
        }
    }
    let now = state.compared().map(|(_, it)| it.with.clone());
    if before.is_some() && now.is_none() {
        vec![Effect::DropSecond]
    } else {
        Vec::new()
    }
}
