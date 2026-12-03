//! The 3D scene: its looks, the sides the patient is seen from, the cuts, the slice drawn in
//! it, saving the view, and saving it as a picture or a turntable.

use egui::Key;
use volsa_render::{Look, MAX_CUTS, NamedView};

use super::super::{Command, Does, Place, Request, Tab, Why};
use super::pictures::no_3d_view;
use super::{PLAIN, alone};
use crate::action::Action;
use crate::action::CutAction;
use crate::labels::{look_drawn, on_this_series};
use crate::scene::SceneStatus;
use crate::state::AppState;
use crate::ui::scene::export;
use crate::ui::tabs::{LOOKS, PARTS_HINT, PARTS_NEED_LABELS, VIEWS};
use crate::views::ViewsAction;

/// Why the slice shown in 2D cannot be drawn in the scene while it shows the Parts look.
const NO_SLICE_AMONG_PARTS: &str =
    "The slice is a picture of the scan: it is not drawn among the labelled parts.";

/// Why the light cannot be chosen while another look is shown.
const LIGHT_IS_THE_SURFACES: &str =
    "Only the Surface look is lit this way: the other looks are drawn as they always were.";

/// The words each choice of light is found by.
const LIGHT: &[&str] = &["light", "lighting", "shadow", "shadows", "shading"];

/// Why the light cannot be chosen: there is no 3D view, or its look is not the Surface look.
fn no_light(state: &AppState) -> Option<Why> {
    let another = look_drawn(state) != Look::Surface;
    no_3d_view(state).or_else(|| another.then_some(Why::Borrowed(LIGHT_IS_THE_SURFACES)))
}

/// The words each side the patient can be seen from is found by.
const SIDE: &[&str] = &["side", "viewpoint", "orientation", "camera"];

/// The words each button that removes a cut is found by.
const UNCUT: &[&str] = &["remove", "uncut", "cut"];

/// Why there is nothing to save of the scene yet.
fn not_ready(state: &AppState) -> Option<Why> {
    let there = state.scene.status == SceneStatus::Ready;
    (!there).then_some(Why::Borrowed("There is no 3D view to save yet."))
}

/// Why a cut cannot be removed: there are fewer than `cut` cuts.
fn no_cut(state: &AppState, cut: usize, why: &'static str) -> Option<Why> {
    (state.scene.cuts.len() < cut).then_some(Why::Borrowed(why))
}

/// The entries.
pub(super) const COMMANDS: &[Command] = &[
    Command {
        id: "scene.look.surface",
        name: "Show the scan as a surface",
        label: LOOKS[0].1,
        explains: LOOKS[0].2,
        words: &["surface", "solid", "shaded"],
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneLook(Look::Surface))),
        ..PLAIN
    },
    Command {
        id: "scene.look.vr",
        name: "Show the scan by volume rendering",
        label: LOOKS[1].1,
        explains: LOOKS[1].2,
        words: &["vr", "volume rendering", "see-through"],
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneLook(Look::Vr))),
        ..PLAIN
    },
    Command {
        id: "scene.look.mip",
        name: "Show the brightest value along each line of sight",
        label: LOOKS[2].1,
        explains: LOOKS[2].2,
        words: &[
            "mip",
            "maximum intensity projection",
            "brightest",
            "vessels",
        ],
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneLook(Look::Mip))),
        ..PLAIN
    },
    Command {
        id: "scene.look.parts",
        name: "Show the labelled parts as solids",
        label: "Parts",
        explains: PARTS_HINT,
        words: &["parts", "labels", "segmentation", "solids"],
        place: Place::Tab(Tab::Scene),
        why_not: |state| {
            no_3d_view(state)
                .or_else(|| (!on_this_series(state)).then_some(Why::Borrowed(PARTS_NEED_LABELS)))
        },
        does: Does::Act(|_| Some(Action::SceneLook(Look::Parts))),
        ..PLAIN
    },
    Command {
        id: "scene.light.lit",
        name: "Light the surface from the side, with shadows",
        label: "Lit",
        explains: "From the upper left, with soft shadows and darker hollows. Shadows are drawn, not measured",
        words: LIGHT,
        place: Place::Tab(Tab::Scene),
        why_not: no_light,
        does: Does::Act(|_| Some(Action::SceneLit(true))),
        ..PLAIN
    },
    Command {
        id: "scene.light.even",
        name: "Light the surface evenly, with no shadows",
        label: "Even",
        explains: "From the viewer's own eye, as it always was: nothing is drawn that is not in the scan",
        words: LIGHT,
        place: Place::Tab(Tab::Scene),
        why_not: no_light,
        does: Does::Act(|_| Some(Action::SceneLit(false))),
        ..PLAIN
    },
    Command {
        id: "scene.light.switch",
        name: "Switch the light between lit and even",
        label: "Light",
        words: LIGHT,
        key: Some(alone(Key::L, "L")),
        place: Place::Keys,
        why_not: no_light,
        does: Does::Act(|state| Some(Action::SceneLit(!state.scene.lit))),
        ..PLAIN
    },
    Command {
        id: "scene.side.anterior",
        name: VIEWS[0].2,
        label: VIEWS[0].1,
        words: SIDE,
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneView(NamedView::Anterior))),
        ..PLAIN
    },
    Command {
        id: "scene.side.posterior",
        name: VIEWS[1].2,
        label: VIEWS[1].1,
        words: SIDE,
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneView(NamedView::Posterior))),
        ..PLAIN
    },
    Command {
        id: "scene.side.left",
        name: VIEWS[2].2,
        label: VIEWS[2].1,
        words: SIDE,
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneView(NamedView::Left))),
        ..PLAIN
    },
    Command {
        id: "scene.side.right",
        name: VIEWS[3].2,
        label: VIEWS[3].1,
        words: SIDE,
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneView(NamedView::Right))),
        ..PLAIN
    },
    Command {
        id: "scene.side.superior",
        name: VIEWS[4].2,
        label: VIEWS[4].1,
        words: SIDE,
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneView(NamedView::Superior))),
        ..PLAIN
    },
    Command {
        id: "scene.side.inferior",
        name: VIEWS[5].2,
        label: VIEWS[5].1,
        words: SIDE,
        place: Place::Tab(Tab::Scene),
        why_not: no_3d_view,
        does: Does::Act(|_| Some(Action::SceneView(NamedView::Inferior))),
        ..PLAIN
    },
    Command {
        id: "scene.cut",
        name: "Cut the volume open",
        label: "Cut",
        explains: "Straight across the view; drag the cut's handle to move it",
        words: &["cut", "clip", "section", "open"],
        place: Place::Tab(Tab::Scene),
        why_not: |state| {
            let full = state.scene.cuts.len() >= MAX_CUTS;
            no_3d_view(state).or_else(|| full.then_some(Why::Borrowed("Three cuts at most.")))
        },
        does: Does::Act(|_| Some(Action::Cut(CutAction::Add))),
        ..PLAIN
    },
    Command {
        id: "scene.uncut.1",
        name: "Remove cut 1",
        label: "Remove cut 1",
        explains: "Put back what this cut took away",
        words: UNCUT,
        place: Place::Tab(Tab::Scene),
        why_not: |state| no_cut(state, 1, "There is no cut 1."),
        does: Does::Act(|_| Some(Action::Cut(CutAction::Remove { cut: 0 }))),
        ..PLAIN
    },
    Command {
        id: "scene.uncut.2",
        name: "Remove cut 2",
        label: "Remove cut 2",
        explains: "Put back what this cut took away",
        words: UNCUT,
        place: Place::Tab(Tab::Scene),
        why_not: |state| no_cut(state, 2, "There is no cut 2."),
        does: Does::Act(|_| Some(Action::Cut(CutAction::Remove { cut: 1 }))),
        ..PLAIN
    },
    Command {
        id: "scene.uncut.3",
        name: "Remove cut 3",
        label: "Remove cut 3",
        explains: "Put back what this cut took away",
        words: UNCUT,
        place: Place::Tab(Tab::Scene),
        why_not: |state| no_cut(state, 3, "There is no cut 3."),
        does: Does::Act(|_| Some(Action::Cut(CutAction::Remove { cut: 2 }))),
        ..PLAIN
    },
    Command {
        id: "scene.slice",
        // Short, so that search lists it among the actions on slices, which are many.
        name: "Draw the slice in the 3D view",
        label: "Slice in 3D",
        explains: "The slice shown in 2D, where it lies in the volume",
        words: &["slice", "plane", "2D", "inside"],
        place: Place::Tab(Tab::Scene),
        why_not: |state| {
            let among_parts = look_drawn(state) == Look::Parts;
            no_3d_view(state).or_else(|| among_parts.then_some(Why::Borrowed(NO_SLICE_AMONG_PARTS)))
        },
        does: Does::Act(|state| Some(Action::ShowSliceInScene(!state.scene.slice_shown))),
        ..PLAIN
    },
    Command {
        // The views menu saves under the name typed beside the button; from anywhere else the
        // view is saved under a name of Volsa's choosing.
        id: "scene.view.save",
        name: "Save this view of the 3D scene",
        label: "Save this view",
        explains: "Keep where the scene is seen from, its look, its window and its cuts",
        words: &["bookmark", "remember", "camera", "views"],
        place: Place::Tab(Tab::Scene),
        why_not: not_ready,
        does: Does::Act(|_| {
            let name = String::new();
            Some(Action::Views(ViewsAction::Save { name }))
        }),
        ..PLAIN
    },
    Command {
        id: "scene.save.picture",
        name: "Save the 3D view as a picture",
        label: "Save picture…",
        explains: "The 3D view as it is now, as a PNG file",
        words: &["png", "screenshot", "image", "export"],
        place: Place::Tab(Tab::Scene),
        why_not: not_ready,
        does: Does::Ask(Request::SaveScene(export::Asked::Picture)),
        ..PLAIN
    },
    Command {
        id: "scene.save.turntable",
        name: "Save a turntable of the 3D view",
        label: "Save turntable…",
        explains: "The 3D view going once round the patient, as an animated GIF",
        words: &["gif", "animation", "spin", "rotate", "export"],
        place: Place::Tab(Tab::Scene),
        why_not: not_ready,
        does: Does::Ask(Request::SaveScene(export::Asked::Turntable)),
        ..PLAIN
    },
];
