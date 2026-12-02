//! The legend of a picture in colour: a small bar of the map with the values at its two ends,
//! and the map's name, with "inverted" when it is. Every picture shown in anything but plain
//! grey carries one, so that its colours can be read back as values and are never taken for
//! the scan's own greys. The bar's colours are drawn on the graphics card from the colour
//! table itself; the words are written as the rest of a picture's corners are.

use std::sync::{Arc, Mutex, PoisonError};

use egui::{Align2, Color32, Pos2, Rect, Stroke, StrokeKind, pos2};
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, wgpu};
use volsa_core::WindowLevel;
use volsa_render::{Colour, ColourBar};

use super::overlay::window_number;
use super::pen::Pen;
use crate::profile::Unit;

/// How long the bar is drawn at most and at least, and how thick, in points, and the room
/// between it and its words.
const LENGTH: f32 = 96.0;
const SHORTEST: f32 = 40.0;
const THICK: f32 = 8.0;
const GAP: f32 = 5.0;
/// The most of a picture's width the bar takes, so that a narrow picture keeps room for the
/// words in its other corner.
const SHARE: f32 = 0.18;

/// What a picture in colour says of its colours.
#[derive(Debug, Clone, PartialEq)]
pub struct Legend {
    /// How the values are coloured.
    pub colour: Colour,
    /// The value at the low end of the window, as the window's own numbers are written.
    pub low: String,
    /// The value at the high end, with the scan's unit where it has one.
    pub high: String,
    /// The map's name, and "inverted" when it is read backwards.
    pub says: String,
}

/// The legend of a picture coloured as `colour` says through the window `wl`, its values in
/// `unit`. `None` for plain grey, which needs none: that is how a scan is always first shown.
pub fn legend(colour: Colour, wl: WindowLevel, unit: &Unit<'_>) -> Option<Legend> {
    if colour.is_plain_grey() {
        return None;
    }
    let unit = match unit {
        Unit::Hu => " HU".to_owned(),
        Unit::None => String::new(),
        Unit::Named(code) => format!(" {code}"),
    };
    let name = colour.map.name();
    let says = if colour.inverted {
        format!("{name}, inverted")
    } else {
        name.to_owned()
    };
    Some(Legend {
        colour,
        low: window_number(wl.low()),
        high: format!("{}{unit}", window_number(wl.high())),
        says,
    })
}

/// One picture's colour bar on the graphics device.
pub struct BarGpu(Arc<Mutex<ColourBar>>);

impl BarGpu {
    /// A bar drawing into the window's own format, showing nothing yet.
    pub fn new(render: &RenderState) -> Self {
        let bar = ColourBar::of(&render.device, &super::shaders::bar(render));
        Self(Arc::new(Mutex::new(bar)))
    }

    /// Queue the drawing of the bar into `area`, in `colour`.
    fn draw(&self, pen: &Pen, area: Rect, render: &RenderState, colour: Colour) {
        let bar = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        bar.set(&render.queue, colour);
        let draw = DrawBar(Arc::clone(&self.0));
        pen.painter
            .add(egui_wgpu::Callback::new_paint_callback(area, draw));
    }
}

/// Draws a colour bar inside egui's own render pass.
struct DrawBar(Arc<Mutex<ColourBar>>);

impl CallbackTrait for DrawBar {
    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        _resources: &CallbackResources,
    ) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .draw(pass);
    }
}

impl Legend {
    /// Draw the legend with its bottom right corner at `corner`: the value at the low end, the
    /// bar and the value at the high end in a row, and above them what the map is. The bar's
    /// colours are drawn by `gpu` on its device; with none, as in a test with no graphics
    /// device, the bar is left as its outline. Says where the legend stands, for other
    /// writing to keep clear of it.
    pub fn draw(&self, pen: &Pen, corner: Pos2, gpu: Option<(&BarGpu, &RenderState)>) -> Rect {
        let high = pen.write(corner, Align2::RIGHT_BOTTOM, &self.high, &pen.small);
        let right = high.left() - GAP;
        let middle = high.center().y;
        let length = (pen.painter.clip_rect().width() * SHARE).clamp(SHORTEST, LENGTH);
        let bar = Rect::from_min_max(
            pos2(right - length, middle - THICK / 2.0),
            pos2(right, middle + THICK / 2.0),
        );
        if let Some((gpu, render)) = gpu {
            gpu.draw(pen, bar, render, self.colour);
        }
        // A light line round the bar and a dark one round that, so that its dark end shows on
        // a dark picture and its light end on a light one.
        let (dark, light) = (Color32::BLACK, Color32::from_gray(230));
        let outer = (bar.expand(1.0), Stroke::new(1.0, dark));
        for (round, line) in [outer, (bar, Stroke::new(1.0, light))] {
            pen.painter.rect_stroke(round, 0, line, StrokeKind::Outside);
        }
        let beside = pos2(bar.left() - GAP, corner.y);
        let low = pen.write(beside, Align2::RIGHT_BOTTOM, &self.low, &pen.small);
        let above = pos2(corner.x, high.top().min(bar.top()) - 1.0);
        let says = pen.write(above, Align2::RIGHT_BOTTOM, &self.says, &pen.small);
        high.union(bar.expand(2.0)).union(low).union(says)
    }
}

#[cfg(test)]
mod tests;
