//! The lit pictures of a still view, averaged on the graphics device. Each picture moves its
//! lines by a different fixed amount, so the average of them is smooth where one alone is
//! speckled, and a shadow's edge is soft. The average is the only memory a lit picture
//! takes: one texture the size of the picture.

use egui_wgpu::wgpu;

use crate::gpu::Gpu;
use crate::light::{Light, Lit};
use crate::scene::SceneParams;
use crate::slice_pipeline::RenderError;
use crate::volume_pipeline::VolumePipeline;
use crate::volume_shader::{FRAGMENT, FRAGMENT_LIT, drawing};

/// The format the pictures are averaged in: 16-bit floats, which have room for the sums
/// that 8 bits have not.
const AVERAGED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// How many bytes a pixel of the average takes.
const BYTES_A_PIXEL: u64 = 8;

/// The average as the device holds it.
struct Held {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    shown_from: wgpu::BindGroup,
    size: [u32; 2],
}

impl Drop for Held {
    /// Give the device its memory back now, not some time later.
    fn drop(&mut self) {
        self.texture.destroy();
    }
}

/// The average of a still view's lit pictures, and what copies it into the picture shown,
/// which has another format. Nothing is held on the device until a lit picture is drawn.
pub struct Averaged {
    /// The format of the picture the average is copied into.
    shown: wgpu::TextureFormat,
    copy: Option<(wgpu::RenderPipeline, wgpu::BindGroupLayout)>,
    held: Option<Held>,
}

impl Averaged {
    /// An average to be copied into pictures of the format given, with nothing in it yet.
    pub fn new(shown: wgpu::TextureFormat) -> Self {
        Self {
            shown,
            copy: None,
            held: None,
        }
    }

    /// Draw the lit picture `volume` was last given the numbers of, and count it into the
    /// average of pictures `size` (width, height) pixels large: for one part in as many as
    /// there then are, `picture` being how many were there before. The first picture, 0,
    /// starts the average afresh.
    pub fn add(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        volume: &VolumePipeline,
        picture: u32,
        size: [u32; 2],
    ) {
        self.add_timed(device, encoder, volume, (picture, size), None);
    }

    /// As [`Averaged::add`], of `picture` among pictures `size` pixels large, with the pass
    /// that draws it given `stamps`, so that a device that stamps its passes says how long
    /// the lit picture took (see [`CardTimer`](crate::CardTimer)).
    pub fn add_timed(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        volume: &VolumePipeline,
        (picture, size): (u32, [u32; 2]),
        stamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let fresh = self.held.as_ref().is_none_or(|held| held.size != size);
        if fresh {
            // The old one goes first, so that the device has its room for the new.
            self.held = None;
            self.held = Some(self.hold(device, size));
        }
        let Some(held) = &self.held else {
            return;
        };
        let first = fresh || picture == 0;
        let load = if first {
            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
        } else {
            wgpu::LoadOp::Load
        };
        let share = if first {
            1.0
        } else {
            1.0 / (f64::from(picture) + 1.0)
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("volsa lit average"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &held.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: stamps,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_blend_constant(wgpu::Color {
            r: share,
            g: share,
            b: share,
            a: share,
        });
        volume.draw_averaging(device, &mut pass);
    }

    /// Copy the average over the whole of the pass's target, which has the format this was
    /// made for and the size of the pictures averaged. Draws nothing while there is no
    /// average.
    pub fn copy(&self, pass: &mut wgpu::RenderPass<'_>) {
        let (Some(held), Some((copy, _))) = (&self.held, &self.copy) else {
            return;
        };
        pass.set_pipeline(copy);
        pass.set_bind_group(0, &held.shown_from, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Give the average up, and its memory back to the device: what is done when the picture
    /// is no longer lit.
    pub fn give_up(&mut self) {
        self.held = None;
    }

    /// Build what copies the average into the picture shown, unless it has been built: a
    /// small shader, compiled once, which is better done before a scan is opened than at
    /// its first lit picture. It holds no texture. Whether it was built here and now.
    pub fn build_ahead(&mut self, device: &wgpu::Device) -> bool {
        let built_before = self.is_built_ahead();
        let shown = self.shown;
        let _ = self.copy.get_or_insert_with(|| copying(device, shown));
        !built_before
    }

    /// Whether what copies the average into the picture shown has been built.
    pub fn is_built_ahead(&self) -> bool {
        self.copy.is_some()
    }

    /// How many bytes of the device's memory the average takes: eight for each pixel of the
    /// picture, and none when no lit picture is drawn.
    pub fn bytes(&self) -> u64 {
        self.held.as_ref().map_or(0, |held| {
            let [wide, high] = held.size.map(u64::from);
            wide * high * BYTES_A_PIXEL
        })
    }

    /// A texture for the average of pictures of this size, and what the copy reads it by.
    fn hold(&mut self, device: &wgpu::Device, [width, height]: [u32; 2]) -> Held {
        let shown = self.shown;
        let (_, layout) = self.copy.get_or_insert_with(|| copying(device, shown));
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("volsa lit average"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: AVERAGED,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let shown_from = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("volsa lit average"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        Held {
            texture,
            view,
            shown_from,
            size: [width, height],
        }
    }
}

impl VolumePipeline {
    /// Draw the uploaded volume over the whole of a pass into the average of lit pictures,
    /// counting for the share the pass's blend constant gives. The pipeline that does so is
    /// made the first time it is wanted. Draws nothing until a volume has been uploaded.
    fn draw_averaging(&self, device: &wgpu::Device, pass: &mut wgpu::RenderPass<'_>) {
        let Some(uploaded) = &self.uploaded else {
            return;
        };
        pass.set_pipeline(self.averaging(device));
        pass.set_bind_group(0, &uploaded.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// What draws a lit picture into the average, made the first time it is asked for.
    pub(crate) fn averaging(&self, device: &wgpu::Device) -> &wgpu::RenderPipeline {
        let (layout, shader) = &self.parts;
        self.averaging
            .get_or_init(|| drawing(device, (layout, shader, FRAGMENT_LIT), counted_in()))
    }

    /// A lit picture of the uploaded volume, read back: the average of every picture of the
    /// still view up to the one `lit` names, drawn one after another. Otherwise as
    /// [`VolumePipeline::picture`].
    pub(crate) fn lit_picture(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        params: &SceneParams,
        lit: Lit,
        viewport: [f32; 2],
        size: [u32; 2],
    ) -> Result<Vec<u8>, RenderError> {
        let gpu = Gpu::on(device, queue);
        gpu.fits(size)?;
        let mut averaged = Averaged::new(crate::gpu::TARGET);
        for picture in 0..=lit.picture {
            let one = SceneParams {
                light: Light::Lit(Lit { picture, ..lit }),
                ..params.clone()
            };
            self.set_params(queue, &one, viewport);
            let mut encoder =
                device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            averaged.add(device, &mut encoder, self, picture, size);
            // Each picture is handed over with its own numbers: the next would write over
            // them.
            queue.submit([encoder.finish()]);
        }
        gpu.picture(size, |pass| averaged.copy(pass))
    }
}

/// How a lit picture is drawn into the average: counted in for the share the pass's blend
/// constant gives, with what is there already keeping the rest.
fn counted_in() -> wgpu::ColorTargetState {
    let shared = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Constant,
        dst_factor: wgpu::BlendFactor::OneMinusConstant,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::ColorTargetState {
        format: AVERAGED,
        blend: Some(wgpu::BlendState {
            color: shared,
            alpha: shared,
        }),
        write_mask: wgpu::ColorWrites::ALL,
    }
}

/// What copies the average into a picture of the format given, and what it reads: the
/// average as a texture.
fn copying(
    device: &wgpu::Device,
    shown: wgpu::TextureFormat,
) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("volsa lit average"),
        source: wgpu::ShaderSource::Wgsl(include_str!("averaged.wgsl").into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("volsa lit average"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        }],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("volsa lit average"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let copy = drawing(device, (&pipeline_layout, &shader, FRAGMENT), shown.into());
    (copy, layout)
}
