//! Handing a held volume to the device a little each frame, from the one thread that draws:
//! begun by [`VolumePipeline::start_upload`], carried on by
//! [`VolumePipeline::continue_upload`] until the volume is there to draw. The slabs are made
//! ready on a thread of their own ([`super::feed`]); the thread that draws passes on bytes
//! that are ready, no more than it is allowed a frame, and does nothing else to them.

use std::sync::Arc;

use egui_wgpu::wgpu;
use volsa_core::{Affine, Grid, HeldVolume, Patient, Voxel};

use super::feed::Feed;
use super::hand::Handing;
use super::{CardRoom, SlabPlan};
use crate::on_device::BlocksMaker;
use crate::slice_pipeline::RenderError;
use crate::volume_pipeline::VolumePipeline;
use crate::volume_texture::{BLOCK, Placed, texture, write};

/// How far handing a volume to the device has got.
#[derive(Debug, PartialEq, Eq)]
pub enum UploadState {
    /// Nothing is being handed over.
    Idle,
    /// Some of it is on the device: `done` of `of` bytes.
    Going {
        /// Bytes handed over so far.
        done: u64,
        /// Bytes in all.
        of: u64,
    },
    /// All of it is there, and it is the volume drawn.
    Done,
    /// It could not be handed over, for the reason given; nothing of it is drawn.
    Failed(RenderError),
}

/// What is kept of the volume being handed over: its size and its place in the patient. The
/// volume itself is with the thread that makes its slabs ready.
struct Shape {
    dims: [u32; 3],
    patient_to_voxel: Affine<Patient, Voxel>,
    /// The smallest distance between neighbouring voxels, in millimetres.
    finest_mm: f64,
}

/// A volume being handed to the device.
pub(crate) struct Upload {
    shape: Shape,
    /// Its slabs on their way, and how far they have got.
    handing: Handing,
    /// The textures its values go into, cut along its slices as `plan` says; given up if
    /// the volume never gets there.
    values: Vec<wgpu::Texture>,
    plan: SlabPlan,
}

impl Drop for Upload {
    /// Textures never drawn from are given back to the device at once.
    fn drop(&mut self) {
        self.values.drain(..).for_each(|values| values.destroy());
    }
}

impl VolumePipeline {
    /// Begin handing `held` to the device, in place of any volume handed over or being
    /// handed over before, which is let go first so that the device has room. Its slabs
    /// are made ready on a thread of their own from now on. Nothing is drawn until
    /// [`VolumePipeline::continue_upload`] says it is done.
    ///
    /// # Errors
    ///
    /// [`RenderError::NoRoom`] when a slice is wider or taller than the device allows, the
    /// series is too long for four textures, the device has no room for them, or the
    /// system has no thread to make the slabs ready on.
    pub fn start_upload(
        &mut self,
        device: &wgpu::Device,
        held: Arc<HeldVolume>,
        room: CardRoom,
    ) -> Result<(), RenderError> {
        self.upload = None;
        self.uploaded = None;
        let dims = held.dims();
        let room = CardRoom {
            longest_side: (room.longest_side).min(device.limits().max_texture_dimension_3d),
            ..room
        };
        let plan = SlabPlan::for_volume(dims, &room).ok_or(RenderError::NoRoom)?;
        let format = room.format(held.stored());
        let values = textures(device, (&plan, dims), format).ok_or(RenderError::NoRoom)?;
        let shape = Shape {
            dims,
            patient_to_voxel: held.patient_to_voxel(),
            finest_mm: held.spacing_mm().into_iter().fold(f64::INFINITY, f64::min),
        };
        let slabs = held.slab_count();
        let gather = self.blocks_maker(device).is_none();
        let Ok(feed) = Feed::start(held, format, gather) else {
            values.iter().for_each(wgpu::Texture::destroy);
            return Err(RenderError::NoRoom);
        };
        let of = dims.into_iter().map(u64::from).product::<u64>() * 2;
        self.upload = Some(Upload {
            shape,
            handing: Handing::new(feed, slabs, of),
            values,
            plan,
        });
        Ok(())
    }

    /// Hand the device more of the volume being handed over: whole slices of the slabs that
    /// are ready, at most `at_most_bytes` of them (one slice at least, however large), and
    /// none when the next slab is still being made ready, which is never waited for. Says
    /// how far it has got. When the last slice is there the volume becomes the one drawn.
    pub fn continue_upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        at_most_bytes: u64,
    ) -> UploadState {
        let Some(upload) = self.upload.as_mut() else {
            return UploadState::Idle;
        };
        let into = (upload.values.as_slice(), &upload.plan);
        let handed =
            (upload.handing).hand_more((device, queue), into, upload.shape.dims, at_most_bytes);
        match handed {
            Err(why) => {
                self.upload = None;
                return UploadState::Failed(why);
            }
            Ok(false) => return upload.handing.going(),
            Ok(true) => {}
        }
        let Some(mut upload) = self.upload.take() else {
            return UploadState::Idle;
        };
        let scope = crate::lost::RoomWatch::on(device);
        let placed = upload.finish((device, queue), self.blocks_maker(device));
        if scope.ran_out() {
            return UploadState::Failed(RenderError::NoRoom);
        }
        match placed {
            Some(placed) => {
                self.show(device, placed);
                UploadState::Done
            }
            None => UploadState::Failed(RenderError::NoRoom),
        }
    }

    /// Wait until the next slab of the volume being handed over is ready, if none is in
    /// hand: for a device with no window, which has nothing to draw meanwhile. The window
    /// never does this.
    pub(crate) fn await_upload(&mut self) {
        if let Some(upload) = self.upload.as_mut() {
            upload.handing.await_slab();
        }
    }
}

impl Upload {
    /// The volume as the device now holds it, with the largest value in each block worked
    /// out by the device or from what came with the last slab. `None` if its texture is
    /// gone.
    fn finish(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        maker: Option<&BlocksMaker>,
    ) -> Option<Placed> {
        let values = std::mem::take(&mut self.values);
        if values.is_empty() {
            return None;
        }
        let views: Vec<wgpu::TextureView> = values
            .iter()
            .map(|values| values.create_view(&wgpu::TextureViewDescriptor::default()))
            .collect();
        let dims = self.shape.dims;
        let blocks = dims.map(|count| count.div_ceil(BLOCK));
        let largest = match (maker, self.handing.largest.take()) {
            (Some(maker), _) => maker.make((device, queue), (&views, self.plan.step), blocks),
            (None, gathered) => {
                let halves = wgpu::TextureFormat::R16Float;
                let largest = texture(device, "volsa volume block maxima", blocks, halves);
                let gathered = gathered.unwrap_or_default();
                write(device, queue, &largest, blocks, &gathered);
                largest
            }
        };
        Placed::from_parts(
            (values, views, largest),
            (self.plan.clone(), dims),
            (self.shape.patient_to_voxel, self.shape.finest_mm),
            self.handing.mapping?,
        )
    }
}

/// The textures of a volume of `dims` cut as `plan` says, in `format`. `None`, with any made
/// given back, when the device has no room for them.
fn textures(
    device: &wgpu::Device,
    (plan, [cols, rows, _]): (&SlabPlan, [u32; 3]),
    format: wgpu::TextureFormat,
) -> Option<Vec<wgpu::Texture>> {
    let scope = crate::lost::RoomWatch::on(device);
    let made: Vec<wgpu::Texture> = plan
        .depths
        .iter()
        .map(|&depth| texture(device, "volsa volume values", [cols, rows, depth], format))
        .collect();
    if scope.ran_out() {
        made.iter().for_each(wgpu::Texture::destroy);
        return None;
    }
    Some(made)
}
