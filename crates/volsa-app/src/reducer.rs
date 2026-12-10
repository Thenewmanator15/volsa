//! The one place the application's state changes.

use crate::action::{Action, Effect};
use crate::opening::Opening;
use crate::pictures::Pictures;
use crate::planes::Planes;
use crate::state::{AppState, Notice};

mod adding;
mod annotations;
mod by_hand;
mod compare;
mod documents;
mod found;
mod frame;
mod labelling;
mod labels;
mod link;
mod opening;
mod places;
mod planes;
mod plugins;
mod scene;
mod surface;
mod susceptibility;
mod viewport;
mod views;
mod volumes;

#[cfg(test)]
pub(crate) use adding::ALREADY_OPEN;
pub(crate) use adding::why_not as adding_why_not;
#[cfg(test)]
pub(crate) use compare::NO_ROOM as NO_ROOM_TO_COMPARE;
use viewport::settle_window;

/// The key of the notice that counts skipped files.
const SKIPPED: &str = "skipped";
/// The key of the notice that lists the files refused unread, with why.
const REFUSED: &str = "refused";
/// The key of the notice that says a source could not be opened.
const OPENING: &str = "opening";
/// The key of the notice that says saved views could not be written.
const VIEWS: &str = "views";

/// Apply one action to the state and say what work it calls for.
///
/// This is the only code that changes [`AppState`], and it does nothing else: no files, no
/// threads, no clock. Whatever an action refers to that is not there (a viewport, a series, a
/// preset, a notice, a cut) is ignored. After every action the 3D scene is kept on the series
/// the active viewport shows, a run of labelling on the series it was started on, the planes'
/// position inside that scene's volume, the annotations with the series they were made on, and
/// the linked viewports on the position.
pub fn reduce(state: &mut AppState, action: Action) -> Vec<Effect> {
    // What a worker says of an export that has been left changes nothing.
    let Some(action) = crate::opening::of_this_export(state.opened, action) else {
        return Vec::new();
    };
    let indexed = action == Action::IndexDone;
    opening::note_a_touch(state, &action);
    let fit = matches!(action, Action::Fit { .. } | Action::ResetView(_));
    let was = state.scene.series.clone();
    let before = link::Before::of(state, &action);
    let left = places::Before::of(state, &action);
    let smoothed = planes::smoothing(state);
    let compared = state
        .compared()
        .map(|(_, comparing)| comparing.with.clone());
    let mut effects = act(state, action);
    if fit && state.pictures.given(&state.scene.status) == Pictures::Scene {
        // The key that shows the whole slice again shows the whole volume again too, while the
        // 3D view is shown alone.
        scene::refit(state);
    }
    // Indexing may have added slices to a series chosen before it ended; never to the one
    // that was read first, whole, whose volume is left as it is.
    let rebuild = indexed && !opening::scene_is_whole(state);
    effects.extend(if rebuild {
        scene::rebuild(state)
    } else {
        scene::follow(state)
    });
    // A run of labelling, or of a plugin, belongs to the series it was started on.
    effects.extend(labelling::keep(state));
    effects.extend(plugins::keep(state));
    planes::settle(state);
    annotations::settle(state, was.as_ref());
    annotations::awaited(state, &effects);
    effects.extend(places::keep(state, &left));
    effects.extend(link::keep(state, &before));
    effects.extend(planes::keep_curve(state, &smoothed));
    effects.extend(compare::keep(state, compared.as_ref()));
    frame::keep(state);
    effects
}

fn act(state: &mut AppState, action: Action) -> Vec<Effect> {
    match action {
        Action::AddPath(path) => adding::start(state, path),
        Action::OpenPath(_)
        | Action::IndexProgress(_)
        | Action::FrameReady { .. }
        | Action::FrameFailed { .. } => source(state, action),
        Action::IndexDone => opening::done(state),
        Action::Opening(about_the_opening) => opening::reduce(state, about_the_opening),
        Action::SetLayout(_)
        | Action::SetActive(_)
        | Action::ToggleRadiological
        | Action::TogglePatient
        | Action::SetTagFilter(_)
        | Action::DismissNotice(_)
        | Action::Post(_)
        | Action::SetPictures(_) => {
            window(state, action);
            Vec::new()
        }
        // The Parts look has nothing to draw without labels on this series.
        Action::SceneLook(volsa_render::Look::Parts) if !labels::parts_look_allowed(state) => {
            Vec::new()
        }
        Action::SceneResized { .. }
        | Action::SceneOrbit { .. }
        | Action::ScenePan { .. }
        | Action::SceneZoom { .. }
        | Action::SceneView(_)
        | Action::SceneCentre(_)
        | Action::SceneLook(_)
        | Action::SceneLit(_)
        | Action::SceneUploaded { .. }
        | Action::Cut(_)
        | Action::ShowSliceInScene(_)
        | Action::VolumeProgress { .. }
        | Action::PreviewReady { .. }
        | Action::SceneWanted(_)
        | Action::VolumeReady { .. }
        | Action::VolumeFailed { .. } => scene::reduce(state, action),
        Action::Views(about_views) => views::reduce(state, about_views),
        Action::Places(about_places) => places::reduce(state, about_places),
        about_the_planes if planes::concerns(&about_the_planes) => {
            planes::reduce(state, &about_the_planes);
            Vec::new()
        }
        about_annotations if annotations::concerns(&about_annotations) => {
            annotations::reduce(state, about_annotations)
        }
        Action::Labelling(about_labelling) => labelling::reduce(state, about_labelling),
        Action::Compare(about_comparing) => compare::reduce(state, about_comparing),
        Action::Plugins(about_plugins) => plugins::reduce(state, about_plugins),
        Action::Surface(about_surfaces) => surface::reduce(state, about_surfaces),
        Action::ValueRead => Vec::new(),
        about_a_document if documents::concerns(&about_a_document) => {
            documents::reduce(state, about_a_document)
        }
        about_labels if labels::concerns(&about_labels) => labels::reduce(state, about_labels),
        about_a_viewport => viewport::reduce(state, about_a_viewport),
    }
}

/// What opening, indexing and decoding report.
fn source(state: &mut AppState, action: Action) -> Vec<Effect> {
    match action {
        Action::OpenPath(path) => {
            // Labels, and a run of labelling, belong to a study of the export that is being left.
            let labelling = state.labelling.running.is_some();
            let labelled = state.labels.status != crate::labels::LabelsStatus::None;
            let plugin = plugins::stop(state);
            *state = emptied(state);
            let stopped = labelling
                .then_some(Effect::StopLabelling)
                .into_iter()
                .chain(plugin);
            let dropped = labelled.then_some(Effect::DropLabels);
            return stopped
                .into_iter()
                .chain(dropped)
                .chain([Effect::StartIndex(path)])
                .collect();
        }
        Action::IndexProgress(index) => {
            post(state, SKIPPED, found::skipped_notice(&index.skipped));
            post(state, REFUSED, found::refused_notice(&index.refused));
            state.index = Some(index);
            state.index_changes += 1;
        }
        Action::FrameReady {
            series,
            slice,
            windows,
        } => {
            let key = (series, slice);
            state.failed.remove(&key);
            state.windows.insert(key, windows);
            for viewport in &mut state.viewports {
                settle_window(viewport, &state.windows);
            }
        }
        Action::FrameFailed {
            series,
            slice,
            reason,
        } => {
            state.failed.insert((series, slice), reason);
        }
        _ => {}
    }
    Vec::new()
}

/// The state with nothing open: what another path starts from. How the window is arranged
/// and what the person chose to see is kept; everything about the scan is gone.
fn emptied(state: &AppState) -> AppState {
    AppState {
        index_changes: state.index_changes + 1,
        opened: state.opened + 1,
        opening: Opening {
            underway: true,
            ..Opening::default()
        },
        layout: state.layout,
        active: state.active,
        radiological: state.radiological,
        show_patient: state.show_patient,
        pictures: state.pictures,
        scene: scene::emptied(&state.scene),
        planes: Planes {
            linked: state.planes.linked,
            smooth: state.planes.smooth,
            ..Planes::default()
        },
        labels: labels::emptied(&state.labels),
        labelling: labelling::emptied(&state.labelling),
        plugins: plugins::emptied(&state.plugins),
        surfaces: surface::emptied(&state.surfaces),
        ..AppState::default()
    }
}

/// What concerns the window as a whole, not one viewport.
fn window(state: &mut AppState, action: Action) {
    match action {
        Action::SetLayout(layout) => {
            state.layout = layout;
            if state.active >= layout.count() {
                state.active = 0;
            }
        }
        Action::SetActive(viewport) if viewport < state.layout.count() => state.active = viewport,
        Action::ToggleRadiological => state.radiological = !state.radiological,
        Action::TogglePatient => state.show_patient = !state.show_patient,
        Action::SetTagFilter(filter) => state.tag_filter = filter,
        Action::SetPictures(pictures) => state.pictures = pictures,
        Action::Post(notice) => match notice.key {
            Some(key) => post(state, key, Some(notice)),
            None => state.note(notice),
        },
        Action::DismissNotice(at) if at < state.notices.len() => {
            state.notices.remove(at);
        }
        _ => {}
    }
}

/// Replace the notice with this key, or remove it when there is nothing to say.
fn post(state: &mut AppState, key: &'static str, notice: Option<Notice>) {
    state.notices.retain(|notice| notice.key != Some(key));
    state.notices.extend(notice);
}

#[cfg(test)]
mod adding_tests;
#[cfg(test)]
mod annotations_awaited_tests;
#[cfg(test)]
mod annotations_left_tests;
#[cfg(test)]
mod annotations_tests;
#[cfg(test)]
mod colour_tests;
#[cfg(test)]
mod compare_fit_tests;
#[cfg(test)]
mod compare_tests;
#[cfg(test)]
mod documents_tests;
#[cfg(test)]
mod frame_tests;
#[cfg(test)]
mod guess_tests;
#[cfg(test)]
mod hand_tests;
#[cfg(test)]
mod labelling_choices_tests;
#[cfg(test)]
mod labelling_kept_tests;
#[cfg(test)]
mod labelling_result_tests;
#[cfg(test)]
mod labelling_series_tests;
#[cfg(test)]
mod labelling_stale_tests;
#[cfg(test)]
mod labelling_tests;
#[cfg(test)]
mod labelling_words_tests;
#[cfg(test)]
mod labels_open_tests;
#[cfg(test)]
mod labels_tests;
#[cfg(test)]
mod link_tests;
#[cfg(test)]
mod lock_tests;
#[cfg(test)]
mod opening_tests;
#[cfg(test)]
mod pair_tune_tests;
#[cfg(test)]
mod pictures_tests;
#[cfg(test)]
mod places_tests;
#[cfg(test)]
mod planes_tests;
#[cfg(test)]
mod plugin_shown_tests;
#[cfg(test)]
mod plugins_tests;
#[cfg(test)]
mod scene_camera_tests;
#[cfg(test)]
mod scene_preview_tests;
#[cfg(test)]
mod scene_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tune_tests;
#[cfg(test)]
mod viewport_tests;
#[cfg(test)]
mod views_tests;
#[cfg(test)]
mod volumes_tests;
#[cfg(test)]
mod window_tests;
