//! What a volume pipeline builds before it is first needed, so that the first scan opened
//! does not wait, in the middle of being shown, for a shader to be compiled: the two things
//! the device works out for a volume, and a second pipeline that shares this one's shader.

use std::sync::{Arc, OnceLock};

use egui_wgpu::wgpu;

use super::VolumePipeline;
use crate::on_device::CurveMaker;
use crate::volume_params::Params;

impl VolumePipeline {
    /// A second pipeline that draws with the very shader this one was built with, which is
    /// compiled once: it has its own numbers to draw from and its own volume, and costs a
    /// small buffer to make. For a preview drawn while this one's volume is on its way.
    #[must_use]
    pub fn sharing(&self, device: &wgpu::Device) -> Self {
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("volsa volume parameters"),
            size: size_of::<Params>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline: self.pipeline.clone(),
            parts: self.parts.clone(),
            averaging: Arc::clone(&self.averaging),
            layout: self.layout.clone(),
            params,
            blended: self.blended.clone(),
            uploaded: None,
            upload: None,
            blocks: OnceLock::new(),
            curves: OnceLock::new(),
            uploads: 0,
        }
    }

    /// Let go of the volume on the device, and of any on its way there: nothing is drawn
    /// until another is put there.
    pub fn let_go(&mut self) {
        self.upload = None;
        self.uploaded = None;
    }

    /// Build one of the things the device works out for a volume that has not been built
    /// yet: first what finds the largest value in each block, then what makes the curve
    /// through the values. Each compiles a shader, once, which is better done before a scan
    /// is opened than while its volume is handed over. Whether the other is still to build.
    pub fn build_ahead(&self, device: &wgpu::Device) -> bool {
        if self.blocks.get().is_none() {
            let _ = self.blocks_maker(device);
        } else {
            let _ = self.curves.get_or_init(|| CurveMaker::new(device));
        }
        !self.is_built_ahead()
    }

    /// Whether both have been built (or found to be beyond this device), so that nothing is
    /// compiled when a volume first needs them.
    pub fn is_built_ahead(&self) -> bool {
        self.blocks.get().is_some() && self.curves.get().is_some()
    }

    /// Build what draws a lit picture into the average of its still view, unless it has
    /// been built: it compiles the shader's lit function, once, which is better done before
    /// a scan is opened than at its first lit picture. Whether it was built here and now.
    pub fn build_lit_ahead(&self, device: &wgpu::Device) -> bool {
        let built_before = self.is_lit_built_ahead();
        let _ = self.averaging(device);
        !built_before
    }

    /// Whether what draws a lit picture has been built, here or by a pipeline this one
    /// shares its shader with, so that nothing is compiled when the first is drawn.
    pub fn is_lit_built_ahead(&self) -> bool {
        self.averaging.get().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::NamedView;
    use crate::gpu::TARGET;
    use crate::parts_pipeline::PartsPipeline;
    use crate::scene::Look;
    use crate::testing::{SIDE, ball, headless_scene, scene_of};

    /// Shows NW-07.
    #[test]
    fn what_the_device_works_out_is_built_a_piece_at_a_time_before_a_volume_needs_it() {
        let Some(gpu) = headless_scene() else {
            return;
        };
        let (device, queue) = gpu.device();
        let mut pipeline = VolumePipeline::new(&device, TARGET);
        assert!(!pipeline.is_built_ahead(), "nothing is built with it");
        assert!(
            pipeline.build_ahead(&device),
            "the blocks; the curve is left"
        );
        assert!(!pipeline.is_built_ahead());
        assert!(!pipeline.build_ahead(&device), "the curve; nothing is left");
        assert!(pipeline.is_built_ahead());
        assert!(
            !pipeline.build_ahead(&device),
            "asked again, it builds nothing"
        );
        // What was built ahead is what a volume then uses.
        pipeline.upload(&device, &queue, &ball()).expect("uploads");
        assert!(pipeline.has_volume() && pipeline.is_built_ahead());
        let parts = PartsPipeline::new(&device, TARGET);
        assert!(!parts.is_built_ahead());
        parts.build_ahead(&device);
        assert!(parts.is_built_ahead());
    }

    /// Shows NW-07.
    #[test]
    fn what_a_lit_picture_needs_is_built_once_ahead_and_shared_with_the_shader() {
        let Some(gpu) = headless_scene() else {
            return;
        };
        let (device, _) = gpu.device();
        let first = VolumePipeline::new(&device, TARGET);
        let second = first.sharing(&device);
        assert!(!first.is_lit_built_ahead() && !second.is_lit_built_ahead());
        assert!(!first.is_built_ahead(), "nothing is built with it");
        assert!(first.build_lit_ahead(&device), "built here and now");
        assert!(first.is_lit_built_ahead());
        assert!(
            second.is_lit_built_ahead(),
            "and not again for the pipeline that shares the shader"
        );
        assert!(!second.build_lit_ahead(&device) && !first.build_lit_ahead(&device));
        assert!(!first.is_built_ahead(), "the rest is built in its own time");
        // What copies the average into the picture shown, too, and it holds no texture.
        let mut averaged = crate::Averaged::new(TARGET);
        assert!(!averaged.is_built_ahead());
        assert!(averaged.build_ahead(&device), "built here and now");
        assert!(averaged.is_built_ahead());
        assert_eq!(
            averaged.bytes(),
            0,
            "no memory until a lit picture is drawn"
        );
        assert!(
            !averaged.build_ahead(&device),
            "asked again, it builds nothing"
        );
    }

    /// Shows NW-07.
    #[test]
    fn a_pipeline_sharing_the_shader_draws_the_same_picture_and_holds_its_own_volume() {
        let Some(gpu) = headless_scene() else {
            return;
        };
        let (device, queue) = gpu.device();
        let volume = ball();
        let mut first = VolumePipeline::new(&device, TARGET);
        let mut second = first.sharing(&device);
        assert!(!second.has_volume(), "it starts with none");
        first.upload(&device, &queue, &volume).expect("uploads");
        assert!(!second.has_volume(), "the first's volume is not its own");
        second.upload(&device, &queue, &volume).expect("uploads");
        let (viewport, size) = ([SIDE as f32; 2], [SIDE, SIDE]);
        for look in [Look::Vr, Look::Mip, Look::Surface] {
            let scene = scene_of(&volume, NamedView::Left, look);
            let one = first.picture(&device, &queue, &scene, viewport, size);
            let other = second.picture(&device, &queue, &scene, viewport, size);
            let (one, other) = (one.expect("draws"), other.expect("draws"));
            assert!(one.iter().any(|&byte| byte > 0 && byte < 255), "{look:?}");
            assert!(one == other, "{look:?}: another picture");
        }
        second.let_go();
        assert!(!second.has_volume() && first.has_volume());
        let scene = scene_of(&volume, NamedView::Left, Look::Mip);
        let nothing = second.picture(&device, &queue, &scene, viewport, size);
        let black = nothing
            .expect("draws")
            .chunks(4)
            .all(|pixel| pixel[..3] == [0; 3]);
        assert!(black, "let go, it draws nothing");
    }
}
