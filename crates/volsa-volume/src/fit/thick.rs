//! Comparing two scans of different voxel sizes as the coarser one sees the head.
//!
//! A voxel holds the mean of the head through it: a slice 6.5 mm thick, the mean through
//! those 6.5 mm, not the value at its middle; a diffusion scan's 2.5 mm voxel, the mean through
//! 2.5 mm. Compared point for point with a finer scan, the finer scan's edges are sharp where
//! the coarser one's are smeared, and the two are least alike just where they line up. So along
//! each of its axes, each copy is averaged over as much of the head as the other's voxels span
//! along that axis, where that is more than its own: then both hold the same mean through the
//! same piece of the head, whatever the planes their slices lie in.

use volsa_core::Volume;

/// A voxel of the other spanning less than this many of a copy's own along an axis is not
/// averaged over: the two are nearly of a size already.
const LEAST_SPAN: f64 = 1.25;

/// `copy` averaged, along each of its axes, over the length of `other`'s voxel along that
/// axis (the voxel's three edges laid along it), where that is longer than its own voxels.
pub(super) fn as_seen_by(copy: &Volume, other: &Volume) -> Volume {
    let edges = other.voxel_to_patient().columns();
    let columns = copy.voxel_to_patient().columns();
    let mut values: Option<Vec<f32>> = None;
    for (axis, (column, apart)) in columns.iter().zip(copy.spacing_mm()).enumerate() {
        if apart <= 0.0 {
            continue;
        }
        let length: f64 = edges
            .iter()
            .map(|edge| {
                let along: f64 = edge.iter().zip(column).map(|(e, c)| e * c).sum();
                (along / apart).abs()
            })
            .sum();
        let span = length / apart;
        if span >= LEAST_SPAN {
            let now = values.as_deref().unwrap_or(copy.values());
            values = Some(box_mean(now, copy.dims(), axis, span));
        }
    }
    values
        .and_then(|values| Volume::new(copy.dims(), values, copy.voxel_to_patient()))
        .unwrap_or_else(|| copy.clone())
}

/// The mean of each voxel and its neighbours along `axis` over a span of `span` voxels
/// centred on it: whole voxels within it, and the two at its ends in part. At the edges of
/// the grid, of what is there.
fn box_mean(values: &[f32], [cols, rows, slices]: [u32; 3], axis: usize, span: f64) -> Vec<f32> {
    let [cols, rows, slices] = [cols, rows, slices].map(|count| count as usize);
    let (stride, count) = match axis {
        0 => (1, cols),
        1 => (cols, rows),
        _ => (cols * rows, slices),
    };
    let half = (span - 1.0) / 2.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few voxels"
    )]
    let reach = half.ceil().max(0.0) as usize;
    let weight = |k: usize| {
        let k = k as f64;
        if k <= half.floor() {
            1.0
        } else {
            half - half.floor()
        }
    };
    (0..values.len())
        .map(|cell| {
            let along = cell / stride % count.max(1);
            let first = cell - along * stride;
            let (mut sum, mut total) = (0.0_f64, 0.0_f64);
            for at in along.saturating_sub(reach)..=(along + reach).min(count.saturating_sub(1)) {
                let w = weight(at.abs_diff(along));
                let value = values.get(first + at * stride).copied().unwrap_or(0.0);
                sum += w * f64::from(value);
                total += w;
            }
            #[expect(clippy::cast_possible_truncation, reason = "a mean of 32-bit values")]
            let mean = (sum / total.max(f64::MIN_POSITIVE)) as f32;
            mean
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use volsa_core::Affine;

    use super::*;

    fn grid(spacing: [f64; 3], dims: [u32; 3], value: impl Fn(u32) -> f32) -> Volume {
        let [a, b, c] = spacing;
        let to_patient =
            Affine::from_columns([a, 0.0, 0.0], [0.0, b, 0.0], [0.0, 0.0, c], [0.0; 3]);
        let count = dims.iter().product::<u32>();
        Volume::new(dims, (0..count).map(value).collect(), to_patient).expect("adds up")
    }

    /// Shows WP-F13.
    #[test]
    fn a_fine_scan_is_averaged_across_a_stacks_thick_slices() {
        // Fine voxels of 1 mm, a step in brightness half way up; a stack of slices 5 mm apart.
        let fine = grid([1.0; 3], [4, 4, 20], |at| {
            if at / 16 >= 10 { 100.0 } else { 0.0 }
        });
        let stack = grid([1.0, 1.0, 5.0], [4, 4, 4], |_| 0.0);
        let seen = as_seen_by(&fine, &stack);
        // Five voxels about slice 10: two of 0 and three of 100.
        assert_eq!(seen.get(0, 0, 10), Some(60.0));
        assert_eq!(seen.get(0, 0, 0), Some(0.0), "far from the step");
        assert_eq!(
            seen.get(0, 0, 19),
            Some(100.0),
            "at the edge, of what is there"
        );
    }

    /// Shows WP-F13.
    #[test]
    fn a_fine_scan_is_averaged_over_a_coarser_scans_voxel_in_part_at_its_ends() {
        // Against voxels of 2.5 mm: a voxel and three quarters of each neighbour.
        let fine = grid([1.0; 3], [20, 4, 4], |at| {
            if at % 20 >= 10 { 100.0 } else { 0.0 }
        });
        let coarse = grid([2.5; 3], [4, 4, 4], |_| 0.0);
        let seen = as_seen_by(&fine, &coarse);
        assert_eq!(seen.get(10, 0, 0), Some(70.0));
        assert_eq!(seen.get(9, 0, 0), Some(30.0));
    }

    /// Shows WP-F13.
    #[test]
    fn nothing_is_averaged_against_a_scan_of_even_voxels_or_finer_ones() {
        let fine = grid([1.0; 3], [4, 4, 20], |at| {
            f32::from(u16::try_from(at % 7).unwrap_or(0))
        });
        let even = grid([1.2; 3], [4, 4, 4], |_| 0.0);
        assert_eq!(as_seen_by(&fine, &even), fine);
        // A stack against a fine scan: the stack is not averaged.
        let stack = grid([1.0, 1.0, 5.0], [4, 4, 4], |at| {
            f32::from(u16::try_from(at % 5).unwrap_or(0))
        });
        assert_eq!(as_seen_by(&stack, &fine), stack);
    }

    /// Shows WP-F13.
    #[test]
    fn a_sagittal_stack_is_averaged_across_along_the_patients_x() {
        let fine = grid([1.0; 3], [20, 4, 4], |at| {
            if at % 20 >= 10 { 100.0 } else { 0.0 }
        });
        let sagittal = grid([5.0, 1.0, 1.0], [4, 4, 4], |_| 0.0);
        let seen = as_seen_by(&fine, &sagittal);
        assert_eq!(seen.get(10, 0, 0), Some(60.0));
        assert_eq!(seen.get(10, 0, 0), seen.get(10, 3, 3));
    }
}
