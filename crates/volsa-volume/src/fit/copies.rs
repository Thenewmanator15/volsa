//! The small copies a fit works on: each scan averaged in blocks of whole voxels, read a
//! slice at a time on every thread, once for the finest copy and from that for the rest.

use rayon::prelude::*;
use volsa_core::{Affine, Grid, Volume, Voxel};

/// How many voxels the copies have along the first scan's longest side, coarsest first. The
/// coarsest finds the fit roughly where there is little to read; the finest is fine enough
/// for a millimetre on a head, which is some 250 mm long, at two millimetres a voxel.
pub const FIT_SIDES: [f64; 3] = [32.0, 64.0, 128.0];

/// A fit was given up before it was done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct GaveUp;

/// What went wrong in making the copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NoCopy {
    /// Given up.
    GaveUp,
    /// A slice could not be read, or the copy could not be placed.
    Unread,
}

impl From<GaveUp> for NoCopy {
    fn from(_: GaveUp) -> Self {
        Self::GaveUp
    }
}

/// The size of each level's voxels, in millimetres, coarsest first: the first scan's longest
/// side over the number of voxels the level has along it.
pub(super) fn level_sizes(first: &(impl Grid + ?Sized)) -> [f64; 3] {
    let extent = first
        .dims()
        .into_iter()
        .zip(first.spacing_mm())
        .map(|(count, spacing)| f64::from(count) * spacing)
        .fold(0.0, f64::max);
    FIT_SIDES.map(|side| extent / side)
}

/// The whole voxels of `grid` averaged together along each side to come nearest voxels of
/// `size` millimetres: one at least, and no more than the side has.
pub(super) fn blocks_for(grid: &(impl Grid + ?Sized), size: f64) -> [u32; 3] {
    let spacing = grid.spacing_mm();
    std::array::from_fn(|axis| {
        let (count, apart) = (
            grid.dims().get(axis).copied().unwrap_or(1),
            spacing.get(axis).copied().unwrap_or(1.0),
        );
        let wanted = (size / apart).round();
        if wanted.is_finite() && wanted > 1.0 {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a whole number above 1, held to the side's count"
            )]
            let whole = wanted.min(f64::from(count)) as u32;
            whole.max(1)
        } else {
            1
        }
    })
}

/// A copy of `grid` with each block of `blocks` voxels (columns, rows, slices) made one, the
/// mean of the voxels it replaces (fewer at the far edges), placed at the middle of a whole
/// block. Each new slice is made on its own thread from the slices it replaces, read whole.
pub(super) fn reduced(
    grid: &(impl Grid + ?Sized),
    blocks: [u32; 3],
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<Volume, NoCopy> {
    let dims = grid.dims();
    let small: [u32; 3] = std::array::from_fn(|axis| {
        let (count, block) = (
            dims.get(axis).copied().unwrap_or(1),
            blocks.get(axis).copied().unwrap_or(1).max(1),
        );
        count.div_ceil(block)
    });
    let [_, _, block_slices] = blocks.map(|block| block.max(1));
    let ([_, _, small_slices], [_, _, grid_slices]) = (small, dims);
    let slices: Vec<Vec<f32>> = (0..small_slices)
        .into_par_iter()
        .map(|slice| {
            if give_up() {
                return Err(NoCopy::GaveUp);
            }
            let first = slice * block_slices;
            let last = (first + block_slices).min(grid_slices);
            reduced_slice(grid, first..last, blocks).ok_or(NoCopy::Unread)
        })
        .collect::<Result<_, _>>()?;
    let [across, down, through] = blocks.map(|block| f64::from(block.max(1)));
    let onto_old: Affine<Voxel, Voxel> = Affine::from_columns(
        [across, 0.0, 0.0],
        [0.0, down, 0.0],
        [0.0, 0.0, through],
        [across, down, through].map(|block| (block - 1.0) / 2.0),
    );
    let to_patient = onto_old.then(&grid.voxel_to_patient());
    Volume::new(small, slices.concat(), to_patient).ok_or(NoCopy::Unread)
}

/// One slice of a reduced copy: the means of the blocks made from the grid's `slices`.
fn reduced_slice(
    grid: &(impl Grid + ?Sized),
    slices: std::ops::Range<u32>,
    blocks: [u32; 3],
) -> Option<Vec<f32>> {
    let [cols, rows, _] = grid.dims().map(|count| count as usize);
    let [block_cols, block_rows, _] = blocks.map(|block| block.max(1) as usize);
    let wide = cols.div_ceil(block_cols);
    let mut sums = vec![(0.0_f64, 0_u32); wide * rows.div_ceil(block_rows)];
    let mut values = Vec::with_capacity(cols * rows);
    for slice in slices {
        values.clear();
        grid.slice_into(slice, &mut values)?;
        for (row, line) in values.chunks(cols).enumerate() {
            let start = row / block_rows * wide;
            for (col, value) in line.iter().enumerate() {
                if let Some((sum, count)) = sums.get_mut(start + col / block_cols) {
                    *sum += f64::from(*value);
                    *count += 1;
                }
            }
        }
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mean of 32-bit values is one again"
    )]
    let mean = |(sum, count): (f64, u32)| (sum / f64::from(count.max(1))) as f32;
    Some(sums.into_iter().map(mean).collect())
}

#[cfg(test)]
mod tests {
    use volsa_core::{HeldVolume, Patient, Point};

    use super::*;
    use crate::testing::{filled, held_from};

    fn never() -> bool {
        false
    }

    #[test]
    fn a_copy_holds_the_mean_of_each_block_and_lies_where_the_grid_does() {
        let volume = filled([6, 4, 5], |col, row, slice| {
            f32::from(col) + 10.0 * f32::from(row) + 100.0 * f32::from(slice)
        });
        let copy = reduced(&volume, [3, 2, 2], &never).expect("made");
        assert_eq!(copy.dims(), [2, 2, 3]);
        // The first block: columns 0 to 2, rows 0 and 1, slices 0 and 1.
        assert_eq!(copy.get(0, 0, 0), Some(1.0 + 5.0 + 50.0));
        // The last slice of blocks has one slice of the grid: slice 4; the last block of rows,
        // rows 2 and 3.
        assert_eq!(copy.get(1, 1, 2), Some(4.0 + 25.0 + 400.0));
        let middle = copy.voxel_to_patient().apply(Point::new(0.0, 0.0, 0.0));
        assert_eq!((middle.x, middle.y, middle.z), (1.0, 0.5, 0.5));
    }

    /// Shows WP-F8.
    #[test]
    fn a_held_volume_gives_the_copy_its_values_give() {
        let volume = filled([5, 5, 7], |col, row, slice| f32::from(col * row + slice));
        let held: HeldVolume = held_from(&volume);
        let from_held = reduced(&held, [2, 2, 3], &never).expect("made");
        let from_values = reduced(&volume, [2, 2, 3], &never).expect("made");
        assert_eq!(from_held, from_values);
    }

    #[test]
    fn blocks_come_nearest_the_size_asked_for_and_never_exceed_the_side() {
        let thick = Volume::new(
            [256, 256, 60],
            vec![0.0; 256 * 256 * 60],
            Affine::from_columns([0.9, 0.0, 0.0], [0.0, 0.9, 0.0], [0.0, 0.0, 3.0], [0.0; 3]),
        )
        .expect("adds up");
        assert_eq!(blocks_for(&thick, 1.8), [2, 2, 1]);
        assert_eq!(blocks_for(&thick, 7.2), [8, 8, 2]);
        assert_eq!(blocks_for(&thick, 10_000.0), [256, 256, 60]);
        assert_eq!(blocks_for(&thick, 0.1), [1, 1, 1]);
        let sizes = level_sizes(&thick);
        assert!(
            (sizes[2] - 1.8).abs() < 1e-9,
            "230.4 mm over 128: {sizes:?}"
        );
    }

    /// Shows WP-F8.
    #[test]
    fn a_copy_given_up_is_not_made_and_a_slice_not_there_is_said() {
        let volume = filled([4, 4, 4], |_, _, _| 1.0);
        assert_eq!(reduced(&volume, [2, 2, 2], &|| true), Err(NoCopy::GaveUp));
        let empty = HeldVolume::new(
            [4, 4, 4],
            Affine::<Voxel, Patient>::identity(),
            volsa_core::Stored::Float32,
            volsa_core::Rescale::default(),
            64,
        )
        .expect("placed");
        assert_eq!(reduced(&empty, [2, 2, 2], &never), Err(NoCopy::Unread));
    }
}
