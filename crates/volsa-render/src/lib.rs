//! GPU drawing of image slices, and the camera a volume is seen from.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)] // any `unsafe` here carries a SAFETY comment
#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]
#![cfg_attr(test, allow(clippy::float_cmp))] // tests compare against exactly representable values

mod averaged;
mod camera;
mod colour;
mod colour_bar;
mod colour_table;
mod drawing;
mod gpu;
mod handle;
mod labels;
mod ledger;
mod light;
mod lit_picture;
mod lost;
mod offscreen;
mod offscreen_scene;
mod on_device;
mod parts_pipeline;
mod pick;
mod plane_pipeline;
mod plane_view;
mod prepared;
mod scene;
mod second;
mod section;
mod slice_labels;
mod slice_pipeline;
mod slice_shader;
mod smoothed;
#[cfg(test)]
mod testing;
mod timing;
mod upload;
mod vector;
mod view;
mod volume_params;
mod volume_pipeline;
mod volume_shader;
mod volume_texture;

pub use averaged::Averaged;
pub use camera::{
    Camera, MAX_MM_PER_PX, MIN_MM_PER_PX, NamedView, ORBIT_DEGREES_PER_PX, turntable,
};
pub use colour::{Colour, ColourMap, ENTRIES};
pub use colour_bar::{ColourBar, ColourBarShader};
pub use colour_table::ColourTable;
pub use gpu::has_a_vulkan_card;
pub use gpu::memory_hints;
pub use gpu::render_state_without_a_window;
pub use gpu::wanted_features;
pub use handle::{Handle, cut_handle, drag_to_mm, on_screen, slice_drag_to_scroll, slice_outline};
pub use labels::{FILL, LabelsOnDevice, LabelsUpload, LabelsUploadState, Overlay, PartLook};
pub use ledger::{Answer, Ledger, OnCard};
pub use light::{Light, Lit, PICTURES as LIT_PICTURES, drawn_lit};
pub use lit_picture::LitPicture;
pub use lost::DeviceWatch;
pub use offscreen::{Headless, render_to_rgba};
pub use offscreen_scene::HeadlessScene;
pub use parts_pipeline::PartsPipeline;
pub use pick::{pick, pick_part, surface_threshold};
pub use plane_pipeline::{PlanePipeline, PlaneShader, SecondLayer};
pub use plane_view::{MAX_PLANE_ZOOM, MIN_PLANE_ZOOM, PlaneView};
pub use prepared::{MAX_VOLUME_BYTES, Prepared};
pub use scene::{CutPlane, Look, MAX_CUTS, SceneParams, SlicePlane};
pub use second::{SecondOnCard, SecondVolume, fits_one_texture};
pub use section::{box_section, position_cross};
pub use slice_pipeline::{RenderError, SliceNumbers, SlicePipeline};
pub use slice_shader::SliceShader;
pub use smoothed::{Smoothed, SmoothedTexture};
pub use timing::CardTimer;
pub use upload::{CardRoom, UPLOAD_BYTES_A_FRAME, UploadState, card_mapping};
pub use view::{MAX_ZOOM, MIN_ZOOM, ViewTransform};
pub use volume_pipeline::{PICTURE_FORMAT, VolumePipeline};
