//! The volume shader's source, and the pipelines made from it.

use egui_wgpu::wgpu;

/// The volume shader whole: the lines of sight, then the light from the side, which is kept
/// in a file of its own. The function that reads a volume from its slabs is put before it
/// when the shader is made.
pub(crate) fn source() -> String {
    format!(
        "{}\n{}",
        include_str!("volume.wgsl"),
        include_str!("light.wgsl")
    )
}

/// The shader's function that draws every picture but a lit one, and the one that draws a
/// lit one into the average of its still view.
pub(crate) const FRAGMENT: &str = "fragment";
pub(crate) const FRAGMENT_LIT: &str = "fragment_lit";

/// A pipeline that draws over the whole of a target with the shader, the function of it
/// that works out a pixel, and the layout given.
pub(crate) fn drawing(
    device: &wgpu::Device,
    (layout, shader, fragment): (&wgpu::PipelineLayout, &wgpu::ShaderModule, &str),
    target: wgpu::ColorTargetState,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("volsa volume"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vertex"),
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
