//! The scan compared with the one shown: a second volume on the graphics device, in one texture
//! read by blending, handed over a little each frame as the first is. A plane is drawn from
//! it beside the first, each point of the patient read through its own placement.

use std::sync::Arc;

use egui_wgpu::wgpu;
use volsa_core::{Affine, Grid, HeldVolume, Patient, Voxel};

use crate::lost;
use crate::slice_pipeline::RenderError;
use crate::upload::feed::{Ended, Feed, ReadySlab};
use crate::upload::{CardRoom, Mapping, SlabPlan, UploadState, hand_texels};
use crate::volume_texture::texture;

/// The compared scan as the device holds it, shared by every plane that draws it.
#[derive(Clone)]
pub struct SecondOnCard(Arc<Held>);

struct Held {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// Which volume this is: a newer one has a larger number.
    number: u64,
    dims: [u32; 3],
    patient_to_voxel: Affine<Patient, Voxel>,
    /// The value a texel of 0 stands for, and the span to the one a texel of 1 stands for.
    mapping: Mapping,
}

impl Drop for Held {
    /// The texture is given back at once, not when the device gets round to it.
    fn drop(&mut self) {
        self.texture.destroy();
    }
}

impl SecondOnCard {
    /// Which volume this is: a newer one has a larger number.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.0.number
    }

    /// Columns, rows and slices as the device holds it.
    #[must_use]
    pub fn dims(&self) -> [u32; 3] {
        self.0.dims
    }

    /// Where the patient's points are in it, in voxels.
    #[must_use]
    pub fn patient_to_voxel(&self) -> Affine<Patient, Voxel> {
        self.0.patient_to_voxel
    }

    /// The value a texel of 0 stands for, and the span to the value a texel of 1 stands for.
    #[must_use]
    pub fn mapping(&self) -> (f32, f32) {
        self.0.mapping
    }

    pub(crate) fn view(&self) -> &wgpu::TextureView {
        &self.0.view
    }
}

/// The compared scan being handed to the device.
struct Upload {
    texture: Option<wgpu::Texture>,
    feed: Feed,
    dims: [u32; 3],
    slabs: usize,
    patient_to_voxel: Affine<Patient, Voxel>,
    mapping: Option<Mapping>,
    in_hand: Option<(ReadySlab, u32)>,
    taken: usize,
    done: u64,
    of: u64,
}

impl Drop for Upload {
    fn drop(&mut self) {
        if let Some(texture) = self.texture.take() {
            texture.destroy();
        }
    }
}

/// The second volume of the device: the scan compared, or none.
#[derive(Default)]
pub struct SecondVolume {
    held: Option<SecondOnCard>,
    upload: Option<Upload>,
    /// How many have been begun.
    begun: u64,
}

impl SecondVolume {
    /// Begin handing `held` to the device, in place of any compared scan held or on its way,
    /// which is let go first. It must fit one texture: a worker halves it first.
    ///
    /// # Errors
    ///
    /// [`RenderError::NoRoom`] when it is larger than one texture may be, the device has no
    /// room for it, or the system has no thread to make its slabs ready on.
    pub fn start(
        &mut self,
        device: &wgpu::Device,
        held: Arc<HeldVolume>,
        room: &CardRoom,
    ) -> Result<(), RenderError> {
        self.clear();
        let dims = held.dims();
        if !fits_one_texture(dims, room, device.limits().max_texture_dimension_3d) {
            return Err(RenderError::NoRoom);
        }
        let format = room.format(held.stored());
        let scope = lost::RoomWatch::on(device);
        let made = texture(device, "volsa compared values", dims, format);
        if scope.ran_out() {
            made.destroy();
            return Err(RenderError::NoRoom);
        }
        let (slabs, patient_to_voxel) = (held.slab_count(), held.patient_to_voxel());
        let Ok(feed) = Feed::start(held, format, false) else {
            made.destroy();
            return Err(RenderError::NoRoom);
        };
        self.begun += 1;
        self.upload = Some(Upload {
            texture: Some(made),
            feed,
            dims,
            slabs,
            patient_to_voxel,
            mapping: None,
            in_hand: None,
            taken: 0,
            done: 0,
            of: bytes_of(dims),
        });
        Ok(())
    }

    /// Hand the device more of the compared scan: whole slices that are ready, at most
    /// `at_most_bytes` (one slice at least), never waiting for one. When the last is there,
    /// it is the one drawn.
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
        match self
            .upload
            .take()
            .and_then(|mut upload| upload.finish(self.begun))
        {
            Some(held) => {
                self.held = Some(held);
                UploadState::Done
            }
            None => UploadState::Failed(RenderError::NoRoom),
        }
    }

    /// Hand over all of it at once, waiting for each slab: for a device with no window.
    pub fn upload_whole(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> UploadState {
        loop {
            if let Some(upload) = self.upload.as_mut()
                && upload.in_hand.is_none()
                && upload.taken < upload.slabs
                && let Ok(slab) = upload.feed.wait()
            {
                upload.take(slab);
            }
            match self.continue_upload(device, queue, u64::MAX) {
                UploadState::Going { .. } => {}
                ended => return ended,
            }
        }
    }

    /// The compared scan the device holds, whole.
    #[must_use]
    pub fn on_card(&self) -> Option<&SecondOnCard> {
        self.held.as_ref()
    }

    /// Whether a compared scan is on its way to the device.
    #[must_use]
    pub fn is_uploading(&self) -> bool {
        self.upload.is_some()
    }

    /// The bytes the device holds, or is given room for, of the compared scan.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        let held = self.held.as_ref().map_or(0, |held| bytes_of(held.dims()));
        let coming = self.upload.as_ref().map_or(0, |upload| upload.of);
        held + coming
    }

    /// Let go of the compared scan, and of any on its way. A plane still drawing it keeps
    /// its texture until that plane lets go too.
    pub fn clear(&mut self) {
        self.held = None;
        self.upload = None;
    }
}

/// Whether a volume of `dims` fits one texture of a device with `room`, whose longest side
/// is `longest`.
#[must_use]
pub fn fits_one_texture(dims: [u32; 3], room: &CardRoom, longest: u32) -> bool {
    let longest = longest.min(room.longest_side);
    dims.iter().all(|side| (1..=longest).contains(side)) && bytes_of(dims) <= room.texture_bytes
}

/// Two bytes a voxel.
fn bytes_of(dims: [u32; 3]) -> u64 {
    dims.into_iter().map(u64::from).product::<u64>() * 2
}

impl Upload {
    fn take(&mut self, slab: ReadySlab) {
        self.taken += 1;
        self.mapping = Some(slab.mapping);
        self.in_hand = (!slab.texels.is_empty()).then_some((slab, 0));
    }

    fn all_handed(&self) -> bool {
        self.taken == self.slabs && self.in_hand.is_none()
    }

    /// Hand over whole slices that are ready, at most `at_most_bytes` and one slice at least.
    fn hand(&mut self, queue: &wgpu::Queue, at_most_bytes: u64) -> Result<(), Ended> {
        let [cols, rows, slices] = self.dims;
        let in_a_slice = cols as usize * rows as usize;
        let slice_bytes = (in_a_slice as u64 * 2).max(1);
        let plan = SlabPlan::whole(slices);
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
            let (Some((slab, gone)), Some(texture)) = (
                self.in_hand.as_mut().filter(|_| fit > 0),
                self.texture.as_ref(),
            ) else {
                break;
            };
            let first = slab.slices.start.saturating_add(*gone);
            let wanted = first..first.saturating_add(fit).min(slab.slices.end);
            let from = *gone as usize * in_a_slice;
            let part = slab.texels.get(from..from + wanted.len() * in_a_slice);
            let Some(part) = part.filter(|part| !part.is_empty()) else {
                self.in_hand = None;
                continue;
            };
            let one = std::slice::from_ref(texture);
            hand_texels(queue, (one, &plan), self.dims, wanted.clone(), part);
            handed += part.len() as u64 * 2;
            *gone += wanted.end - wanted.start;
            if wanted.end >= slab.slices.end {
                self.in_hand = None;
            }
        }
        self.done += handed;
        Ok(())
    }

    /// The scan as the device now holds it. `None` if its texture is gone.
    fn finish(&mut self, number: u64) -> Option<SecondOnCard> {
        let texture = self.texture.take()?;
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Some(SecondOnCard(Arc::new(Held {
            texture,
            view,
            number,
            dims: self.dims,
            patient_to_voxel: self.patient_to_voxel,
            mapping: self.mapping?,
        })))
    }
}
