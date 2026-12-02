//! How the Surface look is lit: evenly from the viewer's own eye, or from the upper left of
//! the picture with shadows and darker hollows. The light is fixed to the camera, so a scan
//! never falls into darkness as it is turned.

use volsa_core::{Affine, Patient, Voxel};

use crate::camera::Camera;
use crate::scene::{Look, SceneParams};
use crate::vector::{dot, moved, unit};
use crate::volume_params::{four, single};

/// How many pictures of a still, lit view are averaged before it is left as it is.
pub const PICTURES: u32 = 48;

/// Where the light stands, seen from the middle of the picture: this far to the left, this
/// far up and this far towards the viewer. A little in front, so that a surface facing the
/// viewer is well lit, and well to the side, so that shadows fall across the picture.
const TO_THE_LIGHT: [f64; 3] = [0.46, 0.46, 0.76];
/// How wide the light is, as the radius of its disc at a distance of 1: what gives a shadow
/// a soft edge, about a sixth as wide as the shadow is far from what throws it.
const DISC: f32 = 0.08;
/// How many steps a shadow's line is followed in, in full and while a slow device moves.
const SHADOW_STEPS: [f32; 2] = [24.0, 10.0];
/// How long the first step of a shadow's line is, in voxels: the line starts clear of the
/// surface already, and what is this near throws a shadow too sharp to see a finer step in.
const SHADOW_FIRST_VOXELS: f64 = 1.5;
/// How far a shadow's line is followed, as a share of the volume's own diagonal.
const SHADOW_REACH: f64 = 0.4;
/// How many short lines look for a hollow about each pixel, and in how many steps each is
/// followed, in full and while a slow device moves.
const HOLLOW_LINES: [f32; 2] = [3.0, 2.0];
const HOLLOW_STEPS: [f32; 2] = [3.0, 3.0];
/// How far those lines go, as a share of the volume's diagonal, and in voxels at the least.
const HOLLOW_REACH: f64 = 0.035;
const HOLLOW_LEAST_VOXELS: f64 = 8.0;
/// How much longer each step of a short line is than the one before. The same in
/// `light.wgsl`.
const HOLLOW_GROWTH: f64 = 1.6;

/// How the Surface look is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Light {
    /// From the viewer's own eye, as a headlamp: no shadows, and nothing that is not in the
    /// scan. The picture as it was before there was a choice.
    #[default]
    Even,
    /// From the upper left of the picture, a little in front, with soft shadows and darker
    /// hollows.
    Lit(Lit),
}

/// Which lit picture is drawn. A still view is the average of [`PICTURES`] pictures, each
/// with its lines moved by a different fixed amount; a moving one is the first alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lit {
    /// Which picture of the still view this is, counted from 0. Where a picture is drawn to
    /// be read back, it is the average of every picture up to this one.
    pub picture: u32,
    /// Whether shadows and hollows are followed in fewer, longer steps: for a moving picture
    /// on a device that would not otherwise keep up.
    pub rough: bool,
}

impl Light {
    /// A still, lit view when it has sharpened: the average of all its pictures.
    pub const SHARPENED: Self = Self::Lit(Lit {
        picture: PICTURES - 1,
        rough: false,
    });
    /// The first picture of a lit view, with its shadows in full.
    pub const FIRST: Self = Self::Lit(Lit {
        picture: 0,
        rough: false,
    });
}

/// The lit picture a scene asks for, if it asks for one the volume shader draws lit: its
/// light is lit and its look is a surface. The see-through and brightest-value looks are
/// drawn as they always were whatever the light.
pub fn drawn_lit(scene: &SceneParams) -> Option<Lit> {
    match (scene.light, scene.look) {
        (Light::Lit(lit), Look::Surface | Look::Parts) => Some(lit),
        _ => None,
    }
}

/// The light as the shader keeps it; the layout matches the last four rows of `Scene` in
/// `volume.wgsl`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct LightNumbers {
    /// The direction towards the light, of length 1, and 1 when the picture is lit.
    pub(crate) light: [f32; 4],
    /// The direction halfway between the light and the viewer, of length 1, and which
    /// picture of a still view this is.
    pub(crate) mirror: [f32; 4],
    /// A shadow's line: its first step in millimetres, how much longer each step is than the
    /// one before, how many steps, and the radius of the light's disc.
    pub(crate) shadow: [f32; 4],
    /// The short lines that look for hollows: the first step in millimetres, how many lines,
    /// and how many steps each.
    pub(crate) hollow: [f32; 4],
}

/// The numbers a scene's light gives the shader, for a volume whose voxels are `finest_mm`
/// apart at the least. All of them are zero in even light, and in a look the light leaves
/// alone.
pub(crate) fn light_numbers(
    scene: &SceneParams,
    to_voxel: &Affine<Patient, Voxel>,
    dims: [u32; 3],
    finest_mm: f64,
) -> LightNumbers {
    let Some(lit) = drawn_lit(scene) else {
        return LightNumbers::default();
    };
    let which = usize::from(lit.rough);
    let (towards, halfway) = directions(&scene.camera);
    let diagonal = diagonal_mm(to_voxel, dims);
    let pick = |of: [f32; 2]| of.get(which).copied().unwrap_or_default();
    let steps = pick(SHADOW_STEPS);
    let first = SHADOW_FIRST_VOXELS * finest_mm;
    let reach = (SHADOW_REACH * diagonal).max(first);
    let hollow_steps = pick(HOLLOW_STEPS);
    let hollow_reach = (HOLLOW_REACH * diagonal).max(HOLLOW_LEAST_VOXELS * finest_mm);
    let hollow_first = hollow_reach / steps_span(HOLLOW_GROWTH, f64::from(hollow_steps));
    #[expect(clippy::cast_precision_loss, reason = "a picture's number is small")]
    let picture = lit.picture as f32;
    let [x, y, z, _] = four(halfway);
    let [lx, ly, lz, _] = four(towards);
    LightNumbers {
        light: [lx, ly, lz, 1.0],
        mirror: [x, y, z, picture],
        shadow: [
            single(first),
            single(growth(first, reach, f64::from(steps))),
            steps,
            DISC,
        ],
        hollow: [single(hollow_first), pick(HOLLOW_LINES), hollow_steps, 0.0],
    }
}

/// The direction towards the light and the direction halfway between the light and the
/// viewer, in the patient, each of length 1. The light is fixed to the camera: up, to the
/// left and towards the viewer.
pub(crate) fn directions(camera: &Camera) -> ([f64; 3], [f64; 3]) {
    let [right, down, forward] = camera.axes();
    let [left, up, near] = TO_THE_LIGHT;
    let towards = moved(
        moved(right.map(|part| -left * part), -up, down),
        -near,
        forward,
    );
    let towards = unit(towards).unwrap_or(forward.map(|part| -part));
    let halfway = moved(towards, -1.0, forward);
    (towards, unit(halfway).unwrap_or(towards))
}

/// How long the volume is from one corner to the opposite one, in millimetres.
fn diagonal_mm(to_voxel: &Affine<Patient, Voxel>, dims: [u32; 3]) -> f64 {
    let axes: [fn([f64; 3]) -> f64; 3] =
        [|[col, _, _]| col, |[_, row, _]| row, |[_, _, slice]| slice];
    let sides = axes.into_iter().zip(dims).map(|(pick, count)| {
        // How many voxels a millimetre crosses along this axis at the most.
        let row = to_voxel.columns().map(pick);
        let per_mm = dot(row, row).sqrt();
        if per_mm > 0.0 {
            f64::from(count) / per_mm
        } else {
            0.0
        }
    });
    sides.map(|side| side * side).sum::<f64>().sqrt()
}

/// How far `steps` steps go when the first is 1 long and each is `growth` times the one
/// before.
fn steps_span(growth: f64, steps: f64) -> f64 {
    if (growth - 1.0).abs() < 1.0e-9 {
        steps
    } else {
        (growth.powf(steps) - 1.0) / (growth - 1.0)
    }
}

/// How much longer each step must be than the one before for `steps` steps, the first
/// `first` long, to go `reach` in all: 1 when even steps already reach that far, and never
/// more than doubling.
fn growth(first: f64, reach: f64, steps: f64) -> f64 {
    let wanted = reach / first;
    if !(wanted.is_finite() && wanted > steps) {
        return 1.0;
    }
    let (mut low, mut high) = (1.0, 2.0);
    for _ in 0..40 {
        let middle = f64::midpoint(low, high);
        if steps_span(middle, steps) < wanted {
            low = middle;
        } else {
            high = middle;
        }
    }
    high
}

#[cfg(test)]
mod tests;
