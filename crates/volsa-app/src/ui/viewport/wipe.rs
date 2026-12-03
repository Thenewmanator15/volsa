//! A view that compares two scans: the line down the picture and its grip, dragged with the
//! pointer and moved with Alt and the arrow keys, and the words in each top corner that say
//! which scan each side is, of what date, and how the two were lined up.
//!
//! Dragging the line changes one number the card is given; nothing else is done for it here.

use egui::{Color32, Key, Rect, Response, Sense, Stroke, Ui, pos2, vec2};

use super::Pane;
use crate::action::Action;
use crate::annotations::Tool;
use crate::compare::{
    COMPARED, CompareAction, Comparing, GUESS, HALF_DETAIL, HandAction, NEWER, NUDGE, OLDER,
    READING, Readiness, SHOWN, TWO_PEOPLE, study_of, two_people,
};
use crate::naming::plain_name;
use crate::ui::browser::date_in_words;
use crate::ui::overlay::window_number;
use crate::ui::theme;

/// How wide the strip that takes the line's drag is, in points.
const GRIP_WIDTH: f32 = 14.0;
/// The radius of the round grip in the middle of the line, in points.
const GRIP_RADIUS: f32 = 7.0;

/// The words of the top two corners while viewport `pane` compares two scans, the scan shown
/// on the left and the scan compared on the right, and the window numbers of the bottom right
/// corner. `None` when it compares nothing.
pub(super) fn corners(pane: &Pane<'_>) -> Option<[Vec<String>; 3]> {
    let state = pane.state;
    let comparing = state.comparing(pane.at)?;
    let date = |series| study_of(state, series).and_then(|study| study.date.clone());
    let (left_date, right_date) = (date(&comparing.of), date(&comparing.with));
    let (left_label, right_label) = match (&left_date, &right_date) {
        (Some(left), Some(right)) if left < right => (OLDER, NEWER),
        (Some(left), Some(right)) if left > right => (NEWER, OLDER),
        _ => (SHOWN, COMPARED),
    };
    let lines = |label: &str, series, date: Option<String>| {
        let named = state.series(series).map(|listed| plain_name(&listed.info));
        let dated = date.as_deref().and_then(date_in_words);
        let head = match dated {
            Some(dated) => format!("{label}, {dated}"),
            None => label.to_owned(),
        };
        std::iter::once(head).chain(named).collect::<Vec<String>>()
    };
    let mut left = lines(left_label, &comparing.of, left_date);
    left.extend(comparing.lining_words());
    if two_people(state, &comparing.of, &comparing.with) {
        left.push(TWO_PEOPLE.to_owned());
    }
    let mut right = lines(right_label, &comparing.with, right_date);
    right.extend(readiness(comparing));
    Some([left, right, window_lines(pane, comparing)])
}

/// What the right corner says of how far the scan compared has got: being read, held at half
/// detail, or why it cannot be compared.
fn readiness(comparing: &Comparing) -> Option<String> {
    match &comparing.ready {
        Readiness::Reading { done, of } if *of > 0 => Some(format!("{READING}: {done} of {of}")),
        Readiness::Reading { .. } => Some(READING.to_owned()),
        Readiness::Ready { halved } if *halved > 0 => Some(HALF_DETAIL.to_owned()),
        Readiness::Ready { .. } => None,
        Readiness::Failed(why) => Some(why.clone()),
    }
}

/// Draw the line and its grip over a view that compares two scans and is drawn with both, and
/// turn what the pointer and the keys do to it into actions: dragging the line, Alt with the
/// left and right arrows in the active view, Escape with the pointer in the view, and which
/// side the pointer is over.
pub(super) fn line(ui: &Ui, pane: &Pane<'_>, view: &Response, both: bool) -> Vec<Action> {
    let Some(comparing) = pane.state.comparing(pane.at) else {
        return Vec::new();
    };
    let viewport = pane.at;
    let mut actions = Vec::new();
    let cell = pane.cell;
    let x = cell.left() + comparing.line * cell.width();
    if both {
        let strip =
            Rect::from_x_y_ranges(x - GRIP_WIDTH / 2.0..=x + GRIP_WIDTH / 2.0, cell.y_range());
        let grip = ui.interact(strip, ui.id().with(("the line", viewport)), Sense::drag());
        let grip = grip.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if let Some(to) = grip.interact_pointer_pos().filter(|_| grip.dragged()) {
            let at = ((to.x - cell.left()) / cell.width().max(1.0)).clamp(0.0, 1.0);
            actions.push(Action::Compare(CompareAction::Line { viewport, at }));
        }
    }
    if let Some(pointer) = view.hover_pos() {
        let right = pointer.x >= x;
        if right != comparing.right_last {
            actions.push(Action::Compare(CompareAction::Side { viewport, right }));
        }
    }
    actions.extend(keys(ui, pane, view.hovered()));
    actions.extend(super::by_hand::take(ui, pane, view));
    actions
}

/// What the keys do to the comparison in a view: Alt with an arrow moves the line in the active
/// view, and Escape stops comparing when the pointer is in the view and no tool is in hand.
fn keys(ui: &Ui, pane: &Pane<'_>, hovered: bool) -> Vec<Action> {
    let viewport = pane.at;
    let active = pane.state.active == viewport;
    // Alt with an arrow is the line's alone, in the active view: taken, so nothing else
    // steps by it.
    let (left, right) = if active {
        ui.input_mut(|input| {
            let alt = egui::Modifiers::ALT;
            let left = input.consume_key(alt, Key::ArrowLeft);
            (left, input.consume_key(alt, Key::ArrowRight))
        })
    } else {
        (false, false)
    };
    let escape = ui.input(|input| input.key_pressed(Key::Escape));
    let mut actions = Vec::new();
    for (pressed, by) in [(left, -NUDGE), (right, NUDGE)] {
        if pressed && active {
            actions.push(Action::Compare(CompareAction::Nudge { viewport, by }));
        }
    }
    if escape && hovered && pane.state.tool == Tool::Navigate {
        // Lining up by hand, Esc puts the scan back as it was, and the two stay compared.
        let action = if super::by_hand::adjusting(pane.state, viewport) {
            CompareAction::Hand(HandAction::Cancel(viewport))
        } else {
            CompareAction::Stop(viewport)
        };
        actions.push(Action::Compare(action));
    }
    actions
}

/// The line down the picture at `x`, with a shadow either side so that it shows on white and
/// black alike, and its round grip in the middle.
fn draw(ui: &Ui, cell: Rect, x: f32) {
    let painter = ui.painter().with_clip_rect(cell);
    let (top, bottom) = (pos2(x, cell.top()), pos2(x, cell.bottom()));
    painter.line_segment(
        [top, bottom],
        Stroke::new(3.0, Color32::from_black_alpha(160)),
    );
    painter.line_segment([top, bottom], Stroke::new(1.5, theme::ACCENT));
    let middle = grip_at(cell, x);
    painter.circle_filled(middle, GRIP_RADIUS + 1.5, Color32::from_black_alpha(160));
    painter.circle_filled(middle, GRIP_RADIUS, theme::ACCENT);
    let arrow = Stroke::new(1.5, Color32::BLACK);
    for side in [-1.0, 1.0] {
        let tip = middle + vec2(side * 4.0, 0.0);
        let back = middle + vec2(side * 1.0, 0.0);
        painter.line_segment([back + vec2(0.0, -3.0), tip], arrow);
        painter.line_segment([back + vec2(0.0, 3.0), tip], arrow);
    }
}

/// The pointer, if it is over the scan shown: in a view that compares, only left of the line.
/// The value under the pointer is the scan shown's, read in its own place, and nothing is
/// read of the scan compared as if it were the scan shown.
pub(super) fn over_the_shown(pane: &Pane<'_>, pointer: Option<egui::Pos2>) -> Option<egui::Pos2> {
    let Some(comparing) = pane.state.comparing(pane.at) else {
        return pointer;
    };
    let x = pane.cell.left() + comparing.line * pane.cell.width();
    pointer.filter(|pointer| pointer.x < x)
}

/// The window numbers of the bottom right corner while comparing: the scan shown's while all of
/// the picture is the scan shown, the scan compared's while all of it is the scan compared,
/// and both, each named by its side, while the line is in the picture.
fn window_lines(pane: &Pane<'_>, comparing: &Comparing) -> Vec<String> {
    let numbers = |wl: volsa_core::WindowLevel| {
        format!(
            "W {}  L {}",
            window_number(wl.width),
            window_number(wl.center)
        )
    };
    let shown = pane.state.viewports.get(pane.at).map(|view| view.wl);
    let shown = shown.map(numbers).unwrap_or_default();
    let compared = numbers(comparing.wl);
    if comparing.line >= 1.0 {
        vec![shown]
    } else if comparing.line <= 0.0 {
        vec![compared]
    } else {
        vec![format!("Left {shown}"), format!("Right {compared}")]
    }
}

/// Where the grip of a line at `x` is drawn: in the middle of the view's height, and always
/// whole inside it, however near an edge the line is.
pub(super) fn grip_at(cell: Rect, x: f32) -> egui::Pos2 {
    let room = GRIP_RADIUS + 2.0;
    let (left, right) = (cell.left() + room, cell.right() - room);
    pos2(x.clamp(left, right.max(left)), cell.center().y)
}

/// Draw the line of a view that compares two scans, and its grip, under the words written
/// over the picture: drawn before them, so that the letters at the edges, the scale bar and
/// the corners stay readable wherever the line is.
pub(super) fn draw_line(ui: &Ui, pane: &Pane<'_>) {
    if let Some(comparing) = pane.state.comparing(pane.at) {
        let x = pane.cell.left() + comparing.line * pane.cell.width();
        draw(ui, pane.cell, x);
    }
}

/// The value of the scan compared under `pointer`, read in its own place, when the pointer is
/// right of the line: the point of the patient the pixel shows, taken through the lining up
/// to the scan compared's nearest voxel, read by `value_at`. `None` left of the line, off the
/// scan compared, or when it is not there to be read.
pub(super) fn value_of_compared(
    pane: &Pane<'_>,
    value_at: &super::ValueAt<'_>,
    pointer: Option<egui::Pos2>,
) -> Option<f32> {
    let comparing = pane.state.comparing(pane.at)?;
    let pointer = pointer?;
    let x = pane.cell.left() + comparing.line * pane.cell.width();
    if pointer.x < x {
        return None;
    }
    let state = pane.state;
    let view = state.viewports.get(pane.at)?;
    let info = state.shown_info(pane.at)?;
    let other = &state.series(&comparing.with)?.info;
    let size = [pane.cell.width(), pane.cell.height()];
    let aspect = super::pixel_aspect(state, pane.at);
    let image = [info.cols, info.rows];
    let to_image = super::value::screen_to_image(&pane.shown, size, aspect, image)?;
    let at = pointer - pane.cell.min;
    let pixel = to_image.apply(volsa_core::Point::new(
        f64::from(at.x),
        f64::from(at.y),
        0.0,
    ));
    let depth = view.slice as f64;
    let voxel = volsa_core::Point::<volsa_core::Voxel>::new(pixel.x, pixel.y, depth);
    let patient = comparing
        .lined_up()
        .apply(info.voxel_to_patient?.apply(voxel));
    let there = other.voxel_to_patient?.inverse()?.apply(patient);
    let index = |coord: f64, count: u32| {
        let nearest = (coord + 0.5).floor();
        (0.0..f64::from(count))
            .contains(&nearest)
            .then_some(nearest)
    };
    let slices = u32::try_from(other.slices).ok()?;
    let (col, row) = (index(there.x, other.cols)?, index(there.y, other.rows)?);
    let slice = index(there.z, slices)?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked to lie between 0 and the number of voxels first"
    )]
    let place = |coord: f64| coord as usize;
    value_at(&comparing.with, place(slice), (place(col), place(row)))
}

/// The value under `pointer` of the scan it is over: the scan compared's, read in its own
/// place, right of the line (and the pane noted as showing it), and the scan shown's otherwise.
pub(super) fn value_under(
    pane: &mut Pane<'_>,
    value_at: &super::ValueAt<'_>,
    pointer: Option<egui::Pos2>,
) -> Option<f32> {
    let compared = value_of_compared(pane, value_at, pointer);
    pane.of_compared = compared.is_some();
    compared.or_else(|| super::value::under_pointer(pane, value_at, over_the_shown(pane, pointer)))
}

/// What a value of the scan compared is read in, while the pane shows one.
pub(super) fn compared_info<'a>(pane: &Pane<'a>) -> Option<&'a volsa_core::SeriesInfo> {
    let comparing = pane.state.comparing(pane.at).filter(|_| pane.of_compared)?;
    Some(&pane.state.series(&comparing.with)?.info)
}

/// The colour a line of the top left corner is written in: Volsa's best guess, and which guess
/// is shown, in amber; every other line in the pen's own ink.
pub(super) fn ink_of(line: &str) -> Color32 {
    if line == GUESS || line.starts_with("Guess ") {
        theme::WARNING
    } else {
        crate::ui::pen::INK
    }
}
