//! Drawing the scene into its picture on the device. A lit picture is drawn into the average
//! of its still view's pictures, and the average copied into the picture shown; any other is
//! drawn straight into it.

use egui_wgpu::{RenderState, wgpu};
use volsa_render::{Averaged, SceneParams, drawn_lit};

use super::SceneGpu;

/// The average of a still view's lit pictures on the device, and, in the tests, how many
/// pictures have been drawn into the scene's picture at all.
pub(super) struct Sharpened {
    averaged: Averaged,
    #[cfg(test)]
    drawn: u32,
}

impl Sharpened {
    /// An average to be copied into pictures of the format given, with nothing in it yet.
    pub(super) fn new(shown: wgpu::TextureFormat) -> Self {
        Self {
            averaged: Averaged::new(shown),
            #[cfg(test)]
            drawn: 0,
        }
    }
}

impl SceneGpu {
    /// Draw the scene into `picture`, which is `pixels` wide and high, clearing it to black
    /// first: the volume, or its preview, or the labelled parts. A lit picture of the volume
    /// is counted into the average of its still view first, as the picture its light says it
    /// is, and the picture shown is copied from that. The average is given up, and its
    /// memory with it, when the picture is not lit. A picture that is `timed` has the start
    /// and end of its pass stamped by the device, where the device does that: of a lit
    /// picture, the pass that draws it into the average, which is where its time goes.
    pub(super) fn draw_into(
        &mut self,
        render: &RenderState,
        encoder: &mut wgpu::CommandEncoder,
        picture: &wgpu::TextureView,
        (params, pixels, as_parts): (&SceneParams, [u32; 2], bool),
        timed: bool,
    ) {
        #[cfg(test)]
        {
            self.sharpened.drawn += 1;
        }
        let lit = drawn_lit(params).filter(|_| !as_parts);
        let stamps = self.timing.stamps().filter(|_| timed);
        let (of_the_average, of_the_picture) = match lit {
            Some(_) => (stamps, None),
            None => (None, stamps),
        };
        if let Some(lit) = lit {
            let preview = self.preview.as_ref().filter(|it| it.has_volume());
            let shown = preview.unwrap_or(&self.pipeline);
            let (averaged, pictures) = (&mut self.sharpened.averaged, (lit.picture, pixels));
            averaged.add_timed(&render.device, encoder, shown, pictures, of_the_average);
        } else {
            self.sharpened.averaged.give_up();
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("volsa scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: picture,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: of_the_picture,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if lit.is_some() {
            self.sharpened.averaged.copy(&mut pass);
        } else if as_parts {
            self.parts.draw(&mut pass);
        } else {
            self.shown().draw(&mut pass);
        }
    }

    /// Build one of the two things a lit picture needs of the device that has not been
    /// built yet: what draws it into the average, then what copies the average into the
    /// picture shown. Each compiles a shader, once; done a piece a frame before a scan is
    /// opened, neither is compiled at its first lit picture. Whether one was built now.
    pub fn light_ahead(&mut self, render: &RenderState) -> bool {
        let device = &render.device;
        self.pipeline.build_lit_ahead(device) || self.sharpened.averaged.build_ahead(device)
    }

    /// Whether both have been built.
    #[cfg(test)]
    pub(in crate::ui::scene) fn is_light_built_ahead(&self) -> bool {
        self.pipeline.is_lit_built_ahead() && self.sharpened.averaged.is_built_ahead()
    }

    /// How many pictures have been drawn into the scene's picture, and how many bytes of the
    /// device's memory the average of lit pictures takes.
    #[cfg(test)]
    pub(in crate::ui::scene) fn drawn_and_averaged(&self) -> (u32, u64) {
        (self.sharpened.drawn, self.sharpened.averaged.bytes())
    }
}

/// Whether a scene's picture is lit from the side: such a picture takes the device longer
/// than an even one, and is timed apart from it.
pub(super) fn lit(params: &SceneParams) -> bool {
    drawn_lit(params).is_some()
}

/// How finely a scene's picture is drawn, as the timing of pictures takes it: a picture
/// with rough shadows is not one drawn in full, however large, and is not timed as one.
pub(super) fn timed_as(params: &SceneParams) -> f32 {
    match drawn_lit(params) {
        Some(lit) if lit.rough => 0.0,
        _ => params.quality,
    }
}
