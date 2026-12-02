//! Whole slices of texels written into the textures of a volume: the one thing the thread
//! that draws does with a volume's bytes.

use std::ops::Range;

use egui_wgpu::wgpu;

use super::SlabPlan;

/// Write whole slices of texels of a volume of `dims`, the first of them its slice
/// `slices.start`, into each of its textures, cut as `plan` says, that holds any of them.
pub(crate) fn hand_texels(
    queue: &wgpu::Queue,
    (values, plan): (&[wgpu::Texture], &SlabPlan),
    dims: [u32; 3],
    slices: Range<u32>,
    texels: &[u16],
) {
    let in_a_slice = dims[0] as usize * dims[1] as usize;
    for (slab, texture) in values.iter().enumerate() {
        let holds = plan.slices(slab);
        let (first, end) = (slices.start.max(holds.start), slices.end.min(holds.end));
        if first >= end {
            continue;
        }
        let from = (first - slices.start) as usize * in_a_slice;
        let to = (end - slices.start) as usize * in_a_slice;
        if let Some(part) = texels.get(from..to) {
            write_slices(queue, texture, dims, first - holds.start, part);
        }
    }
}

/// Write whole slices of texels into a 3D texture of `dims`, the first at slice `first`.
pub(crate) fn write_slices(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    dims: [u32; 3],
    first: u32,
    texels: &[u16],
) {
    let [cols, rows, _] = dims;
    let in_a_slice = cols as usize * rows as usize;
    let Ok(slices) = u32::try_from(texels.len() / in_a_slice.max(1)) else {
        return;
    };
    if slices == 0 {
        return;
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: 0,
                y: 0,
                z: first,
            },
            aspect: wgpu::TextureAspect::All,
        },
        bytemuck::cast_slice(texels),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(cols * 2),
            rows_per_image: Some(rows),
        },
        wgpu::Extent3d {
            width: cols,
            height: rows,
            depth_or_array_layers: slices,
        },
    );
}
