//! How alike two scans are where one lies over the other: the information they share, from a
//! joint histogram of their values, whatever the brightness of each tissue in each.

use rayon::prelude::*;
use volsa_core::{Affine, Patient, Point, Volume, Voxel};

use super::rigid::Rigid;

/// Bins of each scan's values in the joint histogram. 32 by 32 is 1,024 cells: at the
/// coarsest copy, some 20,000 voxels overlap, near twenty to a cell, few enough empty cells
/// that the measure is not ruled by chance; more bins would sharpen it only on the finer
/// copies, which are not where a fit goes wrong. 32 is the number most often used for
/// mutual information between scans of a head.
pub(super) const BINS: usize = 32;

/// The share of a scan's voxels, from the brightest, left out of setting its brightest bin:
/// a few very bright voxels would otherwise squeeze the rest into a few bins.
const BRIGHTEST_LEFT_OUT: f64 = 0.005;

/// The most voxels the brightest share is found among.
const RANGE_SAMPLES: usize = 1 << 18;

/// Voxels of the first copy tallied together on one thread: a whole number of rows, fixed by
/// the copy's size alone, so that the sums are added in the same order on any processor.
const VOXELS_A_PIECE: usize = 8192;

/// The first scan's copy: each voxel's bin, how much it counts, and where it lies.
pub(super) struct Fixed {
    dims: [u32; 3],
    to_patient: Affine<Voxel, Patient>,
    bins: Vec<u8>,
    /// How much each voxel counts, from 0 to 1: the share of it within the mask; every
    /// voxel counts whole without one.
    weights: Option<Vec<f32>>,
    /// The sum of the weights: how many voxels count.
    counted: f64,
}

/// The second scan's copy: each voxel's value as a place among the bins, from 0 to
/// `BINS - 1`, so that blending neighbours blends places.
pub(super) struct Moving {
    dims: [u32; 3],
    from_patient: Affine<Patient, Voxel>,
    places: Vec<f32>,
}

/// How alike the two copies are with one fit, and how much of the first the second covers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Likeness {
    /// The entropy correlation coefficient: twice the information the two share over the sum
    /// of what each holds. 0 when knowing one says nothing of the other, 1 when it says all.
    pub value: f64,
    /// The share of the first copy's voxels that lie within the second.
    pub covered: f64,
}

/// The values from which a scan's lowest bin starts and at which its highest ends: its least
/// value and the value only a few voxels are brighter than. `None` for a scan of one value.
pub(super) fn value_range(copy: &Volume) -> Option<(f32, f32)> {
    let finite = || copy.values().iter().copied().filter(|v| v.is_finite());
    let least = finite().reduce(f32::min)?;
    let most = finite().reduce(f32::max)?;
    // The brightest share is found among every so many voxels, a quarter of a million at
    // most: as well as among all, and in a few milliseconds.
    let every = copy.values().len() / RANGE_SAMPLES + 1;
    let mut values: Vec<f32> = finite().step_by(every).collect();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of a length, from 0 to the length"
    )]
    let at = ((values.len() as f64 - 1.0) * (1.0 - BRIGHTEST_LEFT_OUT)) as usize;
    let (_, high, _) = values.select_nth_unstable_by(at, f32::total_cmp);
    let high = if *high > least { *high } else { most };
    (high > least).then_some((least, high))
}

/// Where a value lies among the bins, from 0 to `BINS - 1`; values that are not numbers
/// are taken as the least.
fn place(value: f32, (low, high): (f32, f32)) -> f32 {
    let top = (BINS - 1) as f32;
    let share = (value - low) / (high - low);
    if share.is_nan() {
        0.0
    } else {
        (share * top).clamp(0.0, top)
    }
}

impl Fixed {
    /// The first copy, its values put in bins between `range`, each voxel counted by the
    /// mask's copy where there is one (values from 0 to 1; others are held to that).
    pub(super) fn new(copy: &Volume, range: (f32, f32), mask: Option<&Volume>) -> Self {
        let weights: Option<Vec<f32>> = mask.map(|mask| {
            mask.values()
                .iter()
                .map(|w| if w.is_nan() { 0.0 } else { w.clamp(0.0, 1.0) })
                .collect()
        });
        let counted = weights
            .as_ref()
            .map_or(copy.values().len() as f64, |weights| {
                weights.iter().copied().map(f64::from).sum()
            });
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a place from 0 to 31, rounded to the nearest"
        )]
        let bin = |value: f32| place(value, range).round() as u8;
        Self {
            dims: copy.dims(),
            to_patient: copy.voxel_to_patient(),
            bins: copy.values().iter().map(|v| bin(*v)).collect(),
            weights,
            counted,
        }
    }
}

impl Moving {
    /// The second copy, its values made places among bins between `range`.
    pub(super) fn new(copy: &Volume, range: (f32, f32)) -> Self {
        Self {
            dims: copy.dims(),
            from_patient: copy.patient_to_voxel(),
            places: copy.values().iter().map(|v| place(*v, range)).collect(),
        }
    }

    /// The place among the bins at a point of this copy's voxel grid, blended from the eight
    /// voxels around it, and how much the point counts: `None` more than half a voxel
    /// outside, as [`crate::sample`] has it.
    fn at(&self, x: f64, y: f64, z: f64) -> Option<(f32, f64)> {
        let [cols, rows, slices] = self.dims;
        let (c0, c1, fc, wc) = between(x, cols)?;
        let (r0, r1, fr, wr) = between(y, rows)?;
        let (s0, s1, fs, ws) = between(z, slices)?;
        let (cols, rows) = (cols as usize, rows as usize);
        let read = |c: usize, r: usize, s: usize| {
            self.places
                .get((s * rows + r) * cols + c)
                .copied()
                .unwrap_or(0.0)
        };
        let mix = |from: f32, to: f32, part: f32| from + (to - from) * part;
        let line = |r, s| mix(read(c0, r, s), read(c1, r, s), fc);
        let plane = |s| mix(line(r0, s), line(r1, s), fr);
        Some((mix(plane(s0), plane(s1), fs), wc * wr * ws))
    }
}

/// The two voxels a coordinate lies between along one side of `count`, how far towards the
/// second, and how much the point counts: `None` more than half a voxel outside, and less
/// than whole within a voxel of the outer edge, down to nothing at it. So a voxel of the first
/// copy comes into the histogram gradually as the second is moved over it, and the likeness
/// changes smoothly with the fit where the second ends inside the first, as a slab does;
/// counted whole or not at all, every voxel crossing the edge would make a small jump.
fn between(coord: f64, count: u32) -> Option<(usize, usize, f32, f64)> {
    let last = f64::from(count.checked_sub(1)?);
    if !(-0.5..=last + 0.5).contains(&coord) {
        return None;
    }
    let within = coord.clamp(0.0, last);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held between 0 and the last voxel first; a fraction from 0 to 1"
    )]
    let (low, part) = (within.floor() as usize, (within - within.floor()) as f32);
    let counts = (coord + 0.5).min(last + 0.5 - coord).clamp(0.0, 1.0);
    Some((low, (low + 1).min(count as usize - 1), part, counts))
}

/// How alike the copies are when the second is laid over the first by `rigid`. `parts` is
/// room for the pieces' histograms, kept from one likeness to the next so that none is made
/// anew each time.
pub(super) fn likeness(
    fixed: &Fixed,
    moving: &Moving,
    rigid: &Rigid,
    parts: &mut Vec<f64>,
) -> Likeness {
    let onto = fixed
        .to_patient
        .then(&rigid.first_to_second())
        .then(&moving.from_patient);
    let [cols, rows, slices] = fixed.dims.map(|count| count as usize);
    let lines = rows * slices;
    let per_piece = (VOXELS_A_PIECE / cols.max(1)).max(1);
    parts.clear();
    parts.resize(lines.div_ceil(per_piece) * BINS * BINS, 0.0);
    parts
        .par_chunks_mut(BINS * BINS)
        .enumerate()
        .for_each(|(piece, joint)| {
            let first = piece * per_piece;
            tally(
                fixed,
                moving,
                &onto,
                first..(first + per_piece).min(lines),
                joint,
            );
        });
    // Added in the order of the pieces, whichever thread made each.
    let mut joint = vec![0.0; BINS * BINS];
    for piece in parts.chunks(BINS * BINS) {
        for (sum, part) in joint.iter_mut().zip(piece) {
            *sum += part;
        }
    }
    let inside: f64 = joint.iter().sum();
    let counted = fixed.counted;
    Likeness {
        value: shared_share(&joint, inside),
        covered: if counted > 0.0 {
            (inside / counted).min(1.0)
        } else {
            0.0
        },
    }
}

/// The joint histogram of one piece of the first copy's rows (counted through the slices):
/// each voxel that lands in the second copy shares a count between the two bins either side
/// of the blended place, so that the histogram changes smoothly as the fit does.
fn tally(
    fixed: &Fixed,
    moving: &Moving,
    onto: &Affine<Voxel, Voxel>,
    lines: std::ops::Range<usize>,
    joint: &mut [f64],
) {
    let [cols, rows, _] = fixed.dims.map(|count| count as usize);
    let [[across_x, across_y, across_z], _, _] = onto.columns();
    for line in lines {
        let start = onto.apply(Point::new(0.0, (line % rows) as f64, (line / rows) as f64));
        let span = line * cols..(line + 1) * cols;
        let Some(bins) = fixed.bins.get(span.clone()) else {
            continue;
        };
        let weights = fixed.weights.as_ref().and_then(|all| all.get(span));
        for (col, bin) in bins.iter().enumerate() {
            let weight = weights.map_or(1.0, |line| line.get(col).copied().map_or(0.0, f64::from));
            if weight <= 0.0 {
                continue;
            }
            let along = col as f64;
            let (x, y, z) = (
                start.x + across_x * along,
                start.y + across_y * along,
                start.z + across_z * along,
            );
            let Some((at, counts)) = moving.at(x, y, z) else {
                continue;
            };
            let weight = weight * counts;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a place from 0 to 31"
            )]
            let low = (at.floor() as usize).min(BINS - 2);
            let part = f64::from(at - low as f32);
            let row = usize::from(*bin) * BINS + low;
            if let Some(here) = joint.get_mut(row) {
                *here += weight * (1.0 - part);
            }
            if let Some(next) = joint.get_mut(row + 1) {
                *next += weight * part;
            }
        }
    }
}

/// The entropy correlation coefficient of a joint histogram of `total` counts.
fn shared_share(joint: &[f64], total: f64) -> f64 {
    if total < 1.0 {
        return 0.0;
    }
    let entropy = |counts: &mut dyn Iterator<Item = f64>| -> f64 {
        counts
            .filter(|count| *count > 0.0)
            .map(|count| {
                let p = count / total;
                -p * p.ln()
            })
            .sum()
    };
    let first: Vec<f64> = joint.chunks(BINS).map(|row| row.iter().sum()).collect();
    let second: Vec<f64> = (0..BINS)
        .map(|bin| joint.iter().skip(bin).step_by(BINS).sum())
        .collect();
    let (h_first, h_second) = (
        entropy(&mut first.into_iter()),
        entropy(&mut second.into_iter()),
    );
    let h_joint = entropy(&mut joint.iter().copied());
    let each = h_first + h_second;
    if each <= 0.0 {
        0.0
    } else {
        (2.0 * (each - h_joint) / each).clamp(0.0, 1.0)
    }
}

/// The brightness-weighted middle of a copy: each voxel weighs what it holds above the
/// copy's least value. The middle of the grid for a copy of one value.
pub(super) fn centre_of_brightness(copy: &Volume) -> Point<Patient> {
    let [cols, rows, _] = copy.dims().map(|count| count as usize);
    let least = copy.values().iter().copied().fold(f32::INFINITY, f32::min);
    let (mut sums, mut weights) = ([0.0_f64; 3], 0.0);
    for (at, value) in copy.values().iter().enumerate() {
        let weight = f64::from(value - least);
        if weight.is_finite() && weight > 0.0 {
            let voxel = [at % cols, at / cols % rows, at / (cols * rows)];
            for (sum, coord) in sums.iter_mut().zip(voxel) {
                *sum += weight * coord as f64;
            }
            weights += weight;
        }
    }
    let [x, y, z] = if weights > 0.0 {
        sums.map(|sum| sum / weights)
    } else {
        copy.dims().map(|count| (f64::from(count) - 1.0) / 2.0)
    };
    let voxel = Point::new(x, y, z);
    copy.voxel_to_patient().apply(voxel)
}
