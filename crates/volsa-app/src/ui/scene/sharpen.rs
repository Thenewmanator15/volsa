//! A lit view sharpening while it is still. Each picture of a still view moves its lines by
//! a different fixed amount; the graphics device averages them, and the picture shown is the
//! average. This keeps count: which picture is drawn next, when the count starts again, and
//! when there are no more to draw, so that nothing is asked to be drawn again.

use std::time::Duration;

use egui_wgpu::RenderState;
use volsa_render::{LIT_PICTURES, Light, Lit, SceneParams, drawn_lit};

use super::gpu::SceneGpu;
use super::pace::{MOVING_BUDGET, moving_quality};
use super::{quality, until_full_quality};

/// What a still view is drawn from: the scene, the size it is laid out at and its picture's
/// size in pixels. Any change to these starts the pictures again from the first.
type Still = (SceneParams, [f32; 2], [u32; 2]);

/// The count of a still, lit view's pictures.
#[derive(Debug, Default)]
pub struct Sharpening {
    /// The view being sharpened, and how many of its pictures have been drawn.
    of: Option<Still>,
    drawn: u32,
    /// Whether a lit view is still moving, or still has pictures to draw.
    unfinished: bool,
}

impl Sharpening {
    /// The scene to draw now, given the scene as it would be drawn in full. A scene that
    /// is not lit is left as it is. A moving one is the first picture alone, `rough` or
    /// not. A still one is the next of its pictures, counted from the first again when the
    /// scene, `laid_out` (its size, and its picture's in pixels) or the picture on the
    /// device (`has_picture` says whether there is one) is not what was being sharpened;
    /// once the last has been drawn it stays the last, which asks for nothing new.
    pub fn next(
        &mut self,
        scene: SceneParams,
        (viewport, pixels): ([f32; 2], [u32; 2]),
        moving: Option<bool>,
        has_picture: bool,
    ) -> SceneParams {
        if drawn_lit(&scene).is_none() {
            self.unfinished = false;
            self.of = None;
            return scene;
        }
        let pictured = |picture, rough| Light::Lit(Lit { picture, rough });
        if let Some(rough) = moving {
            self.unfinished = true;
            self.of = None;
            let light = pictured(0, rough);
            return SceneParams { light, ..scene };
        }
        let first = pictured(0, false);
        let still = (
            SceneParams {
                light: first,
                ..scene
            },
            viewport,
            pixels,
        );
        if self.of.as_ref() != Some(&still) || !has_picture {
            self.drawn = 0;
        }
        let picture = self.drawn.min(LIT_PICTURES - 1);
        self.drawn = (self.drawn + 1).min(LIT_PICTURES);
        self.unfinished = self.drawn < LIT_PICTURES;
        let (scene, _, _) = self.of.insert(still);
        SceneParams {
            light: pictured(picture, false),
            ..scene.clone()
        }
    }

    /// Draw the scene on the device as it is to be drawn now, see [`Sharpening::next`], and
    /// ask the window to draw again while a still, lit view has pictures yet to draw. Gives
    /// the name the interface shows the picture by, and the scene as it was drawn.
    pub fn draw(
        &mut self,
        (gpu, render, ctx): (&mut SceneGpu, &RenderState, &egui::Context),
        scene: SceneParams,
        laid_out: ([f32; 2], [u32; 2]),
        moving: Option<bool>,
    ) -> (egui::TextureId, SceneParams) {
        let scene = self.next(scene, laid_out, moving, gpu.has_picture());
        let (viewport, pixels) = laid_out;
        let picture = gpu.draw(render, &scene, viewport, pixels);
        if self.wants_more() {
            ctx.request_repaint();
        }
        (picture, scene)
    }

    /// Whether a lit view has yet to sharpen: it is moving, or has come to rest and has
    /// pictures yet to draw. A picture of the window waits for this to end.
    pub fn is_unfinished(&self) -> bool {
        self.unfinished
    }

    /// Whether there are pictures of the still view yet to draw: the window is asked to
    /// draw again while there are, and not once the last is drawn.
    pub fn wants_more(&self) -> bool {
        self.of.is_some() && self.drawn < LIT_PICTURES
    }
}

/// The share of the time a lit picture takes that one with rough shadows takes, on the two
/// devices measured (`docs/measurements/2026-12-02-lit-3d.md`): the larger of the two.
const ROUGH_SHARE: f32 = 0.8;
/// The longest the device may take over one picture of a still, lit view while it sharpens:
/// a sixtieth of a second, so that the window answers meanwhile.
pub const STILL_BUDGET: Duration = Duration::from_millis(16);

/// How finely a scene is drawn now, and whether it is moving: `None` for a still one, and
/// otherwise whether the shadows of a lit one are drawn roughly. `since_moved` is how long
/// ago it last changed and `full_took` how long the device took over the last picture of
/// its kind it drew in full, if it has drawn one.
///
/// A scene that is not lit is paced as it always was: [`quality`] chooses, by the same
/// times. A moving, lit one is drawn in full with its shadows in full if the device draws
/// that within the moving budget; if not, with rough shadows, and only if that does not
/// keep up either, smaller. A still, lit one is drawn 48 times over, so each picture is
/// drawn as finely as fits [`STILL_BUDGET`]: in full on a device that keeps up, and smaller
/// on one that does not. Until one has been timed it is drawn in full, which times it.
pub fn paced(
    scene: &SceneParams,
    since_moved: Duration,
    full_took: Option<Duration>,
) -> (f32, Option<bool>) {
    let moving = until_full_quality(since_moved).is_some();
    if drawn_lit(scene).is_none() {
        return (quality(since_moved, full_took), moving.then_some(false));
    }
    match (moving, full_took) {
        (true, Some(full)) if full <= MOVING_BUDGET => (1.0, Some(false)),
        (true, full) => {
            let rough = full.map(|full| full.mul_f32(ROUGH_SHARE));
            (moving_quality(rough), Some(true))
        }
        (false, None) => (1.0, None),
        (false, Some(full)) => {
            // The finest way that fits the still budget is the finest that fits the moving
            // one in a time as much shorter as the budget is.
            let share = MOVING_BUDGET.as_secs_f32() / STILL_BUDGET.as_secs_f32();
            (moving_quality(Some(full.mul_f32(share))), None)
        }
    }
}

#[cfg(test)]
mod pace_tests;
#[cfg(test)]
mod tests;
