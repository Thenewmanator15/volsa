//! A made-up head, for tests here and in the crates above, and for the made-up scans the
//! application's examples write.
//!
//! Real scans never enter the repository, so the scans a fit is tried on are made here: a head
//! of nested ellipsoids (scalp, skull, fluid, grey and white matter) with parts set off the
//! middle and unlike on the two sides (two ventricles of different sizes, a bright and a dark
//! spot, eyes, a nose, a cerebellum, a neck), so that every turn of it can be seen. Every
//! number is made up. It can be placed anywhere in the patient, given a small change (one
//! extra bead), given noise of its own, and have its neck placed apart from the rest, as a
//! neck bends between visits.

use rayon::prelude::*;
use volsa_core::{Affine, Patient, Point, Volume, Voxel};

use crate::fit::Rigid;

mod field;
use field::{noise, smooth};

/// One part of the head: an ellipsoid of one value, in the head's own millimetres (x to the
/// head's left, y to the back, z up, the middle of the head at 0).
struct Part {
    centre: [f64; 3],
    half_axes: [f64; 3],
    /// Its brightness in the T1 look.
    value: f32,
    /// What it is made of, which sets its brightness in the other looks.
    tissue: Tissue,
    /// Whether it is of the neck.
    neck: bool,
}

const fn part(centre: [f64; 3], half_axes: [f64; 3], value: f32, tissue: Tissue) -> Part {
    Part {
        centre,
        half_axes,
        value,
        tissue,
        neck: false,
    }
}

/// What a part of the head is made of.
#[derive(Clone, Copy)]
enum Tissue {
    Muscle,
    Fat,
    Bone,
    Csf,
    Grey,
    White,
    Cerebellum,
    Fluid,
    Bright,
    Dark,
    Bead,
}

/// How a kind of MRI scan shows the head: the brightness of each tissue. Every number is
/// made up, in the order of the tissues each look ranks them in, not in any scanner's units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// White matter brighter than grey, fluid dark.
    T1,
    /// Fluid bright, white matter darker than grey.
    T2,
    /// As T2, the fluid made dark.
    Flair,
    /// Little contrast between tissues; fluid and grey matter both bright.
    Pd,
    /// Fat dark and little detail, as a diffusion scan; its scans are coarse and noisy.
    Diffusion,
    /// Nothing of the head: noise everywhere, standing for a map of phase.
    Noise,
}

impl Look {
    /// The brightness of a part in this look; the T1 look keeps each part's own.
    fn value(self, part: &Part) -> f32 {
        // Muscle, fat, bone, fluid round the brain, grey, white, cerebellum, fluid within,
        // a bright spot, a dark spot, the bead.
        let table: [f32; 11] = match self {
            Self::T1 => return part.value,
            Self::T2 => [
                300., 480., 80., 900., 620., 440., 560., 950., 320., 820., 220.,
            ],
            Self::Flair => [
                340., 580., 90., 120., 660., 520., 600., 100., 920., 300., 950.,
            ],
            Self::Pd => [
                520., 700., 120., 760., 800., 680., 740., 780., 900., 560., 860.,
            ],
            Self::Diffusion => [
                180., 60., 40., 280., 720., 640., 680., 260., 1000., 480., 900.,
            ],
            Self::Noise => return 0.0,
        };
        table.get(part.tissue as usize).copied().unwrap_or(0.0)
    }
}

/// The parts, each drawn over those before it.
const PARTS: [Part; 15] = [
    Part {
        neck: true,
        ..part(
            [0.0, 15.0, -88.0],
            [40.0, 46.0, 46.0],
            430.0,
            Tissue::Muscle,
        )
    },
    Part {
        neck: true,
        ..part(
            [0.0, -40.0, -62.0],
            [34.0, 28.0, 18.0],
            470.0,
            Tissue::Muscle,
        )
    },
    part([0.0, 0.0, 0.0], [76.0, 96.0, 86.0], 520.0, Tissue::Fat),
    part([0.0, -96.0, -22.0], [13.0, 16.0, 24.0], 520.0, Tissue::Fat),
    part([0.0, 0.0, 2.0], [71.0, 91.0, 81.0], 110.0, Tissue::Bone),
    part([0.0, 0.0, 4.0], [66.0, 86.0, 76.0], 260.0, Tissue::Csf),
    part([0.0, 2.0, 6.0], [63.0, 83.0, 72.0], 640.0, Tissue::Grey),
    part([2.0, 6.0, 10.0], [47.0, 64.0, 50.0], 860.0, Tissue::White),
    part(
        [-4.0, 58.0, -40.0],
        [34.0, 20.0, 18.0],
        720.0,
        Tissue::Cerebellum,
    ),
    part([9.0, 2.0, 14.0], [6.0, 24.0, 11.0], 240.0, Tissue::Fluid),
    part([-10.0, 6.0, 11.0], [5.0, 19.0, 9.0], 240.0, Tissue::Fluid),
    part(
        [31.0, -38.0, 28.0],
        [11.0, 8.0, 13.0],
        980.0,
        Tissue::Bright,
    ),
    part([-36.0, 44.0, -14.0], [12.0, 9.0, 7.0], 380.0, Tissue::Dark),
    part(
        [30.0, -80.0, -12.0],
        [11.0, 11.0, 10.0],
        180.0,
        Tissue::Fluid,
    ),
    part(
        [-28.0, -79.0, -10.0],
        [10.0, 11.0, 11.0],
        180.0,
        Tissue::Fluid,
    ),
];

/// The extra bead of a changed head: a small bright ball.
const BEAD: Part = part([-22.0, -28.0, 38.0], [4.0, 4.0, 4.0], 1150.0, Tissue::Bead);

/// How wide an edge between parts is, in millimetres: values blend across it, as a scanner's
/// voxels blend what they straddle.
const EDGE_MM: f64 = 1.2;

/// The made-up head, placed in the patient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Head {
    /// Where the head lies: from the head's own millimetres to the patient's. With
    /// [`Rigid::NONE`] the middle of the head is at the patient's origin, upright.
    pub placed: Rigid,
    /// How the neck is bent, in the head's own millimetres, before the head is placed: a neck
    /// that bends between visits. `None` for a neck as the rest of the head lies.
    pub neck: Option<Rigid>,
    /// Whether the head has the extra bead: the small change between two dates.
    pub bead: bool,
    /// How far noise takes a voxel's value either way, at most.
    pub noise: f32,
    /// Which noise: two scans of one head on two dates have different noise.
    pub seed: u64,
    /// How the scanner's brightness slopes across the patient, as real scans of the head do:
    /// the share by which a value is brighter for each millimetre along the patient's x, y
    /// and z from the patient's origin. `[0.0; 3]` for none.
    pub shading: [f64; 3],
    /// How the scan shows the head.
    pub look: Look,
    /// How bright the ghosts of the head are, as a share of it: copies of the head 128 mm
    /// before and behind it along the patient's y, lying in the air as a scanner's ghosts do.
    /// 0 for none.
    pub ghosts: f32,
    /// How much the brightness within each tissue varies, as a share, over some 6 mm: the
    /// texture of the tissue, moving with the head, and drawn differently in each look.
    pub texture: f32,
    /// How much the brightness varies, as a share, over some 30 mm in the patient: what one
    /// visit's scanner does that another's does not, beyond a slope.
    pub blotches: f32,
    /// How much softer, in millimetres, every edge between tissues is than the 1.2 mm of
    /// the head's own.
    pub soft_mm: f64,
}

impl Head {
    /// The head placed by `placed`, with no change, no noise, no shading and the neck with the
    /// rest.
    pub fn new(placed: Rigid) -> Self {
        Self {
            placed,
            neck: None,
            bead: false,
            noise: 0.0,
            seed: 0,
            shading: [0.0; 3],
            look: Look::T1,
            ghosts: 0.0,
            texture: 0.0,
            blotches: 0.0,
            soft_mm: 0.0,
        }
    }

    /// The value of the head at a point of the patient, shaded, with no noise; 0 outside it.
    pub fn value(&self, at: Point<Patient>) -> f32 {
        let own = self.placed.second_to_first().apply(at);
        let neck_own = self
            .neck
            .map_or(own, |neck| neck.second_to_first().apply(own));
        let mut value = 0.0;
        let bead = self.bead.then_some(&BEAD);
        for part in PARTS.iter().chain(bead) {
            let point = if part.neck { neck_own } else { own };
            let inside = inside(part, point, EDGE_MM + self.soft_mm);
            if inside > 0.0 {
                value += (self.look.value(part) - value) * inside;
            }
        }
        let [sx, sy, sz] = self.shading;
        #[expect(clippy::cast_possible_truncation, reason = "a share near 1")]
        let shade = (1.0 + sx * at.x + sy * at.y + sz * at.z).max(0.0) as f32;
        let mut value = value * shade;
        if self.texture > 0.0 {
            let seed = 101 + self.look as u64;
            value *= 1.0 + self.texture * smooth(seed, [own.x, own.y, own.z], 6.0);
        }
        if self.blotches > 0.0 {
            let seed = 7919 + self.seed;
            value *= 1.0 + self.blotches * smooth(seed, [at.x, at.y, at.z], 30.0);
        }
        value
    }

    /// The mean value of the head through a voxel, at `steps` points along each of its axes.
    fn through(
        &self,
        to_patient: Affine<Voxel, Patient>,
        voxel: Point<Voxel>,
        steps: [usize; 3],
    ) -> f32 {
        let [a, b, c] = steps;
        let offset = |k: usize, of: usize| (k as f64 + 0.5) / of as f64 - 0.5;
        let mut sum = 0.0;
        for i in 0..a {
            for j in 0..b {
                for k in 0..c {
                    let at = Point::new(
                        voxel.x + offset(i, a),
                        voxel.y + offset(j, b),
                        voxel.z + offset(k, c),
                    );
                    sum += self.value(to_patient.apply(at));
                }
            }
        }
        #[expect(clippy::cast_precision_loss, reason = "a few points")]
        let count = (a * b * c).max(1) as f32;
        sum / count
    }

    /// The head on a grid of `dims` placed by `voxel_to_patient`, noise and all, made on
    /// every thread. `None` when the grid cannot be a volume.
    pub fn volume(
        &self,
        dims: [u32; 3],
        voxel_to_patient: Affine<Voxel, Patient>,
    ) -> Option<Volume> {
        let [cols, rows, slices] = dims.map(|count| count as usize);
        let in_slice = cols.checked_mul(rows)?;
        let mut values = vec![0.0_f32; in_slice.checked_mul(slices)?];
        // A voxel thicker than 2 mm along an axis is the mean of the head through it, as a thick
        // slice is, not its value at the middle.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a few"
        )]
        let steps = voxel_to_patient
            .columns()
            .map(|[x, y, z]| ((x * x + y * y + z * z).sqrt() / 1.5).ceil().max(1.0) as usize);
        values
            .par_chunks_mut(in_slice.max(1))
            .enumerate()
            .for_each(|(slice, out)| {
                for (at, value) in out.iter_mut().enumerate() {
                    let voxel = Point::new((at % cols) as f64, (at / cols) as f64, slice as f64);
                    let place = voxel_to_patient.apply(voxel);
                    let index = (slice * in_slice + at) as u64;
                    *value = if self.look == Look::Noise {
                        1000.0 * noise(self.seed, index)
                    } else {
                        let ghost =
                            |by: f64| self.value(Point::new(place.x, place.y + by, place.z));
                        let ghosts = if self.ghosts > 0.0 {
                            self.ghosts * (ghost(128.0) + ghost(-128.0))
                        } else {
                            0.0
                        };
                        self.through(voxel_to_patient, voxel, steps)
                            + ghosts
                            + self.noise * noise(self.seed, index)
                    };
                }
            });
        Volume::new(dims, values, voxel_to_patient)
    }
}

/// A grid of `dims` voxels `spacing` millimetres apart along the patient's axes, its middle
/// at the patient's origin: where the made-up head is when placed by [`Rigid::NONE`].
pub fn centred(dims: [u32; 3], spacing: [f64; 3]) -> Affine<Voxel, Patient> {
    let [sx, sy, sz] = spacing;
    let [ox, oy, oz] = [0, 1, 2].map(|axis| {
        let count = dims.get(axis).copied().map_or(1.0, f64::from);
        let apart = spacing.get(axis).copied().unwrap_or(1.0);
        -(count - 1.0) / 2.0 * apart
    });
    Affine::from_columns([sx, 0.0, 0.0], [0.0, sy, 0.0], [0.0, 0.0, sz], [ox, oy, oz])
}

/// How much of a point is inside a part, from 0 to 1, blended over `edge_mm` at its edge.
fn inside(part: &Part, at: Point<Patient>, edge_mm: f64) -> f32 {
    let [cx, cy, cz] = part.centre;
    let [ax, ay, az] = part.half_axes;
    let q = [(at.x - cx) / ax, (at.y - cy) / ay, (at.z - cz) / az];
    let r = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    if r > 1.5 {
        return 0.0;
    }
    if r < 0.5 {
        return 1.0;
    }
    // The distance to the surface, near it, is how far r is from 1 over how fast r grows.
    let [qx, qy, qz] = q;
    let growth = ((qx / ax).powi(2) + (qy / ay).powi(2) + (qz / az).powi(2)).sqrt() / r;
    let distance = (r - 1.0) / growth;
    #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
    let share = (0.5 - distance / edge_mm).clamp(0.0, 1.0) as f32;
    share
}

#[cfg(test)]
mod tests;
