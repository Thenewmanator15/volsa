//! A lit picture drawn to be read back, as one saved to a file is: the average of every
//! picture of a still view up to the one its light names. The pictures can be drawn a few at
//! a time, each handed to the device and not waited for, so that a window that saves one
//! goes on answering between them; only reading the finished average back waits.

use egui_wgpu::wgpu;

use crate::averaged::Averaged;
use crate::gpu::{Gpu, TARGET};
use crate::light::{Light, Lit, drawn_lit};
use crate::scene::SceneParams;
use crate::slice_pipeline::RenderError;
use crate::volume_pipeline::VolumePipeline;

/// A lit picture on its way to being read back: the average so far, and what it is of.
pub struct LitPicture {
    averaged: Averaged,
    scene: SceneParams,
    lit: Lit,
    /// The size the picture is laid out at, which is what the camera measures in, and its
    /// size in pixels.
    viewport: [f32; 2],
    size: [u32; 2],
    /// How many of its pictures have been drawn into the average.
    drawn: u32,
}

impl LitPicture {
    /// The lit picture `scene` asks for, `size` (width, height) pixels large and laid out at
    /// `viewport`, with none of its pictures drawn yet. `None` for a scene the volume shader
    /// does not draw lit, whose picture is one picture and needs none of this.
    pub fn new(scene: &SceneParams, viewport: [f32; 2], size: [u32; 2]) -> Option<Self> {
        Some(Self::of(scene, drawn_lit(scene)?, viewport, size))
    }

    /// As [`LitPicture::new`], of the pictures up to the one `lit` names.
    pub(crate) fn of(scene: &SceneParams, lit: Lit, viewport: [f32; 2], size: [u32; 2]) -> Self {
        Self {
            averaged: Averaged::new(TARGET),
            scene: scene.clone(),
            lit,
            viewport,
            size,
            drawn: 0,
        }
    }

    /// Draw the next of its pictures of the volume `volume` holds into the average, `pictures`
    /// of them at the most, each handed to the device with its own numbers and none waited
    /// for. Whether the last has now been drawn, and the picture can be read. The volume
    /// must be the same one from the first picture to the last.
    ///
    /// # Errors
    ///
    /// [`RenderError::EmptyTarget`] when either side of the picture is zero and
    /// [`RenderError::TooLarge`] when it is more than the device can hold: nothing is drawn.
    pub fn draw_more(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        volume: &mut VolumePipeline,
        pictures: u32,
    ) -> Result<bool, RenderError> {
        Gpu::on(device, queue).fits(self.size)?;
        for _ in 0..pictures {
            if self.is_whole() {
                break;
            }
            let picture = self.drawn;
            let one = SceneParams {
                light: Light::Lit(Lit {
                    picture,
                    ..self.lit
                }),
                ..self.scene.clone()
            };
            volume.set_params(queue, &one, self.viewport);
            let mut encoder =
                device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            self.averaged
                .add(device, &mut encoder, volume, picture, self.size);
            // Each picture is handed over with its own numbers: the next would write over
            // them.
            queue.submit([encoder.finish()]);
            self.drawn += 1;
        }
        Ok(self.is_whole())
    }

    /// Whether every one of its pictures has been drawn into the average.
    pub fn is_whole(&self) -> bool {
        self.drawn > self.lit.picture
    }

    /// The average as it stands, copied into a picture and read back as red, green, blue,
    /// alpha bytes, row by row from the top: the lit picture, once it [is
    /// whole](LitPicture::is_whole). This waits for the device, for one small pass and the
    /// copy.
    ///
    /// # Errors
    ///
    /// As [`VolumePipeline::picture`].
    pub fn read(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Vec<u8>, RenderError> {
        Gpu::on(device, queue).picture(self.size, |pass| self.averaged.copy(pass))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::NamedView;
    use crate::scene::Look;
    use crate::testing::{SIDE, headless_scene, scene_of, stage};

    /// Shows LT-14.
    #[test]
    fn a_lit_picture_drawn_a_few_at_a_time_is_the_one_drawn_all_at_once() {
        let Some(gpu) = headless_scene() else {
            return;
        };
        let (device, queue) = gpu.device();
        let volume = stage();
        let mut pipeline = VolumePipeline::new(&device, TARGET);
        pipeline.upload(&device, &queue, &volume).expect("uploads");
        let scene = SceneParams {
            light: Light::SHARPENED,
            ..scene_of(&volume, NamedView::Anterior, Look::Surface)
        };
        let (viewport, size) = ([SIDE as f32; 2], [SIDE, SIDE]);
        let at_once = pipeline.picture(&device, &queue, &scene, viewport, size);
        let at_once = at_once.expect("draws");
        assert!(at_once.iter().any(|&byte| byte > 0 && byte < 255), "lit");
        let mut picture = LitPicture::new(&scene, viewport, size).expect("a lit scene");
        let mut asked = 1;
        while !picture
            .draw_more((&device, &queue), &mut pipeline, 5)
            .expect("fits")
        {
            assert!(!picture.is_whole());
            asked += 1;
        }
        assert_eq!(asked, 10, "48 pictures, five at a time and the last three");
        let in_parts = picture.read(&device, &queue).expect("reads");
        assert!(in_parts == at_once, "another picture");
        // Asked for more, it draws none: the picture is whole, and stays as it is.
        let more = picture.draw_more((&device, &queue), &mut pipeline, 5);
        assert!(more.expect("fits") && picture.is_whole());
        let again = picture.read(&device, &queue).expect("reads");
        assert!(again == at_once, "another picture");
    }

    /// Shows LT-14.
    #[test]
    fn only_a_lit_scene_has_a_lit_picture_and_one_of_no_size_draws_nothing() {
        let Some(gpu) = headless_scene() else {
            return;
        };
        let (device, queue) = gpu.device();
        let volume = stage();
        let mut pipeline = VolumePipeline::new(&device, TARGET);
        pipeline.upload(&device, &queue, &volume).expect("uploads");
        let lit = SceneParams {
            light: Light::SHARPENED,
            ..scene_of(&volume, NamedView::Anterior, Look::Surface)
        };
        let viewport = [SIDE as f32; 2];
        for (look, light) in [(Look::Surface, Light::Even), (Look::Mip, Light::SHARPENED)] {
            let scene = SceneParams {
                look,
                light,
                ..lit.clone()
            };
            assert!(LitPicture::new(&scene, viewport, [SIDE, SIDE]).is_none());
        }
        let mut empty = LitPicture::new(&lit, viewport, [0, SIDE]).expect("a lit scene");
        let drawn = empty.draw_more((&device, &queue), &mut pipeline, 1);
        assert!(matches!(drawn, Err(RenderError::EmptyTarget)));
        assert!(!empty.is_whole(), "nothing of it was drawn");
    }
}
