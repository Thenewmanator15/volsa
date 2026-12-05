//! Whole slices of texels written into the textures of a volume: the one thing the thread
//! that draws does with a volume's bytes. Both volumes the device holds, the one drawn and
//! the scan compared, are handed over so ([`Handing`]).

use std::ops::Range;

use egui_wgpu::wgpu;

use super::feed::{Ended, Feed, ReadySlab};
use super::{Mapping, SlabPlan, UploadState};
use crate::lost;
use crate::slice_pipeline::RenderError;

/// A volume's slabs on their way from the thread that makes them ready to its textures, and
/// how far they have got.
pub(crate) struct Handing {
    /// Its slabs as they are made ready, in order.
    feed: Feed,
    /// How many slabs it has.
    slabs: usize,
    /// The slab in hand, and how many of its slices have been handed over.
    in_hand: Option<(ReadySlab, u32)>,
    /// How many slabs have been taken from the feed.
    taken: usize,
    /// Bytes handed over so far, of `of` in all.
    done: u64,
    pub(crate) of: u64,
    /// How a texel stands for a value, once the first slab has said.
    pub(crate) mapping: Option<Mapping>,
    /// The largest value in each block, which comes with the last slab for a device that
    /// cannot work it out.
    pub(crate) largest: Option<Vec<u16>>,
}

impl Handing {
    /// The `slabs` slabs of a volume of `of` bytes, coming from `feed`, none handed over yet.
    pub(crate) fn new(feed: Feed, slabs: usize, of: u64) -> Self {
        Self {
            feed,
            slabs,
            in_hand: None,
            taken: 0,
            done: 0,
            of,
            mapping: None,
            largest: None,
        }
    }

    /// Hand over whole slices of the slabs that are ready, into the textures `into` of a
    /// volume of `dims`, at most `at_most_bytes` of them and one slice at least, and send them
    /// on their way. A slab still being made ready is not waited for. `Ok(true)` once every
    /// slab has been handed over.
    ///
    /// # Errors
    ///
    /// Why it cannot go on, when the device was lost or the slabs stopped coming before the
    /// last: the upload is then to be let go.
    pub(crate) fn hand_more(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        into: (&[wgpu::Texture], &SlabPlan),
        dims: [u32; 3],
        at_most_bytes: u64,
    ) -> Result<bool, RenderError> {
        let handed = self.hand(queue, into, dims, at_most_bytes);
        // Sent on its way now, so that the device holds no more than this frame's bytes.
        queue.submit(std::iter::empty());
        if lost::poll(device, wgpu::PollType::Poll).is_none() {
            return Err(RenderError::DeviceLost);
        }
        handed.map_err(|Ended| RenderError::NoRoom)?;
        Ok(self.all_handed())
    }

    /// How far it has got, while it goes on.
    pub(crate) fn going(&self) -> UploadState {
        UploadState::Going {
            done: self.done,
            of: self.of,
        }
    }

    /// Wait until the next slab is ready, if none is in hand and more are to come: for a
    /// device with no window, which has nothing to draw meanwhile. The window never does this.
    pub(crate) fn await_slab(&mut self) {
        if self.in_hand.is_none()
            && self.taken < self.slabs
            && let Ok(slab) = self.feed.wait()
        {
            self.take(slab);
        }
    }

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
        self.taken == self.slabs && self.in_hand.is_none()
    }

    /// Hand over whole slices of the slabs that are ready, as [`Handing::hand_more`] does,
    /// but not yet sent on their way.
    ///
    /// # Errors
    ///
    /// [`Ended`] when the slabs stopped coming before the last.
    fn hand(
        &mut self,
        queue: &wgpu::Queue,
        into: (&[wgpu::Texture], &SlabPlan),
        dims: [u32; 3],
        at_most_bytes: u64,
    ) -> Result<(), Ended> {
        let [cols, rows, _] = dims;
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
            hand_texels(queue, into, dims, slices.clone(), part);
            handed += part.len() as u64 * 2;
            *gone += slices.end - slices.start;
            if slices.end >= slab.slices.end {
                self.in_hand = None;
            }
        }
        self.done += handed;
        Ok(())
    }
}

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
