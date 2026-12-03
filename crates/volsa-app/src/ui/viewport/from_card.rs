//! A slice drawn from the scan's volume where the graphics card already holds it, as the plane
//! views draw theirs: no slice is decoded, copied or uploaded to show it, so stepping through
//! the slices, or playing them, costs a few numbers a frame. Only when the volume on the card
//! is the scan shown, whole: a scan in colour, of several volumes, halved to fit the card, or
//! another series than the scene's is drawn from its own slices as before.
//!
//! A view that compares two scans is drawn this way too, with the scan compared right of the
//! line, read on the card through its own placement: nothing is resampled here.

use egui_wgpu::RenderState;
use volsa_core::{Patient, Point, Voxel};
use volsa_render::SecondLayer;

use super::{Pane, Slices, pixel_aspect};
use crate::labels::on_study;
use crate::ui::planes::PlaneGpu;

/// Draw the slice viewport `pane` shows from the scene's volume on the card, with the labels
/// open drawn over it when they are of its study, and the scan it compares with beside it.
/// False, with nothing drawn, when it cannot be drawn so.
pub(super) fn draw(
    ui: &egui::Ui,
    pane: &Pane<'_>,
    slices: &Slices<'_>,
    pipeline: &PlaneGpu,
    render: &RenderState,
) -> bool {
    let state = pane.state;
    let Some(view) = state.viewports.get(pane.at) else {
        return false;
    };
    let (Some(series), Some(volume)) = (view.series.as_ref(), slices.volume) else {
        return false;
    };
    let Some((info, _)) = pane.series() else {
        return false;
    };
    let one_grey_volume = !info.colour && info.set.is_none();
    if state.scene.series.as_ref() != Some(series) || !one_grey_volume {
        return false;
    }
    let Ok(slices_in) = u32::try_from(state.slices_in(pane.at)) else {
        return false;
    };
    let Some((corner, sides)) = picture_in_patient(pane) else {
        return false;
    };
    let image = [info.cols, info.rows];
    let labels = slices.labels.filter(|_| on_study(state, series));
    pipeline.labels(labels, state.labels.overlay);
    pipeline.compare(second_layer(pane, slices));
    let [cols, rows] = image;
    pipeline.draw_slice(
        (ui, pane.cell),
        (render, volume),
        [cols, rows, slices_in],
        (corner, sides),
        (view.wl, state.colour_in(pane.at)),
    )
}

/// Where the picture of `pane` lies in the patient: the point its cell's top-left corner shows,
/// and how far in the patient one screen point along x and along y moves, through the image
/// the 2D view lays out at the depth of the slice. `None` when the view shows no slice placed
/// in the patient.
pub(super) fn picture_in_patient(pane: &Pane<'_>) -> Option<(Point<Patient>, [[f64; 3]; 2])> {
    let state = pane.state;
    let view = state.viewports.get(pane.at)?;
    let (info, _) = pane.series()?;
    let place = info.voxel_to_patient.as_ref()?;
    let depth = u32::try_from(view.slice).ok()?;
    let image = [info.cols, info.rows];
    let size = [pane.cell.width(), pane.cell.height()];
    let to_screen = pane
        .shown
        .image_to_screen(image, size, pixel_aspect(state, pane.at));
    let to_image = to_screen.inverse()?;
    let at = |x: f64, y: f64| {
        let pixel = to_image.apply(Point::new(x, y, 0.0));
        place.apply(Point::<Voxel>::new(pixel.x, pixel.y, f64::from(depth)))
    };
    let corner = at(0.0, 0.0);
    let step = |to: Point<Patient>| [to.x - corner.x, to.y - corner.y, to.z - corner.z];
    Some((corner, [step(at(1.0, 0.0)), step(at(0.0, 1.0))]))
}

/// The scan this view compares with, as the card holds it, and how it is drawn: `None` when
/// the view compares nothing, or the scan compared is not yet whole on the card.
fn second_layer<'a>(
    pane: &Pane<'_>,
    slices: &Slices<'a>,
) -> Option<(&'a volsa_render::SecondOnCard, SecondLayer)> {
    let state = pane.state;
    let comparing = state.comparing(pane.at)?;
    let second = slices.compared?;
    let layer = SecondLayer {
        lined_up: comparing.lined_up(),
        window: comparing.wl,
        colour: state.colours.of(&comparing.with),
        line: comparing.line,
    };
    Some((second, layer))
}
