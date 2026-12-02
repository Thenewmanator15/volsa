//! The colour table on the graphics device: one small texture holding every map, a row each,
//! made once for the device and shared by whatever colours a value. The slice and plane
//! shaders read it for the scan they draw, the colour bar reads it to show a map beside its
//! values, and a second scan laid over the first will read it for its own map. It belongs to
//! no one pipeline: a shader takes the table's own group and its `coloured` function, and is
//! told a row and a way round as two numbers.

use egui_wgpu::wgpu;

use crate::colour::{ColourMap, ENTRIES};

/// The function that reads the table, and the table as a shader declares it.
const READING: &str = include_str!("colours.wgsl");
/// Red, green, blue and one unused number for each entry, 4 bytes each.
const ENTRY_BYTES: u32 = 16;

/// Every map, on the graphics device. Cheap to clone: a handle on what the device holds once.
#[derive(Clone)]
pub struct ColourTable {
    layout: wgpu::BindGroupLayout,
    bound: wgpu::BindGroup,
}

impl ColourTable {
    /// Put every map of [`ColourMap::ALL`] on the device, a row each in the order of their
    /// [`ColourMap::row`], as the numbers [`ColourMap::entries`] gives: nothing is rounded
    /// on the way.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let size = wgpu::Extent3d {
            width: count(ENTRIES),
            height: count(ColourMap::ALL.len()),
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("volsa colour table"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let rows = ColourMap::ALL.iter().flat_map(|map| map.entries());
        let texels: Vec<[f32; 4]> = rows
            .map(|[red, green, blue]| [*red, *green, *blue, 1.0])
            .collect();
        queue.write_texture(
            texture.as_image_copy(),
            bytemuck::cast_slice(&texels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.width * ENTRY_BYTES),
                rows_per_image: Some(size.height),
            },
            size,
        );
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("volsa colour table"),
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
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bound = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("volsa colour table"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        Self { layout, bound }
    }

    /// The layout of the table's group, for the layout of a pipeline whose shader reads it.
    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    /// The table's group, to set before drawing with a shader that reads it.
    pub fn bound(&self) -> &wgpu::BindGroup {
        &self.bound
    }

    /// A shader's source with what reads the table put before it: the table itself, bound as
    /// group number `group`, and the function `coloured(share, how)`, which gives the colour
    /// of a share of the window from the row `how.x`, read backwards when `how.y` is 1 (the
    /// numbers a pipeline is given for a [`Colour`](crate::Colour)).
    pub fn reading(group: u32, source: &str) -> String {
        let reading = READING.replace("GROUP", &group.to_string());
        format!("{reading}\n{source}")
    }
}

/// What stood in the shaders where `coloured` is called before there was a table: a value's
/// share of the window as its grey. A shader compiled with this in place of the table's own
/// reading draws as Volsa drew before it had colour.
#[cfg(test)]
pub(crate) const AS_BEFORE: &str =
    "fn coloured(share: f32, how: vec4<f32>) -> vec3<f32> { return vec3<f32>(share); }";

/// A count of entries or of maps as the device counts.
fn count(of: usize) -> u32 {
    u32::try_from(of).unwrap_or(u32::MAX)
}
