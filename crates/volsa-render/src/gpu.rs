//! A graphics device with no window, and pictures drawn on it and read back.

use std::sync::{Mutex, OnceLock, PoisonError, mpsc};

use egui_wgpu::{
    RenderState, RendererOptions, WgpuConfiguration, WgpuSetupCreateNew, WgpuSetupExisting, wgpu,
};

use self::found::{Found, found_in};
use crate::lost::{self, DeviceWatch};
use crate::slice_pipeline::RenderError;

mod found;
mod vulkan;

pub use vulkan::has_a_vulkan_card;

/// The format of the picture drawn: 8-bit red, green, blue and alpha, with no gamma curve, so
/// the grey read back is the grey the shader wrote.
pub(crate) const TARGET: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const BYTES_PER_PIXEL: u32 = 4;
/// How a graphics device with no window is asked to set its memory aside, on a graphics card
/// and on the system's software graphics alike, and the window's on a card: in blocks of a few
/// megabytes, each large texture or buffer in exactly its own size. wgpu's default sets aside
/// 192 MiB for the first small thing made (on a card, 128 MiB of its memory and 64 MiB of the
/// computer's; with software graphics, all of it the computer's), and a block of 256 MiB for a
/// 150 MiB volume, and Windows counts all of it as the program's. Volsa holds a few large
/// things, which the smaller blocks suit. The window on software graphics keeps wgpu's
/// default, for a reason its own device setup gives.
pub const fn memory_hints() -> wgpu::MemoryHints {
    wgpu::MemoryHints::MemoryUsage
}

/// What a device is asked for where its adapter offers it: 16-bit normalised textures, so that
/// a volume of 16-bit whole numbers is held exactly as stored, and stamps of the time at the
/// start and end of a pass, so that a picture is timed without anything waiting for it.
pub fn wanted_features() -> wgpu::Features {
    wgpu::Features::TEXTURE_FORMAT_16BIT_NORM | wgpu::Features::TIMESTAMP_QUERY
}

/// Devices started without a window all come from one adapter (the tests' software one
/// aside), and start one at a time. A run of the tests on many threads, each looking for an
/// adapter of its own and starting a device on it, stopped for good on one machine's
/// driver. One adapter was enough to cure it there; taking turns as well costs little,
/// since starting a device on an adapter already found is quick.
///
/// On Windows such a device does not try OpenGL either, see [`found::backends_without_a_window`]:
/// with it, a run of the tests stopped for good now and then on a machine with an NVIDIA
/// card, since the driver's OpenGL side can stop every thread of the program from starting
/// or ending once a thread that used it has ended. For the same reason no test makes a
/// graphics instance of its own: [`render_state_without_a_window`] hands out this one.
static STARTING: Mutex<()> = Mutex::new(());

/// The adapter those devices come from, looked for once: the search is most of the time a
/// start would otherwise take.
static ADAPTER: OnceLock<Option<Found>> = OnceLock::new();

/// The adapter emulated in software, looked for once, for the tests that draw on it even on
/// a machine with a graphics card of its own.
#[cfg(test)]
static SOFTWARE: OnceLock<Option<Found>> = OnceLock::new();

/// A graphics device with no window.
pub(crate) struct Gpu {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    /// What knows if the device has stopped answering; only for a device this started.
    watch: Option<DeviceWatch>,
}

impl Gpu {
    /// A device that is already running, such as the one a window draws with.
    pub(crate) fn on(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            device: device.clone(),
            queue: queue.clone(),
            watch: None,
        }
    }

    /// Whether the device has stopped answering. A device that was not started here has no
    /// watch on it, and is taken to answer.
    pub(crate) fn is_lost(&self) -> bool {
        self.watch.as_ref().is_some_and(DeviceWatch::is_lost)
    }

    /// What came of drawing a picture on this device: the picture, or why there is none.
    /// A device that stopped answering is said to have, whatever else went wrong with the
    /// drawing, since all else follows from it.
    ///
    /// # Errors
    ///
    /// [`RenderError::DeviceLost`], or the error `drawn` is.
    pub(crate) fn reported(
        &self,
        drawn: Result<Vec<u8>, RenderError>,
    ) -> Result<Vec<u8>, RenderError> {
        if self.is_lost() {
            return Err(RenderError::DeviceLost);
        }
        drawn
    }

    /// Lose the device, as a test may: destroy it, and wait for what it was doing to end,
    /// which is when a destroyed device says so. One that was really lost says so at once. A
    /// real reset is never provoked.
    #[cfg(test)]
    pub(crate) fn lose(&self) {
        self.device.destroy();
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// Start a graphics device: the machine's own adapter if it has one, otherwise one
    /// emulated in software.
    ///
    /// # Errors
    ///
    /// [`RenderError::NoAdapter`] when the machine has neither, and [`RenderError::Device`]
    /// when the adapter found will not start.
    pub(crate) fn start() -> Result<Self, RenderError> {
        Self::start_on(&ADAPTER, &[false, true])
    }

    /// Start the graphics device emulated in software even on a machine with its own:
    /// Windows' WARP, or Mesa's lavapipe. Machines with no graphics card, such as those CI
    /// runs on, draw with it, and it does not always draw what the others do.
    ///
    /// # Errors
    ///
    /// As [`Gpu::start`], with [`RenderError::NoAdapter`] where there is no such device.
    #[cfg(test)]
    pub(crate) fn start_in_software() -> Result<Self, RenderError> {
        Self::start_on(&SOFTWARE, &[true])
    }

    /// Start a device, in turn with any other start, on the adapter `found` holds: the first
    /// of those asked for in turn, looked for the first time a device is started on it.
    /// `false` asks for the machine's own adapter, `true` for one emulated in software.
    fn start_on(
        found: &OnceLock<Option<Found>>,
        in_software: &[bool],
    ) -> Result<Self, RenderError> {
        let _turn = STARTING.lock().unwrap_or_else(PoisonError::into_inner);
        let (device, queue) = found_in(found, in_software)?.start_headless_device()?;
        let watch = Some(DeviceWatch::on(&device, || {}));
        Ok(Self {
            device,
            queue,
            watch,
        })
    }

    /// Whether a picture `size` (width, height) pixels large can be drawn on this device.
    ///
    /// # Errors
    ///
    /// [`RenderError::EmptyTarget`] when either side of `size` is zero, and
    /// [`RenderError::TooLarge`] when it is more than the device can hold.
    pub(crate) fn fits(&self, [width, height]: [u32; 2]) -> Result<(), RenderError> {
        if width == 0 || height == 0 {
            return Err(RenderError::EmptyTarget);
        }
        let limit = self.device.limits().max_texture_dimension_2d;
        if width > limit || height > limit {
            return Err(RenderError::TooLarge {
                rows: height,
                cols: width,
                limit,
            });
        }
        Ok(())
    }

    /// Clear a picture `size` (width, height) pixels large to black, let `draw` draw over
    /// it, and return it as red, green, blue, alpha bytes, row by row from the top.
    ///
    /// # Errors
    ///
    /// [`RenderError::EmptyTarget`] when either side of `size` is zero,
    /// [`RenderError::TooLarge`] when it is more than the device can hold, and
    /// [`RenderError::Readback`] when the picture cannot be copied back.
    pub(crate) fn picture(
        &self,
        size: [u32; 2],
        draw: impl FnOnce(&mut wgpu::RenderPass<'_>),
    ) -> Result<Vec<u8>, RenderError> {
        self.fits(size)?;
        let [width, height] = size;
        let extent = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("volsa headless picture"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        // Rows are copied out padded to the length the device requires.
        let row_bytes = width * BYTES_PER_PIXEL;
        let padded_row = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let copied = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("volsa headless copy"),
            size: u64::from(padded_row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        draw_into(&mut encoder, &target, draw);
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &copied,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            extent,
        );
        self.queue.submit([encoder.finish()]);
        self.read_back(&copied, row_bytes as usize, padded_row as usize)
    }

    /// Every 16-bit value of a 3D texture, columns fastest, copied back from the device.
    #[cfg(test)]
    pub(crate) fn halves_of(&self, texture: &wgpu::Texture) -> Vec<u16> {
        let extent = texture.size();
        let row_bytes = extent.width * 2;
        let padded_row = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let rows = extent.height * extent.depth_or_array_layers;
        let copied = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("volsa headless copy"),
            size: u64::from(padded_row) * u64::from(rows),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &copied,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(extent.height),
                },
            },
            extent,
        );
        self.queue.submit([encoder.finish()]);
        let bytes = self
            .read_back(&copied, row_bytes as usize, padded_row as usize)
            .expect("the copy comes back");
        let (pairs, _) = bytes.as_chunks::<2>();
        pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect()
    }

    /// Wait for the copy to finish and take the picture out of it, dropping the row padding.
    fn read_back(
        &self,
        copied: &wgpu::Buffer,
        row_bytes: usize,
        padded_row: usize,
    ) -> Result<Vec<u8>, RenderError> {
        let failed = |why: String| RenderError::Readback(why);
        let (done, mapped) = mpsc::channel();
        copied.map_async(wgpu::MapMode::Read, .., move |result| {
            // The receiver is waiting just below; if it has gone there is no one to tell.
            let _ = done.send(result);
        });
        lost::poll(&self.device, wgpu::PollType::wait_indefinitely())
            .ok_or_else(|| failed("the graphics device did not answer".to_owned()))?;
        mapped
            .recv()
            .map_err(|error| failed(error.to_string()))?
            .map_err(|error| failed(error.to_string()))?;
        let bytes = copied
            .get_mapped_range(..)
            .map_err(|error| failed(error.to_string()))?;
        let rows = bytes.len() / padded_row.max(1);
        Ok(unpadded(&bytes, row_bytes, padded_row, rows))
    }
}

/// The first `rows` rows of a picture copied with each row padded to `padded_row` bytes,
/// without the padding: `row_bytes` of each, a whole row at a time. A row the bytes do not
/// hold whole is left out.
fn unpadded(bytes: &[u8], row_bytes: usize, padded_row: usize, rows: usize) -> Vec<u8> {
    let mut picture = Vec::with_capacity(rows * row_bytes);
    for row in bytes.chunks(padded_row.max(1)).take(rows) {
        if let Some(kept) = row.get(..row_bytes) {
            picture.extend_from_slice(kept);
        }
    }
    picture
}

/// What a window has to draw with, made without a window: a device started on the adapter
/// the other devices with no window come from, and the instance that adapter was found with,
/// set up for egui-wgpu to draw the interface on. The device is asked for as egui-wgpu asks
/// for a window's on that adapter (its default limits, not all the adapter could give), so it
/// is the kind a window has. For the tests of the interface; nothing else in Volsa uses it.
/// It is started in turn with every other device, and makes no graphics instance of its own.
///
/// # Errors
///
/// [`RenderError::NoAdapter`] when the machine has no graphics adapter, not even one
/// emulated in software (on Windows, with `WGPU_BACKEND` not set, there is none where only
/// OpenGL could draw), and [`RenderError::Device`] when the adapter found will not start or
/// egui-wgpu cannot be set up on it.
pub fn render_state_without_a_window() -> Result<RenderState, RenderError> {
    let _turn = STARTING.lock().unwrap_or_else(PoisonError::into_inner);
    let found = found_in(&ADAPTER, &[false, true])?;
    let windows_kind = WgpuSetupCreateNew::without_display_handle();
    let wanted = (windows_kind.device_descriptor)(&found.adapter);
    let (device, queue) = found.start_device(&wanted)?;
    let existing = WgpuSetupExisting {
        instance: found.instance.clone(),
        adapter: found.adapter.clone(),
        device,
        queue,
    };
    let config = WgpuConfiguration {
        wgpu_setup: existing.into(),
        ..Default::default()
    };
    let made = RenderState::create(&config, &found.instance, None, RendererOptions::default());
    pollster::block_on(made).map_err(|error| RenderError::Device(error.to_string()))
}

/// One render pass that clears the picture to black and lets `draw` draw over it.
fn draw_into(
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::Texture,
    draw: impl FnOnce(&mut wgpu::RenderPass<'_>),
) {
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("volsa headless"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &view,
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
    draw(&mut pass);
}

#[cfg(test)]
mod tests;
