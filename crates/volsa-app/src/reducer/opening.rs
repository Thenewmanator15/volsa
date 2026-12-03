//! Opening an export: the series shown before it has been read through, and what is opened
//! when it has.
//!
//! One rule holds throughout: what Volsa opened by itself gives way only while the person has
//! done nothing to what is shown. A series opened early is replaced once at most, when the
//! export has been read through, and never after a touch.

use volsa_core::{SeriesId, SeriesInfo};
use volsa_dicom::{Index, best_series};

use super::{OPENING, adding, documents, post, viewport};
use crate::action::{Action, DocumentAction, Effect};
use crate::naming::{Group, group_of};
use crate::opening::{Opening, OpeningAction, is_a_touch};
use crate::people::first_of;
use crate::state::{AppState, Notice, NoticeKind, ViewportState};

/// What a worker reports of the export being opened. What is said of an export that is no
/// longer the one being opened is ignored.
pub(super) fn reduce(state: &mut AppState, action: OpeningAction) -> Vec<Effect> {
    match action {
        OpeningAction::Failed(why) if state.besides.added_onto.is_some() => {
            adding::failed(state, why);
        }
        OpeningAction::Added(so_far) => adding::so_far(state, &so_far),
        OpeningAction::AddedAll => return adding::done(state),
        OpeningAction::Failed(why) => {
            let notice = Notice {
                kind: NoticeKind::Error,
                text: why,
                details: Vec::new(),
                key: Some(OPENING),
            };
            post(state, OPENING, Some(notice));
            // Nothing of an export that could not be read through stays on show.
            let_go(state);
            state.opening = Opening::default();
        }
        OpeningAction::ReadFirst { opened, series } if opened == state.opened => {
            return read_first(state, series);
        }
        OpeningAction::LetGo { opened } if opened == state.opened => let_go(state),
        // What is said of an export's index is taken apart before it comes here.
        OpeningAction::ReadFirst { .. }
        | OpeningAction::LetGo { .. }
        | OpeningAction::Of { .. } => {}
    }
    Vec::new()
}

/// Before an action is applied: a touch by the person makes what Volsa opened early theirs.
pub(super) fn note_a_touch(state: &mut AppState, action: &Action) {
    if state.opening.untouched && is_a_touch(action) {
        state.opening.untouched = false;
    }
}

/// A series has been read whole while the rest of the export is still being read. It is
/// shown in the first viewport, as the end of reading shows a series, if that viewport is
/// free and the series is the one that would be opened from what has been read so far.
fn read_first(state: &mut AppState, series: SeriesId) -> Vec<Effect> {
    let listed = state.series(&series).is_some();
    if !state.opening.underway || !listed {
        return Vec::new();
    }
    state.opening.read_first = Some(series.clone());
    let free = state
        .viewports
        .first()
        .is_some_and(|viewport| viewport.series.is_none());
    let chosen = state.index.as_ref().and_then(first_to_open);
    if !free || chosen.is_none_or(|info| info.id != series) {
        return Vec::new();
    }
    state.opening.untouched = true;
    let viewport = 0;
    viewport::reduce(state, Action::SelectSeries { viewport, series })
}

/// The series read first turned out to hold more than was read, or its export could not be
/// read through: no viewport shows it any longer, and nothing worked out for it is kept. The
/// first viewport, if it showed it, is free for what the end of reading opens.
fn let_go(state: &mut AppState) {
    let Some(series) = state.opening.read_first.take() else {
        return;
    };
    state.opening.untouched = false;
    for viewport in &mut state.viewports {
        if viewport.series.as_ref() == Some(&series) {
            *viewport = ViewportState::default();
        }
    }
    state.windows.retain(|(of, _), _| *of != series);
    state.failed.retain(|(of, _), _| *of != series);
}

/// The export has been read through. Thumbnails are asked for first: the request for the
/// whole of the series opened is then the newer one for that series, and is not set aside in
/// favour of its thumbnail.
pub(super) fn done(state: &mut AppState) -> Vec<Effect> {
    let mut effects = vec![Effect::RequestThumbnails];
    effects.extend(shown_again(state));
    effects.extend(open_best(state));
    state.opening.underway = false;
    state.opening.untouched = false;
    effects
}

/// After the action that ends the reading: whether the scene shows the series that was read
/// first, whole, whose volume therefore needs no building again. The opening is over.
pub(super) fn scene_is_whole(state: &mut AppState) -> bool {
    let whole = state.opening.read_first.take();
    whole.is_some() && whole == state.scene.series
}

/// Whether the first viewport shows what Volsa opened early, with nothing done to it since.
pub(super) fn is_own(state: &AppState) -> bool {
    let shown = state
        .viewports
        .first()
        .and_then(|shown| shown.series.as_ref());
    state.opening.untouched && shown.is_some() && shown == state.opening.read_first.as_ref()
}

/// Ask again for the slices of every series a viewport shows. A series chosen while the
/// export was still being read was asked for before there was anything to read it from, and
/// what was asked then was let go of without a word: left at that, its viewport would stay
/// black until the person scrolled it.
fn shown_again(state: &AppState) -> Vec<Effect> {
    let shown = state.viewports.iter().filter_map(|viewport| {
        let series = viewport.series.clone()?;
        let around = viewport.slice;
        Some(Effect::RequestFrames { series, around })
    });
    shown.collect()
}

/// Show the series to open first in the first viewport, unless that viewport is in use: it
/// is free when it shows nothing, and when it shows what Volsa opened early, untouched.
fn open_best(state: &mut AppState) -> Vec<Effect> {
    let shown = state
        .viewports
        .first()
        .and_then(|shown| shown.series.clone());
    let free = shown.is_none() || is_own(state);
    let best = state
        .index
        .as_ref()
        .and_then(first_to_open)
        .map(|info| info.id.clone());
    match best {
        // The early pick was the right one: it stays as it is.
        Some(series) if shown.as_ref() == Some(&series) => Vec::new(),
        Some(series) if free => viewport::reduce(
            state,
            Action::SelectSeries {
                viewport: 0,
                series,
            },
        ),
        // With no series at all, the first document is what there is to show.
        None => {
            let index = state.index.as_ref().filter(|index| index.series.is_empty());
            let first = index.and_then(crate::documents::first);
            let opened = first
                .map(|document| Action::Document(DocumentAction::Open(document.entry.clone())));
            opened.map_or_else(Vec::new, |open| documents::reduce(state, open))
        }
        Some(_) => Vec::new(),
    }
}

/// The series to open first. The scans come first, always: the best of them as the index
/// chooses it, the most detailed of the volumes; with none, the scan of the most pixels, the
/// earlier of two as large; and with no scans at all, the first of the other files as the rail
/// lists them.
fn first_to_open(index: &Index) -> Option<&SeriesInfo> {
    let all = || index.series.iter().map(|series| &series.info);
    let scans = || all().filter(|info| group_of(info) == Group::Scans);
    let best = best_series(index).map(|series| &series.info);
    best.filter(|info| group_of(info) == Group::Scans)
        .or_else(|| scans().rev().max_by_key(|info| info.voxel_count()))
        .or_else(|| first_of(index, Group::Other))
}
