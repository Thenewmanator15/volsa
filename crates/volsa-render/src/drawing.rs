//! How every picture is drawn: a pipeline that covers the whole of its target, the shader's
//! vertex function placing the corners with no buffers to read and its fragment function
//! working out each pixel. The slices, the planes, the volume, the parts, the colour bar and
//! the work done on the device into slices all draw so. The layouts serve the compute
//! pipelines too.

use egui_wgpu::wgpu;

/// The pipeline layout `label` of the bind groups `groups`, in order.
pub(crate) fn layout_of(
    device: &wgpu::Device,
    label: &str,
    groups: &[&wgpu::BindGroupLayout],
) -> wgpu::PipelineLayout {
    let groups: Vec<Option<&wgpu::BindGroupLayout>> = groups.iter().copied().map(Some).collect();
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &groups,
        immediate_size: 0,
    })
}

/// The pipeline `label` that draws over the whole of a `target` with `shader` and `layout`:
/// the shader's function `vertex` places the corners, and `fragment` works out a pixel.
pub(crate) fn over_target(
    device: &wgpu::Device,
    label: &str,
    (layout, shader): (&wgpu::PipelineLayout, &wgpu::ShaderModule),
    (vertex, fragment): (&str, &str),
    target: wgpu::ColorTargetState,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vertex),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(target)],
        }),
        multiview_mask: None,
        cache: None,
    })
}
