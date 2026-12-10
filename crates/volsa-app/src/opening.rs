//! An export while it is being opened: that it is, the series shown before it has been read
//! through, and what a worker reports of the opening besides the index.

use volsa_core::SeriesId;

use crate::action::{Action, DocumentAction};
use crate::compare::CompareAction;
use crate::labelling::LabellingAction;
use crate::plugins::PluginAction;
use crate::surface::SurfaceAction;
use crate::views::ViewsAction;

/// The opening of an export, from when it is asked for until it has been read through.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Opening {
    /// Whether an export is being read: from when it is asked for until its index is
    /// finished, or it turns out that it cannot be opened.
    pub underway: bool,
    /// The series that was read first, whole, and can be shown while the rest is read. `None`
    /// once the export has been read through, and when the series turned out to hold more.
    pub read_first: Option<SeriesId>,
    /// Whether the first viewport shows that series as Volsa opened it, and the person has
    /// done nothing since to what is shown. Only then may it give way, when the export has
    /// been read through, to a more detailed series or to the one shown last time.
    pub untouched: bool,
}

/// What a worker reports of an export being opened, besides its index. It is carried by
/// [`Action::Opening`](crate::Action::Opening).
#[derive(Debug, Clone, PartialEq)]
pub enum OpeningAction {
    /// The source could not be opened or holds no images; the message says which.
    Failed(String),
    /// The likely most detailed series has been read whole, ahead of the rest, and its
    /// slices can be read now.
    ReadFirst {
        /// Which export it is of, as [`AppState::opened`](crate::AppState::opened) counts
        /// them: what is said of one that is no longer being opened is ignored.
        opened: u64,
        /// The series.
        series: SeriesId,
    },
    /// The series read first is listed differently now that more has been read: it held
    /// more than was read. Nothing of it can be read until the export has been read through.
    LetGo {
        /// Which export it is of.
        opened: u64,
    },
    /// What has been read so far of an export being added to the one open, its files named
    /// apart from the open export's.
    Added(Box<volsa_dicom::Index>),
    /// The export being added has been read through, and its files can be read.
    AddedAll,
    /// What a worker says of an export's index: how far it has got, that it is finished, or that
    /// it failed. It is taken in as `said` while that export is the one being opened, and
    /// changes nothing once another is.
    Of {
        /// Which export it is of.
        opened: u64,
        /// What is said of it.
        said: Box<Action>,
    },
}

impl Action {
    /// What a worker's report says, without the number of the export it is of.
    #[must_use]
    pub fn said(self) -> Action {
        match self {
            Action::Opening(OpeningAction::Of { said, .. }) => *said,
            other => other,
        }
    }

    /// Whether this is a worker saying an export has been read through, whichever export.
    #[must_use]
    pub fn ends_a_reading(&self) -> bool {
        match self {
            Action::Opening(OpeningAction::Of { said, .. }) => **said == Action::IndexDone,
            other => *other == Action::IndexDone,
        }
    }
}

/// An action as it is to be applied: what a worker said of an export's index, if that export
/// is the `opened`th and so the one being opened, and any other action as it is. `None` for
/// what was said of an export that has been left, which is to change nothing: without this, a
/// report still on its way when another export is opened would be taken for the new one's.
pub(crate) fn of_this_export(opened: u64, action: Action) -> Option<Action> {
    match action {
        Action::Opening(OpeningAction::Of { opened: of, said }) => (of == opened).then_some(*said),
        other => Some(other),
    }
}

/// Whether an action is the person doing something to what is shown: to a viewport, the 3D
/// view, the planes, the measurements, or work begun on the series. The reports of workers
/// and what the window says of itself are not.
pub(crate) fn is_a_touch(action: &Action) -> bool {
    match action {
        Action::Views(views) => !matches!(
            views,
            ViewsAction::Loaded { .. } | ViewsAction::NotStored { .. }
        ),
        Action::Labelling(labelling) => matches!(
            labelling,
            LabellingAction::LabelScan { .. }
                | LabellingAction::ShowKept
                | LabellingAction::FindVeins
                | LabellingAction::MakeSusceptibility
        ),
        Action::Plugins(plugins) => matches!(
            plugins,
            PluginAction::Run { .. } | PluginAction::ConfirmRun | PluginAction::ShowKept(_)
        ),
        Action::Document(document) => matches!(
            document,
            DocumentAction::Open(_) | DocumentAction::OpenAsLabels(_)
        ),
        Action::Surface(surface) => matches!(surface, SurfaceAction::Ask(_)),
        Action::Compare(compare) => !matches!(
            compare,
            CompareAction::Progress { .. }
                | CompareAction::Ready { .. }
                | CompareAction::Failed { .. }
                | CompareAction::NoRoom
                | CompareAction::Fitting { .. }
                | CompareAction::Fitted { .. }
                | CompareAction::PairTuned { .. }
        ),
        other => touches_a_picture(other),
    }
}

/// Whether an action is the person changing which series, slice, view or window a viewport
/// shows, how the viewports are laid out, how the 3D view or a plane is seen, or what is
/// measured.
fn touches_a_picture(action: &Action) -> bool {
    matches!(
        action,
        Action::SelectSeries { .. }
            | Action::Scroll { .. }
            | Action::StepVolume { .. }
            | Action::SetSlice { .. }
            | Action::Zoom { .. }
            | Action::Pan { .. }
            | Action::Flip { .. }
            | Action::Rotate { .. }
            | Action::Fit { .. }
            | Action::ResetView(_)
            | Action::AdjustWindow { .. }
            | Action::SetWindow { .. }
            | Action::ApplyPreset { .. }
            | Action::SetLayout(_)
            | Action::SetActive(_)
            | Action::CineToggle { .. }
            | Action::CineSet { .. }
            | Action::Colour(_)
            | Action::SceneOrbit { .. }
            | Action::ScenePan { .. }
            | Action::SceneZoom { .. }
            | Action::SceneView(_)
            | Action::SceneCentre(_)
            | Action::SceneLook(_)
            | Action::SceneLit(_)
            | Action::Cut(_)
            | Action::SetPosition(_)
            | Action::PlaneScroll { .. }
            | Action::PlaneZoom { .. }
            | Action::PlanePan { .. }
            | Action::PlaneFit(_)
            | Action::OpenLabels { .. }
            | Action::AnnotationAdd(_)
            | Action::AnnotationRemove(_)
            | Action::AnnotationRename { .. }
            | Action::AnnotationsClear
            | Action::Undo
            | Action::Redo
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::CutAction;
    use crate::testing::{THICK_SCAN, id};

    /// Shows BL-09.
    #[test]
    fn what_the_person_does_to_a_picture_is_a_touch_and_what_a_worker_reports_is_not() {
        let viewport = 0;
        let touches = [
            Action::Scroll { viewport, delta: 1 },
            Action::SetActive(0),
            Action::SceneOrbit { by: [3.0, 0.0] },
            Action::Cut(CutAction::Add),
            Action::Undo,
            Action::Views(ViewsAction::Apply(0)),
            Action::Labelling(LabellingAction::LabelScan { held: 0 }),
            Action::Document(DocumentAction::Open("REPORT".to_owned())),
        ];
        for action in touches {
            assert!(is_a_touch(&action), "{action:?}");
        }
        let series = id(THICK_SCAN);
        let reports = [
            Action::IndexDone,
            Action::SceneResized {
                viewport: [640.0, 480.0],
            },
            Action::SceneWanted(true),
            Action::VolumeProgress {
                series: series.clone(),
                done: 1,
                of: 9,
            },
            Action::CineTick { viewport },
            Action::Views(ViewsAction::Loaded {
                series: series.clone(),
                views: Vec::new(),
            }),
            Action::Labelling(LabellingAction::Look),
            Action::Plugins(PluginAction::Look),
            Action::Opening(OpeningAction::ReadFirst { opened: 0, series }),
            Action::TogglePatient,
        ];
        for action in reports {
            assert!(!is_a_touch(&action), "{action:?}");
        }
    }
}
