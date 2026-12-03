//! The GPU pipeline that draws a plane through the volume the scene holds. It reads the
//! scene's own texture, so a plane view costs no second copy of the volume and moving through
//! its layers decodes nothing.

use std::cell::Cell;

use bytemuck::{Pod, Zeroable};
use egui_wgpu::wgpu;
use volsa_core::{Patient, Point, WindowLevel};

use crate::colour::Colour;
use crate::colour_table::ColourTable;
use crate::labels::{FILL, LabelsOnDevice, Overlay};
use crate::plane_view::PlaneView;
use crate::second::SecondOnCard;
use crate::smoothed::SmoothedTexture;
use crate::volume_params::{MIN_WINDOW, texture_rows};
use crate::volume_pipeline::VolumePipeline;
use crate::volume_texture::Placed;

mod layout;
mod nothing;
mod second;
mod shader;
pub(crate) use nothing::{no_labels, no_second};
pub use second::SecondLayer;
pub use shader::PlaneShader;

/// What the shader needs besides the volume; the layout matches `View` in `plane.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Params {
    across: [f32; 4],
    down: [f32; 4],
    top_left: [f32; 4],
    to_u: [f32; 4],
    to_v: [f32; 4],
    to_w: [f32; 4],
    view: [f32; 4],
    grid: [f32; 4],
    label_u: [f32; 4],
    label_v: [f32; 4],
    label_w: [f32; 4],
    label_grid: [f32; 4],
    label_how: [f32; 4],
    slabs: [f32; 4],
    depths: [f32; 4],
    colour: [f32; 4],
    second_u: [f32; 4],
    second_v: [f32; 4],
    second_w: [f32; 4],
    second_view: [f32; 4],
    second_colour: [f32; 4],
}

/// The volume a plane is drawn from now.
struct Shown {
    bind_group: wgpu::BindGroup,
    /// Which upload of the volume pipeline's this is, so that a newer one is noticed.
    upload: u64,
    /// Which curve the planes are drawn from, if they are drawn smooth.
    curve: Option<u64>,
    /// Which labels are bound, if any are.
    labels: Option<u64>,
    /// Which scan compared is bound, if one is.
    second: Option<u64>,
    /// Columns, rows and slices of the volume as the device holds it.
    dims: [u32; 3],
    rows: [[f32; 4]; 3],
    /// The scan value stored as 0, and the span from it to the one stored as 1.
    smallest: f32,
    span: f32,
    /// How the volume is cut into textures, as the shader is told it.
    slabs: ([f32; 4], [f32; 4]),
}

/// Draws one plane through a volume. Each panel has its own, as each has its own plane, and
/// all draw with one shader.
pub struct PlanePipeline {
    shader: PlaneShader,
    params: wgpu::Buffer,
    /// The numbers last written to the device, so the same are not written again.
    written: Cell<Option<Params>>,
    /// The curve through the volume, when planes are to be drawn smooth.
    curve: Option<SmoothedTexture>,
    /// The labels drawn over the planes, and how, when there are any.
    labels: Option<LabelsOnDevice>,
    overlay: Overlay,
    /// How the values are coloured.
    colour: Cell<Colour>,
    /// The scan compared, and how it is drawn beside the one shown, when one is.
    second: Option<SecondOnCard>,
    layer: Cell<Option<SecondLayer>>,
    shown: Option<Shown>,
}

impl PlanePipeline {
    /// Build the pipeline for drawing into a target of the given format, with a shader of its
    /// own that colours from `colours`. Where several planes are drawn, [`Self::of`] shares
    /// one.
    pub fn new(device: &wgpu::Device, target: wgpu::TextureFormat, colours: &ColourTable) -> Self {
        Self::of(device, &PlaneShader::new(device, target, colours))
    }

    /// A pipeline drawing with `shader`, compiled once for every plane drawn.
    pub fn of(device: &wgpu::Device, shader: &PlaneShader) -> Self {
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("volsa plane parameters"),
            size: size_of::<Params>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            shader: shader.clone(),
            params,
            written: Cell::new(None),
            curve: None,
            labels: None,
            overlay: Overlay::Off,
            colour: Cell::new(Colour::default()),
            second: None,
            layer: Cell::new(None),
            shown: None,
        }
    }

    /// Draw these labels over the planes in this way, or none with `None`. They lie where
    /// the patient has them, on their own grid, whatever volume is shown.
    pub fn labels(&mut self, with: Option<&LabelsOnDevice>, overlay: Overlay) {
        self.labels = with.cloned();
        self.overlay = overlay;
    }

    /// Draw this scan compared right of the line, as `layer` says, or none with `None`. It is
    /// read where the patient has it, through its own placement and the lining up.
    pub fn compare(&mut self, with: Option<(&SecondOnCard, SecondLayer)>) {
        self.second = with.map(|(second, _)| second.clone());
        self.layer.set(with.map(|(_, layer)| layer));
    }

    /// Colour the values this way from the next picture set: through which map, and whether
    /// backwards. Grey, the usual way round, until this is called.
    pub fn colour(&self, colour: Colour) {
        self.colour.set(colour);
    }

    /// Draw planes from the curve through the volume, or, with `None`, from the volume's own
    /// values blended. The curve is used only while it is the size of the volume shown: it
    /// must be the curve through that very volume, and be taken away when the volume changes.
    pub fn smooth(&mut self, with: Option<&SmoothedTexture>) {
        self.curve = with.cloned();
    }

    /// Whether planes are drawn from the curve now. True only after [`PlanePipeline::show`]
    /// has taken up a curve given to [`PlanePipeline::smooth`].
    pub fn is_smooth(&self) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.curve.is_some())
    }

    /// Draw from the volume `volume` holds now, or draw nothing if it holds none. Call it
    /// before every picture: it does its work only when that volume, or the curve to draw
    /// it from, has changed. A plane must never be drawn from a volume that has since been
    /// replaced, whose texture is gone.
    pub fn show(&mut self, device: &wgpu::Device, volume: &VolumePipeline) {
        let Some((placed, upload)) = volume.placed() else {
            self.shown = None;
            return;
        };
        let curve = self.curve.as_ref();
        let curve = curve.filter(|curve| curve.dims() == placed.dims);
        let wanted = curve.map(SmoothedTexture::number);
        let labels = self.labels.as_ref().map(LabelsOnDevice::number);
        let second = self.second.as_ref().map(SecondOnCard::number);
        let as_it_is = |shown: &Shown| {
            shown.upload == upload
                && shown.curve == wanted
                && shown.labels == labels
                && shown.second == second
        };
        if self.shown.as_ref().is_some_and(as_it_is) {
            return;
        }
        // With no curve the shader is still given something to read there, and does not.
        let coefficients = curve.map_or(placed.view(), SmoothedTexture::view);
        let bind_group = self.bound(device, placed, coefficients);
        self.shown = Some(Shown {
            bind_group,
            upload,
            curve: wanted,
            labels,
            second,
            dims: placed.dims,
            rows: texture_rows(placed),
            smallest: placed.smallest,
            span: placed.span,
            slabs: placed.plan.uniforms(),
        });
    }

    /// Everything the shader reads, bound together: the parameters, the volume and the
    /// curve through it, and the labels, or one voxel of nothing where there are none, and the scan
    /// compared, or one voxel of nothing.
    fn bound(
        &self,
        device: &wgpu::Device,
        volume: &Placed,
        coefficients: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        let (no_parts, no_looks) = &self.shader.no_labels;
        let labels = self.labels.as_ref();
        let parts = labels.map_or(no_parts, LabelsOnDevice::parts_view);
        let looks = labels.map_or(no_looks, LabelsOnDevice::looks_view);
        let view = wgpu::BindingResource::TextureView;
        let resources = [
            self.params.as_entire_binding(),
            view(volume.view()),
            wgpu::BindingResource::Sampler(&self.shader.blended),
            view(coefficients),
            wgpu::BindingResource::Sampler(&self.shader.mirrored),
            view(parts),
            view(looks),
            view(
                self.second
                    .as_ref()
                    .map_or(&self.shader.no_second, SecondOnCard::view),
            ),
        ];
        let entries: Vec<wgpu::BindGroupEntry> = (0..)
            .zip(resources)
            .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
            .chain(volume.more_slabs())
            .collect();
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("volsa plane"),
            layout: &self.shader.layout,
            entries: &entries,
        })
    }

    /// What the shader needs to find a point of the patient in the labels and to draw them:
    /// three rows from the patient to label voxels, the size of the label volume with how
    /// they are drawn, and which part is selected with how strongly the inside is tinted.
    fn label_params(&self, shown: &Shown) -> [[f32; 4]; 5] {
        let labels = self.labels.as_ref().filter(|_| shown.labels.is_some());
        let Some(labels) = labels.filter(|_| self.overlay != Overlay::Off) else {
            return [[0.0; 4]; 5];
        };
        let to_voxel = labels.patient_to_voxel();
        let row = |pick: fn([f64; 3]) -> f64| {
            let [x, y, z] = to_voxel.columns().map(pick);
            let [x, y, z, _] = four([x, y, z]);
            let [first, ..] = four([pick(to_voxel.origin()), 0.0, 0.0]);
            [x, y, z, first]
        };
        let [cols, rows, slices] = labels.dims();
        let mode = if self.overlay == Overlay::Filled {
            2.0
        } else {
            1.0
        };
        [
            row(|[col, _, _]| col),
            row(|[_, line, _]| line),
            row(|[_, _, slice]| slice),
            [cols as f32, rows as f32, slices as f32, mode],
            [labels.selected() as f32, FILL, 0.0, 0.0],
        ]
    }

    /// Whether there is a volume to draw a plane from.
    pub fn has_volume(&self) -> bool {
        self.shown.is_some()
    }

    /// Columns, rows and slices of the volume drawn from, as it is on the device: fewer than
    /// the scan's when it was halved to fit, or is a preview. `None` while there is none.
    pub fn volume_dims(&self) -> Option<[u32; 3]> {
        self.shown.as_ref().map(|shown| shown.dims)
    }

    /// Set what the next picture shows: the plane, in a panel of `viewport` (width, height)
    /// pixels, through `window`. Does nothing while there is no volume.
    pub fn set_params(
        &self,
        queue: &wgpu::Queue,
        view: &PlaneView,
        viewport: [f32; 2],
        window: WindowLevel,
    ) {
        let per_pixel = |side: [f64; 3]| side.map(|part| part * view.mm_per_px);
        let corner = view.screen_to_patient(viewport, [0.0, 0.0]);
        let sides = [per_pixel(view.plane.across), per_pixel(view.plane.down)];
        self.set_through(queue, corner, sides, viewport, window);
    }

    /// Set what the next picture shows: the plane whose top left pixel shows `corner` of the
    /// patient, each pixel right and each down a step of `across` and `down`, in millimetres,
    /// in a panel of `viewport` (width, height) pixels, through `window`. A slice of the scan
    /// is drawn so from the volume, with no copy of it made. Does nothing while there is no
    /// volume.
    pub fn set_through(
        &self,
        queue: &wgpu::Queue,
        corner: Point<Patient>,
        [across, down]: [[f64; 3]; 2],
        viewport: [f32; 2],
        window: WindowLevel,
    ) {
        let Some(shown) = &self.shown else {
            return;
        };
        let [to_u, to_v, to_w] = shown.rows;
        let [wide, high] = viewport;
        let black = (window.low() - shown.smallest) / shown.span;
        let black_to_white = (window.width / shown.span).max(MIN_WINDOW);
        let [cols, rows, slices] = shown.dims;
        let smooth = if shown.curve.is_some() { 1.0 } else { 0.0 };
        let [label_u, label_v, label_w, label_grid, label_how] = self.label_params(shown);
        let (slabs, depths) = shown.slabs;
        let second = self.second.as_ref().filter(|_| shown.second.is_some());
        let [second_u, second_v, second_w, second_view, second_colour] =
            second::params(second, self.layer.get(), wide);
        let params = Params {
            across: four(across),
            down: four(down),
            top_left: four([corner.x, corner.y, corner.z]),
            to_u,
            to_v,
            to_w,
            view: [wide, high, black, black_to_white],
            grid: [cols as f32, rows as f32, slices as f32, smooth],
            label_u,
            label_v,
            label_w,
            label_grid,
            label_how,
            slabs,
            depths,
            colour: self.colour.get().numbers(),
            second_u,
            second_v,
            second_w,
            second_view,
            second_colour,
        };
        let same = |written: &Params| bytemuck::bytes_of(written) == bytemuck::bytes_of(&params);
        if !self.written.get().as_ref().is_some_and(same) {
            queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
            self.written.set(Some(params));
        }
    }

    /// Draw the plane over the whole of the pass's viewport. Draws nothing while there is no
    /// volume.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(shown) = &self.shown else {
            return;
        };
        pass.set_pipeline(&self.shader.pipeline);
        pass.set_bind_group(0, &shown.bind_group, &[]);
        pass.set_bind_group(shader::COLOURS, self.shader.colours.bound(), &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Three numbers as the four the shader keeps them in, at the precision it works in.
#[expect(
    clippy::cast_possible_truncation,
    reason = "millimetres and pixels are small"
)]
fn four([x, y, z]: [f64; 3]) -> [f32; 4] {
    [x as f32, y as f32, z as f32, 0.0]
}
