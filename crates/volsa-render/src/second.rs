//! The scan compared with the one shown: a second volume on the graphics device, in one texture
//! read by blending, handed over a little each frame as the first is. A plane is drawn from
//! it beside the first, each point of the patient read through its own placement.

use std::sync::Arc;

use egui_wgpu::wgpu;
use volsa_core::{Affine, Grid, HeldVolume, Patient, Voxel};

use crate::lost;
use crate::slice_pipeline::RenderError;
use crate::upload::feed::Feed;
use crate::upload::{CardRoom, Handing, Mapping, SlabPlan, UploadState};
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
    /// Its slabs on their way, and how far they have got.
    handing: Handing,
    dims: [u32; 3],
    patient_to_voxel: Affine<Patient, Voxel>,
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
            handing: Handing::new(feed, slabs, bytes_of(dims)),
            dims,
            patient_to_voxel,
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
        // One texture, holding every slice.
        let plan = SlabPlan::whole(upload.dims[2]);
        let into = (upload.texture.as_slice(), &plan);
        let handed = (upload.handing).hand_more((device, queue), into, upload.dims, at_most_bytes);
        match handed {
            Err(why) => {
                self.upload = None;
                return UploadState::Failed(why);
            }
            Ok(false) => return upload.handing.going(),
            Ok(true) => {}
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
            if let Some(upload) = self.upload.as_mut() {
                upload.handing.await_slab();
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
        let coming = self.upload.as_ref().map_or(0, |upload| upload.handing.of);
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
            mapping: self.handing.mapping?,
        })))
    }
}
