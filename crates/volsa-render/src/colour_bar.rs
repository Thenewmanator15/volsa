//! A colour bar drawn on the graphics device: one map of the colour table laid from the
//! colour of the window's low end to that of its high end, by a pass of its own that reads
//! the table as the pictures do. Whatever is shown in colour has one beside it, so that the
//! colours can be read back as values.

use std::cell::Cell;

use egui_wgpu::wgpu;

use crate::colour::Colour;
use crate::colour_table::ColourTable;

/// The number of the group the bar's shader binds the colour table as.
const COLOURS: u32 = 1;

/// The compiled shader of the colour bar. Cheap to clone: every part is a handle on what the
/// device holds once.
#[derive(Clone)]
pub struct ColourBarShader {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    colours: ColourTable,
}

impl ColourBarShader {
    /// Compile the shader for drawing into a target of the given format, from `colours`, the
    /// device's colour table.
    pub fn new(device: &wgpu::Device, target: wgpu::TextureFormat, colours: &ColourTable) -> Self {
        let source = ColourTable::reading(COLOURS, include_str!("colour_bar.wgsl"));
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("volsa colour bar"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("volsa colour bar"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("volsa colour bar"),
            bind_group_layouts: &[Some(&layout), Some(colours.layout())],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("volsa colour bar"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(target.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            layout,
            colours: colours.clone(),
        }
    }
}

/// One colour bar. Each picture that can be in colour keeps its own, as each may show another
/// scan; all draw with one shader and read one table.
pub struct ColourBar {
    shader: ColourBarShader,
    params: wgpu::Buffer,
    bound: wgpu::BindGroup,
    /// The numbers last written to the device, so the same are not written again.
    written: Cell<Option<[f32; 4]>>,
}

impl ColourBar {
    /// A bar drawing with `shader`, compiled once for every bar drawn.
    pub fn of(device: &wgpu::Device, shader: &ColourBarShader) -> Self {
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("volsa colour bar parameters"),
            size: size_of::<[f32; 4]>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bound = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("volsa colour bar"),
            layout: &shader.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            }],
        });
        Self {
            shader: shader.clone(),
            params,
            bound,
            written: Cell::new(None),
        }
    }

    /// Show this way of colouring at the next draw: its map, backwards if it is inverted.
    /// Nothing is written to the device while the bar already shows it.
    pub fn set(&self, queue: &wgpu::Queue, colour: Colour) {
        let numbers = colour.numbers();
        if self.written.get() != Some(numbers) {
            queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&numbers));
            self.written.set(Some(numbers));
        }
    }

    /// Draw the bar over the whole of the pass's viewport: the low end of the window at the
    /// left, the high end at the right. Black until [`Self::set`] has been called.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.written.get().is_none() {
            return;
        }
        pass.set_pipeline(&self.shader.pipeline);
        pass.set_bind_group(0, &self.bound, &[]);
        pass.set_bind_group(COLOURS, self.shader.colours.bound(), &[]);
        pass.draw(0..3, 0..1);
    }
}
