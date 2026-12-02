//! The off-screen picture the scene is drawn into, made at the size asked for and shown by
//! the interface under one name however often its size changes.

use egui_wgpu::{RenderState, wgpu};

use super::{FORMAT, Picture, SceneGpu};

impl SceneGpu {
    /// A picture of a new size, under the name the old one had if there was one.
    pub(super) fn picture_of(
        render: &RenderState,
        [width, height]: [u32; 2],
        named: Option<egui::TextureId>,
    ) -> Picture {
        let texture = render.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("volsa scene picture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let smooth = wgpu::FilterMode::Linear;
        let mut renderer = render.renderer.write();
        let id = match named {
            Some(id) => {
                renderer.update_egui_texture_from_wgpu_texture(&render.device, &view, smooth, id);
                id
            }
            None => renderer.register_native_texture(&render.device, &view, smooth),
        };
        Picture {
            view,
            size: [width, height],
            id,
        }
    }
}
