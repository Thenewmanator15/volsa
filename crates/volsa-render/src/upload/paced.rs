//! Handing a held volume to the device a little each frame, from the one thread that draws:
//! begun by [`VolumePipeline::start_upload`], carried on by
//! [`VolumePipeline::continue_upload`] until the volume is there to draw. The slabs are made
//! ready on a thread of their own ([`super::feed`]); the thread that draws passes on bytes
//! that are ready, no more than it is allowed a frame, and does nothing else to them.

use std::sync::Arc;

use egui_wgpu::wgpu;
use volsa_core::{Affine, Grid, HeldVolume, Patient, Voxel};

use super::feed::{Ended, Feed, ReadySlab};
use super::hand::hand_texels;
use super::{CardRoom, Mapping, SlabPlan};
use crate::lost;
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
    slabs: usize,
    patient_to_voxel: Affine<Patient, Voxel>,
    /// The smallest distance between neighbouring voxels, in millimetres.
    finest_mm: f64,
}

/// A volume being handed to the device.
pub(crate) struct Upload {
    shape: Shape,
    /// Its slabs as they are made ready, in order.
    feed: Feed,
    /// The textures its values go into, cut along its slices as `plan` says; given up if
    /// the volume never gets there.
    values: Vec<wgpu::Texture>,
    plan: SlabPlan,
    /// How a texel stands for a value, once the first slab has said.
    mapping: Option<Mapping>,
    /// The slab in hand, and how many of its slices have been handed over.
    in_hand: Option<(ReadySlab, u32)>,
    /// How many slabs have been taken from the feed.
    taken: usize,
    done: u64,
    of: u64,
    /// The largest value in each block, which comes with the last slab for a device that
    /// cannot work it out.
    largest: Option<Vec<u16>>,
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
            slabs: held.slab_count(),
            patient_to_voxel: held.patient_to_voxel(),
            finest_mm: held.spacing_mm().into_iter().fold(f64::INFINITY, f64::min),
        };
        let gather = self.blocks_maker(device).is_none();
        let Ok(feed) = Feed::start(held, format, gather) else {
            values.iter().for_each(wgpu::Texture::destroy);
            return Err(RenderError::NoRoom);
        };
        self.upload = Some(Upload {
            shape,
            feed,
            values,
            plan,
            mapping: None,
            in_hand: None,
            taken: 0,
            done: 0,
            of: dims.into_iter().map(u64::from).product::<u64>() * 2,
            largest: None,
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
        let handed = upload.hand(queue, at_most_bytes);
        // Sent on its way now, so that the device holds no more than this frame's bytes.
        queue.submit(std::iter::empty());
        if lost::poll(device, wgpu::PollType::Poll).is_none() {
            self.upload = None;
            return UploadState::Failed(RenderError::DeviceLost);
        }
        if handed.is_err() {
            self.upload = None;
            return UploadState::Failed(RenderError::NoRoom);
        }
        if !upload.all_handed() {
            return UploadState::Going {
                done: upload.done,
                of: upload.of,
            };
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
        if let Some(upload) = self.upload.as_mut()
            && upload.in_hand.is_none()
            && upload.taken < upload.shape.slabs
            && let Ok(slab) = upload.feed.wait()
        {
            upload.take(slab);
        }
    }
}

impl Upload {
    /// Take a slab from the feed in hand, with what it says of the whole volume.
    fn take(&mut self, mut slab: ReadySlab) {
        self.taken += 1;
        self.mapping = Some(slab.mapping);
        if let Some(largest) = slab.largest.take() {
            self.largest = Some(largest);
        }
        // A slab with nothing to hand over is left as the textures start: nought.
        self.in_hand = (!slab.texels.is_empty()).then_some((slab, 0));
    }

    /// Whether every slab has been taken and handed over.
    fn all_handed(&self) -> bool {
        self.taken == self.shape.slabs && self.in_hand.is_none()
    }

    /// Hand over whole slices of the slabs that are ready, at most `at_most_bytes` of them
    /// and one slice at least; the bytes handed over. A slab still being made ready is not
    /// waited for.
    ///
    /// # Errors
    ///
    /// [`Ended`] when the slabs stopped coming before the last.
    fn hand(&mut self, queue: &wgpu::Queue, at_most_bytes: u64) -> Result<u64, Ended> {
        let [cols, rows, _] = self.shape.dims;
        let in_a_slice = cols as usize * rows as usize;
        let slice_bytes = (in_a_slice as u64 * 2).max(1);
        let mut handed = 0;
        while !self.all_handed() {
            if self.in_hand.is_none() {
                match self.feed.ready()? {
                    Some(slab) => self.take(slab),
                    None => break,
                }
                continue;
            }
            let left = at_most_bytes.saturating_sub(handed) / slice_bytes;
            let fit = u32::try_from(left)
                .unwrap_or(u32::MAX)
                .max(u32::from(handed == 0));
            let Some((slab, gone)) = self.in_hand.as_mut().filter(|_| fit > 0) else {
                break;
            };
            let first = slab.slices.start.saturating_add(*gone);
            let slices = first..first.saturating_add(fit).min(slab.slices.end);
            let from = *gone as usize * in_a_slice;
            let part = slab.texels.get(from..from + slices.len() * in_a_slice);
            let Some(part) = part.filter(|part| !part.is_empty()) else {
                // Fewer texels than its slices say: what is left is nought.
                self.in_hand = None;
                continue;
            };
            let into = (self.values.as_slice(), &self.plan);
            hand_texels(queue, into, self.shape.dims, slices.clone(), part);
            handed += part.len() as u64 * 2;
            *gone += slices.end - slices.start;
            if first + (slices.end - slices.start) >= slab.slices.end {
                self.in_hand = None;
            }
        }
        self.done += handed;
        Ok(handed)
    }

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
        let largest = match (maker, self.largest.take()) {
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
            self.mapping?,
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
