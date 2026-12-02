//! Drawing a picture as a window draws one: into a texture that is kept from one picture to
//! the next, handed to the device and not waited for, with nothing read back. For measuring
//! what a window's own thread spends on a picture, and what the device then does.

use egui_wgpu::wgpu;

use super::HeadlessScene;
use crate::averaged::Averaged;
use crate::gpu::TARGET;
use crate::light::drawn_lit;
use crate::scene::SceneParams;

/// What a window keeps for its picture of the scene: the picture, and the average of a lit
/// view's pictures.
pub(super) struct Shown {
    picture: Option<(wgpu::TextureView, [u32; 2])>,
    averaged: Averaged,
}

impl Shown {
    /// Nothing drawn yet.
    pub(super) fn new() -> Self {
        Self {
            picture: None,
            averaged: Averaged::new(TARGET),
        }
    }
}

impl HeadlessScene {
    /// Hand the device one picture of the uploaded volume to draw, `size` (width, height)
    /// pixels large, as a window does in a frame: the scene's numbers, and one pass, or for
    /// a lit picture two, the first into the average of its still view. Nothing is read
    /// back and the device is not waited for; see [`HeadlessScene::settle`].
    pub fn hand_over(&mut self, params: &SceneParams, size: [u32; 2]) {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let [width, height] = size.map(|side| side.max(1));
        if self
            .shown
            .picture
            .as_ref()
            .is_none_or(|(_, of)| *of != size)
        {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("volsa headless picture"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: TARGET,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.shown.picture = Some((view, size));
        }
        let Some((picture, _)) = &self.shown.picture else {
            return;
        };
        let viewport = size.map(|side| side as f32);
        self.pipeline.set_params(queue, params, viewport);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let lit = drawn_lit(params);
        if let Some(lit) = lit {
            let averaged = &mut self.shown.averaged;
            averaged.add(device, &mut encoder, &self.pipeline, lit.picture, size);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("volsa headless"),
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
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if lit.is_some() {
                self.shown.averaged.copy(&mut pass);
            } else {
                self.pipeline.draw(&mut pass);
            }
        }
        queue.submit([encoder.finish()]);
    }
}
