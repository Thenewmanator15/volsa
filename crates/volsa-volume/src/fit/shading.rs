//! Evening out the slope of a scan's brightness before it is compared.
//!
//! A scanner's brightness slopes gently across a head, and differently on another day, as
//! the coils lie differently. The tissue then has one brightness at one side of a scan and
//! another at the other, and the likeness is highest a millimetre or two from the true fit,
//! where the two slopes match best: on made-up pairs whose slopes went 10 to 20 per cent
//! different ways, scans already lined up were fitted 1.0 to 1.3 mm off. The slope is
//! estimated from neighbouring voxels of the head within one tissue (see `slope`), and
//! divided out.

use rayon::prelude::*;
use volsa_core::{Point, Volume};

use super::copies::GaveUp;
use super::likeness::value_range;

/// Voxels brighter than this share of the scan's range above its least value are the head;
/// the rest is air, whose brightness says nothing of the slope.
const HEAD_FROM: f32 = 0.15;

/// The most a slope may change the brightness from the middle of the scan to 100 mm away,
/// as a share: a slope steeper than any coil gives is taken for the head itself, not
/// evened out.
const STEEPEST: f64 = 0.5;

/// `copy` with the slope of its brightness divided out, about its middle, a slice to a thread.
/// The copy as it is when its range is of one value, or the slope cannot be found.
pub(super) fn evened(
    copy: &Volume,
    head: Option<&Volume>,
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<Volume, GaveUp> {
    let Some((least, most)) = value_range(copy) else {
        return Ok(copy.clone());
    };
    let Some(slope) = slope(copy, head, (least, most), give_up)? else {
        return Ok(copy.clone());
    };
    let middle = copy.centre();
    let [cols, rows, _] = copy.dims().map(|count| count as usize);
    let in_slice = (cols * rows).max(1);
    let to_patient = copy.voxel_to_patient();
    let mut values = copy.values().to_vec();
    values
        .par_chunks_mut(in_slice)
        .enumerate()
        .for_each(|(slice, line)| {
            for (within, value) in line.iter_mut().enumerate() {
                let place = to_patient.apply(voxel_of(slice * in_slice + within, cols, rows));
                let off = [place.x - middle.x, place.y - middle.y, place.z - middle.z];
                let rise: f64 = off
                    .iter()
                    .zip(slope)
                    .map(|(along, per_mm)| along * per_mm)
                    .sum();
                #[expect(clippy::cast_possible_truncation, reason = "a share near 1")]
                let gain = (-rise).exp() as f32;
                *value = least + (*value - least) * gain;
            }
        });
    if give_up() {
        return Err(GaveUp);
    }
    Ok(Volume::new(copy.dims(), values, to_patient).unwrap_or_else(|| copy.clone()))
}

fn voxel_of(at: usize, cols: usize, rows: usize) -> Point<volsa_core::Voxel> {
    Point::new(
        (at % cols) as f64,
        (at / cols % rows) as f64,
        (at / (cols * rows)) as f64,
    )
}

/// Neighbouring voxels whose logarithms of brightness differ by more than this lie either
/// side of an edge between tissues, and say nothing of the slope.
const EDGE: f64 = 0.1;

/// The slope of the logarithm of the head's brightness along the patient's x, y and z, per
/// millimetre: the mean difference between neighbours within one tissue, along each axis of
/// the grid. Within a tissue the brightness changes only by the slope; across an edge it
/// changes by the tissues, which a plane through all of the head would take for a slope, and
/// differently in each kind of scan. `None` with too few neighbours, or a slope too steep.
/// The sums are made a slice to a thread and added in the order of the slices.
fn slope(
    copy: &Volume,
    head: Option<&Volume>,
    (least, most): (f32, f32),
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<Option<[f64; 3]>, GaveUp> {
    let from = least + HEAD_FROM * (most - least);
    let logged: Vec<f64> = copy
        .values()
        .iter()
        .enumerate()
        .map(|(at, value)| {
            let of_head = head.is_none_or(|head| head.values().get(at).is_some_and(|w| *w > 0.5));
            if of_head && *value > from {
                f64::from(value - least).ln()
            } else {
                f64::NAN
            }
        })
        .collect();
    let [cols, rows, slices] = copy.dims().map(|count| count as usize);
    let in_slice = cols * rows;
    let columns = copy.voxel_to_patient().columns();
    let mut slope = [0.0; 3];
    for (axis, (column, apart)) in columns.iter().zip(copy.spacing_mm()).enumerate() {
        let stride = [1, cols, in_slice].get(axis).copied().unwrap_or(1);
        let ends = [cols, rows, slices].get(axis).copied().unwrap_or(1);
        let parts: Vec<(f64, f64)> = (0..slices)
            .into_par_iter()
            .map(|slice| {
                let lines = (stride, ends);
                (!give_up()).then(|| differences(&logged, slice * in_slice, in_slice, lines))
            })
            .collect::<Option<_>>()
            .ok_or(GaveUp)?;
        let (sum, count) = parts
            .iter()
            .fold((0.0, 0.0), |(sum, count), (s, c)| (sum + s, count + c));
        if count < 64.0 || apart <= 0.0 {
            return Ok(None);
        }
        let step = sum / count;
        // Per millimetre along this axis, laid along the patient's axes.
        let along = step / apart;
        for (part, direction) in slope.iter_mut().zip(column) {
            *part += along * direction / apart;
        }
    }
    let [a, b, c] = slope;
    let steepness = (a * a + b * b + c * c).sqrt() * 100.0;
    Ok((steepness.is_finite() && steepness <= STEEPEST).then_some(slope))
}

/// The sum and the count of the differences, within one tissue, between each cell of one
/// slice (`count` cells from `first`) and the next along `stride`, of `ends` cells an axis.
fn differences(
    logged: &[f64],
    first: usize,
    count: usize,
    (stride, ends): (usize, usize),
) -> (f64, f64) {
    let (mut sum, mut n) = (0.0, 0.0);
    for at in first..first + count {
        // The last cell along the axis has no next one: the cell after it is of another line.
        if (at / stride) % ends.max(1) + 1 == ends {
            continue;
        }
        let (Some(here), Some(next)) = (logged.get(at), logged.get(at + stride)) else {
            continue;
        };
        let step = next - here;
        if step.abs() < EDGE {
            sum += step;
            n += 1.0;
        }
    }
    (sum, n)
}

#[cfg(test)]
mod tests {
    use volsa_core::Affine;

    use super::*;

    /// Shows WP-F11.
    #[test]
    fn a_slope_of_brightness_is_divided_out() {
        // A block of 500 on air, 20 per cent brighter for every 100 mm along x.
        let dims = [40, 30, 20];
        let to_patient: Affine<volsa_core::Voxel, volsa_core::Patient> = Affine::from_columns(
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, 0.0, 2.0],
            [-40.0, -30.0, -20.0],
        );
        let values = (0..40 * 30 * 20)
            .map(|at| {
                let p = to_patient.apply(voxel_of(at, 40, 30));
                let inside = p.x.abs() < 30.0 && p.y.abs() < 20.0 && p.z.abs() < 12.0;
                #[expect(clippy::cast_possible_truncation, reason = "a value near 500")]
                let shaded = (500.0 * (0.002 * p.x).exp()) as f32;
                if inside { shaded } else { 0.0 }
            })
            .collect();
        let shaded = Volume::new(dims, values, to_patient).expect("adds up");
        let even = evened(&shaded, None, &|| false).expect("not given up");
        let at = |x: f64| {
            let voxel = shaded.patient_to_voxel().apply(Point::new(x, 0.0, 0.0));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "inside"
            )]
            let [c, r, s] = [voxel.x, voxel.y, voxel.z].map(|v| v.round() as u32);
            even.get(c, r, s).expect("inside")
        };
        assert!(
            (at(-25.0) - at(25.0)).abs() < 2.0,
            "{} and {}",
            at(-25.0),
            at(25.0)
        );
        assert_eq!(even.get(0, 0, 0), Some(0.0), "air stays air");
    }

    /// Shows WP-F11.
    #[test]
    fn a_scan_of_one_value_or_with_too_little_head_is_left_as_it_is() {
        let flat = Volume::new([4, 4, 4], vec![3.0; 64], Affine::identity()).expect("ok");
        assert_eq!(evened(&flat, None, &|| false), Ok(flat.clone()));
        let mut values = vec![0.0; 64];
        values[5] = 9.0;
        let speck = Volume::new([4, 4, 4], values, Affine::identity()).expect("ok");
        assert_eq!(evened(&speck, None, &|| false), Ok(speck.clone()));
        assert_eq!(evened(&speck, None, &|| true), Err(GaveUp));
    }
}
