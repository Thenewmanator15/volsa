//! The padlock of a locked line-up: drawn right of the line of the top left corner that says who
//! lined the two up, and a button that unlocks it.

use egui::{Align2, Rect, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};

use super::super::{Pane, wipe};
use crate::action::Action;
use crate::compare::{CompareAction, HandAction, Lining};
use crate::ui::pen::{self, Pen};
use crate::ui::symbols::{self, Symbol};
use crate::ui::theme;

/// What a screen reader calls the padlock.
pub(in crate::ui) const UNLOCK: &str = "Unlock the line-up";

/// With the line-up of view `pane` locked and the switch on, draw the padlock beside who lined
/// it up; a click on it unlocks the line-up.
pub(super) fn padlock(ui: &Ui, pane: &Pane<'_>) -> Option<Action> {
    let comparing = pane.state.comparing(pane.at)?;
    if !comparing.fit_on || comparing.hand.is_some() {
        return None;
    }
    if !matches!(comparing.lining, Lining::ByHand(_)) {
        return None;
    }
    let who = comparing.lining_words().into_iter().next()?;
    let [left, _, _] = wipe::corners(pane)?;
    let index = left.iter().position(|line| *line == who)?;
    let pen = Pen::over(ui, pane.cell);
    let inside = pane.cell.shrink(pen::INSET);
    let room = inside.width() / 2.0 - pen::LETTER_ROOM;
    let at = inside.left_top();
    let down_to = pen.lines_rect(at, Align2::LEFT_TOP, left.get(..=index)?, room);
    let line = pen.lines_rect(at, Align2::LEFT_TOP, left.get(index..=index)?, room);
    let side = line.height().max(symbols::SIZE);
    let corner = pos2(inside.left() + line.width() + 4.0, down_to.bottom() - side);
    let rect = Rect::from_min_size(corner, vec2(side, side));
    let id = ui.id().with(("padlock", pane.at));
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, UNLOCK));
    symbols::paint(ui.painter(), rect, Symbol::Padlock, theme::ACCENT);
    let clicked = response.on_hover_text(UNLOCK).clicked();
    clicked.then_some(Action::Compare(CompareAction::Hand(HandAction::Unlock(
        pane.at,
    ))))
}
