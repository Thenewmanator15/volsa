//! What the plane shader reads where there is nothing to read: no labels, no scan compared.

use egui_wgpu::wgpu;

/// What the shader reads in place of labels when there are none: a label volume of one
/// voxel that holds nothing, and a table of looks with one clear entry.
pub(crate) fn no_labels(device: &wgpu::Device) -> (wgpu::TextureView, wgpu::TextureView) {
    let one = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let made = |dimension, format| {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("volsa no labels"),
            size: one,
            mip_level_count: 1,
            sample_count: 1,
            dimension,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    };
    (
        made(wgpu::TextureDimension::D3, wgpu::TextureFormat::R16Uint),
        made(wgpu::TextureDimension::D2, wgpu::TextureFormat::Rgba8Unorm),
    )
}

/// What the shader reads in place of a scan compared when there is none: one voxel of
/// nothing.
pub(crate) fn no_second(device: &wgpu::Device) -> wgpu::TextureView {
    let texture = crate::volume_texture::texture(
        device,
        "volsa no compared scan",
        [1, 1, 1],
        wgpu::TextureFormat::R16Float,
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}
