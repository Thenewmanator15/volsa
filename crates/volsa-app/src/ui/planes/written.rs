//! What is written over a plane's picture: the cross through the position and its letters,
//! the scale bar, the plane's name and place, the notes on what the picture cannot show, and
//! the annotations that lie in the layer shown.

use egui::{Rect, Stroke, Ui};
use volsa_render::PlaneView;
use volsa_volume::{PlaneKind, pitch_along};

use super::{
    LINE, Mark, NOTE_SHARE, ROOM, crosshair, crossing, interpolated_note, panel_note, parts,
    plane_caption, plane_colour, plane_letters, shapes, tools,
};
use crate::annotations::{Annotation, Shape, measured};
use crate::measuring::Scale;
use crate::planes::grid;
use crate::state::AppState;
use crate::ui::pen::{self, Pen};
use crate::ui::{overlay as slice_overlay, theme};

/// Write over a plane's picture: the cross through the position, a letter at each edge, a
/// scale bar, the plane's name and place, and what the picture cannot show. `smooth`: whether
/// it was drawn from the curve through the values; `legend`: where its colours' legend stands.
pub(super) fn written_over(
    ui: &Ui,
    cell: Rect,
    state: &AppState,
    (kind, view, smooth): (PlaneKind, &PlaneView, bool),
    (drawing, legend): (&tools::Drawing, Option<Rect>),
) {
    let pen = Pen::over(ui, cell);
    let size = [cell.width(), cell.height()];
    let on_screen = |[x, y]: [f32; 2]| egui::pos2(cell.left() + x, cell.top() + y);
    if let Some(position) = state.planes.position {
        let cross = crosshair(view, size, position, ROOM);
        let (level, upright) = crossing(kind);
        let lines = [(cross.level, level), (cross.upright, upright)];
        for (lines, other) in lines {
            let stroke = Stroke::new(LINE, plane_colour(other));
            for [from, to] in lines {
                pen.painter
                    .line_segment([on_screen(from), on_screen(to)], stroke);
            }
        }
    }
    let inside = cell.shrink(pen::INSET);
    let letters = pen::letters(&pen, inside, &plane_letters(&view.plane));
    let mut taken = corner_text(&pen, cell, state, (kind, view, smooth));
    taken.extend(letters);
    taken.extend(legend);
    let so_far = drawing.so_far(kind, &view.plane);
    annotations(&pen, cell, (state, view), so_far, &taken);
}

/// Write in the corners of a panel at `cell`: the scale bar, the plane's name and place, and
/// what the picture cannot show. Says where the writing stands, so that measurements are
/// written clear of it. (The value under the pointer, in the top right corner, is clear of
/// them already, in the room kept along the top.)
fn corner_text(
    pen: &Pen,
    cell: Rect,
    state: &AppState,
    (kind, view, smooth): (PlaneKind, &PlaneView, bool),
) -> Vec<Rect> {
    let mut taken = Vec::new();
    let inside = cell.shrink(pen::INSET);
    let mm_per_point = narrowed(view.mm_per_px);
    let longest = cell.width() * (1.0 - NOTE_SHARE) - pen::INSET;
    if let Some((length, label)) = slice_overlay::scale_bar(mm_per_point, longest) {
        // In the corner: the middle of the bottom edge belongs to the cross and its letter.
        taken.push(pen::bar_in_corner(pen, inside, length, &label));
    }
    // In the top left corner, kept clear of the letter at the top.
    let room = inside.width() / 2.0 - pen::LETTER_ROOM;
    let position = state.planes.position.unwrap_or(view.plane.centre);
    let caption = plane_caption(kind, &view.plane, position);
    taken.push(pen.write_in(inside.left_top(), &caption, plane_colour(kind), room));
    let note = grid(state).and_then(|(placement, _)| {
        let pitch = |side| pitch_along(&placement, side);
        let spacing = state.series(state.scene.series.as_ref()?)?.info.spacing_mm;
        interpolated_note(spacing, pitch(view.plane.across)?, pitch(view.plane.down)?)
    });
    let of_labels = parts::drawn(state).then(|| parts::labels_note(state).to_owned());
    let map =
        crate::susceptibility::in_the_scene(state).then(|| crate::susceptibility::NOTE.to_owned());
    let notes: Vec<String> = map
        .into_iter()
        .chain(panel_note(note, smooth))
        .chain(of_labels)
        .collect();
    if let Some(note) = Some(notes.join("\n")).filter(|note| !note.is_empty()) {
        // Kept to its own side of the letter in the middle of the bottom edge.
        taken.push(pen.write_wrapped_up(inside.left_bottom(), &note, room));
    }
    taken
}

/// Draw the annotations that lie in the layer a panel shows, each with its name and what it
/// measures, and then the one being drawn, with what it would measure if finished now. The
/// words are kept clear of the places `taken` by other writing.
fn annotations(
    pen: &Pen,
    cell: Rect,
    (state, view): (&AppState, &PlaneView),
    so_far: Option<Shape>,
    taken: &[Rect],
) {
    let size = [cell.width(), cell.height()];
    let placement = grid(state).map(|(placement, _)| placement);
    let pitch = placement.and_then(|placement| pitch_along(&placement, view.plane.normal()));
    // Half a layer either side, and a hair more for what lies exactly between two.
    let half_layer = pitch.map_or(0.5, |pitch| pitch / 2.0) + 1.0e-6;
    let value = |shape: &Shape, scale| measured(shape, placement.as_ref(), scale).shown();
    let lying_here = |item: &&Annotation| shapes::shown_on(&item.shape, &view.plane, half_layer);
    let mark = |item: &Annotation| Mark {
        drawn: shapes::drawn(&item.shape, view, size),
        colour: theme::ACCENT,
        words: shapes::beside(item, &value(&item.shape, item.scale)),
    };
    let mut marks: Vec<Mark> = state
        .annotations
        .items
        .iter()
        .filter(lying_here)
        .map(mark)
        .collect();
    marks.extend(so_far.map(|shape| Mark {
        drawn: shapes::drawn(&shape, view, size),
        colour: theme::WARNING,
        // The planes are of a volume, which is placed in the patient.
        words: value(&shape, Scale::Patient),
    }));
    shapes::paint_all(pen, (cell, ROOM.top), taken, &marks);
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a scale in millimetres to the point"
)]
fn narrowed(value: f64) -> f32 {
    value as f32
}
