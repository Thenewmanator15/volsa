//! Finding the head in a scan, so that only the head is compared.
//!
//! The air around a head in an MRI scan is noise, different in every scan, and in a scan of a
//! head it is half the voxels or more: compared voxel for voxel it swamps the joint histogram
//! and says nothing of where the head lies. The head is found in a scan's finest copy: a
//! brightness that parts the copy's histogram into two classes best (Otsu's choice), the class
//! the border of the scan is mostly not of taken for the head, the holes in it filled (dark
//! fluid, dark bone), and its largest piece kept. All of it is one pass or a flood over the
//! copy's voxels, some 20 ms on a copy of 1.6 million.

use std::collections::VecDeque;

use volsa_core::Volume;

use super::copies::GaveUp;
use super::likeness::value_range;

/// Bins of the histogram the parting brightness is chosen from.
const BINS: usize = 256;

/// Below this share of the scan's border in air, the scan is taken to have no air around the
/// head (a slab inside it, say), and every voxel counts.
const AIR_ON_BORDER: f64 = 0.5;

/// How far round the head, in millimetres, the air is counted with it.
const MARGIN_MM: f64 = 4.0;

/// A head found filling less than this share of the scan is no head: every voxel counts.
const LEAST_HEAD: f64 = 0.01;

/// Where the head is in `copy`: 1 for a voxel of the head, 0 for one of air, on its grid.
/// `None` when the scan has no air around the head to tell it by, or no head.
pub(super) fn head_of(
    copy: &Volume,
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Volume>, GaveUp> {
    let Some((least, most)) = value_range(copy) else {
        return Ok(None);
    };
    let parting = otsu(copy.values(), least, most);
    let dims = copy.dims().map(|count| count as usize);
    let above: Vec<bool> = copy.values().iter().map(|v| *v > parting).collect();
    let border = border_cells(dims);
    let share = |cells: &mut dyn Iterator<Item = usize>| {
        let (mut on, mut all) = (0.0, 0.0);
        for cell in cells {
            all += 1.0;
            if above.get(cell).copied().unwrap_or(false) {
                on += 1.0;
            }
        }
        if all > 0.0 { on / all } else { 0.0 }
    };
    let border_above = share(&mut border.iter().copied());
    let all_above = share(&mut (0..above.len()));
    // The head is the class the border is less of than the scan as a whole is.
    let head_is_above = border_above < all_above;
    let mut head: Vec<bool> = above.iter().map(|a| *a == head_is_above).collect();
    let air_on_border = if head_is_above {
        1.0 - border_above
    } else {
        border_above
    };
    if air_on_border < AIR_ON_BORDER || give_up() {
        return if give_up() { Err(GaveUp) } else { Ok(None) };
    }
    // A band of air round the head is kept: where the head ends is much of what lines two
    // scans up. Widening it first also closes a shell a voxel thin with gaps in it.
    let radii = copy
        .spacing_mm()
        .map(|apart| (MARGIN_MM / apart).round().max(1.0));
    head = widened(&head, dims, radii);
    fill_holes(&mut head, dims, &border);
    if give_up() {
        return Err(GaveUp);
    }
    let kept = largest_piece(&head, dims);
    let count = kept.iter().filter(|k| **k).count();
    if (count as f64) < LEAST_HEAD * kept.len() as f64 {
        return Ok(None);
    }
    let values = kept.iter().map(|k| if *k { 1.0 } else { 0.0 }).collect();
    Ok(Volume::new(copy.dims(), values, copy.voxel_to_patient()))
}

/// The brightness that parts `values` into two classes as unlike as can be: the one that
/// makes the variance between the classes greatest, from a histogram of `BINS` between
/// `least` and `most` (values beyond them counted in the end bins).
fn otsu(values: &[f32], least: f32, most: f32) -> f32 {
    let width = (most - least) / BINS as f32;
    let mut counts = [0.0_f64; BINS];
    for value in values.iter().filter(|v| v.is_finite()) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "held between 0 and the last bin"
        )]
        let bin = (((value - least) / width).max(0.0) as usize).min(BINS - 1);
        if let Some(count) = counts.get_mut(bin) {
            *count += 1.0;
        }
    }
    let total: f64 = counts.iter().sum();
    let weighted: f64 = counts.iter().enumerate().map(|(i, c)| i as f64 * c).sum();
    let (mut below, mut below_weighted, mut best, mut parting) = (0.0, 0.0, -1.0, 0);
    for (bin, count) in counts.iter().enumerate() {
        below += count;
        below_weighted += bin as f64 * count;
        let above = total - below;
        if below <= 0.0 || above <= 0.0 {
            continue;
        }
        let gap = below_weighted / below - (weighted - below_weighted) / above;
        let between = below * above * gap * gap;
        if between > best {
            (best, parting) = (between, bin);
        }
    }
    least + width * (parting as f32 + 1.0)
}

/// `cells` widened by `radii` cells along each axis: a cell is set where any cell within that
/// many along each axis is, one axis after another.
fn widened(cells: &[bool], [cols, rows, slices]: [usize; 3], radii: [f64; 3]) -> Vec<bool> {
    let strides = [1, cols, cols * rows];
    let counts = [cols, rows, slices];
    let mut now = cells.to_vec();
    for ((stride, count), radius) in strides.into_iter().zip(counts).zip(radii) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a few cells"
        )]
        let reach = radius as usize;
        let before = now.clone();
        for (cell, set) in now.iter_mut().enumerate() {
            let along = cell / stride % count.max(1);
            let low = along.saturating_sub(reach);
            let high = (along + reach).min(count.saturating_sub(1));
            *set = (low..=high).any(|at| {
                before
                    .get(cell - along * stride + at * stride)
                    .copied()
                    .unwrap_or(false)
            });
        }
    }
    now
}

/// The cells on the six faces of a grid of `dims`.
fn border_cells([cols, rows, slices]: [usize; 3]) -> Vec<usize> {
    let mut cells = Vec::new();
    for slice in 0..slices {
        for row in 0..rows {
            for col in 0..cols {
                let edge = col == 0
                    || row == 0
                    || slice == 0
                    || col + 1 == cols
                    || row + 1 == rows
                    || slice + 1 == slices;
                if edge {
                    cells.push((slice * rows + row) * cols + col);
                }
            }
        }
    }
    cells
}

/// The six neighbours of a cell that lie in the grid.
fn neighbours(cell: usize, [cols, rows, slices]: [usize; 3]) -> impl Iterator<Item = usize> {
    let (col, row, slice) = (cell % cols, cell / cols % rows, cell / (cols * rows));
    let in_slice = cols * rows;
    [
        (col > 0).then(|| cell - 1),
        (col + 1 < cols).then_some(cell + 1),
        (row > 0).then(|| cell - cols),
        (row + 1 < rows).then_some(cell + cols),
        (slice > 0).then(|| cell - in_slice),
        (slice + 1 < slices).then_some(cell + in_slice),
    ]
    .into_iter()
    .flatten()
}

/// Make head of every cell of air that air from the border cannot reach: a hole.
fn fill_holes(head: &mut [bool], dims: [usize; 3], border: &[usize]) {
    let mut reached = vec![false; head.len()];
    let mut queue: VecDeque<usize> = VecDeque::new();
    for cell in border {
        if head.get(*cell) == Some(&false) {
            if let Some(seen) = reached.get_mut(*cell) {
                *seen = true;
            }
            queue.push_back(*cell);
        }
    }
    while let Some(cell) = queue.pop_front() {
        for next in neighbours(cell, dims) {
            if head.get(next) == Some(&false) && reached.get(next) == Some(&false) {
                if let Some(seen) = reached.get_mut(next) {
                    *seen = true;
                }
                queue.push_back(next);
            }
        }
    }
    for (cell, seen) in head.iter_mut().zip(reached) {
        if !seen {
            *cell = true;
        }
    }
}

/// The largest piece of `head` whose cells touch face to face; the first found among equals.
fn largest_piece(head: &[bool], dims: [usize; 3]) -> Vec<bool> {
    let mut piece_of = vec![0_u32; head.len()];
    let (mut largest, mut largest_size, mut next_piece) = (0_u32, 0_usize, 0_u32);
    let mut queue: VecDeque<usize> = VecDeque::new();
    for start in 0..head.len() {
        if head.get(start) != Some(&true) || piece_of.get(start) != Some(&0) {
            continue;
        }
        next_piece += 1;
        let mut size = 0;
        if let Some(piece) = piece_of.get_mut(start) {
            *piece = next_piece;
        }
        queue.push_back(start);
        while let Some(cell) = queue.pop_front() {
            size += 1;
            for next in neighbours(cell, dims) {
                if head.get(next) == Some(&true) && piece_of.get(next) == Some(&0) {
                    if let Some(piece) = piece_of.get_mut(next) {
                        *piece = next_piece;
                    }
                    queue.push_back(next);
                }
            }
        }
        if size > largest_size {
            (largest, largest_size) = (next_piece, size);
        }
    }
    piece_of
        .iter()
        .map(|piece| *piece == largest && largest > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use volsa_core::Point;

    use super::*;
    use crate::fit::Rigid;
    use crate::testkit::{Head, Look, centred};

    fn scan(look: Look) -> Volume {
        let head = Head {
            noise: 40.0,
            seed: 3,
            look,
            ..Head::new(Rigid::NONE)
        };
        let dims = [64, 64, 50];
        head.volume(dims, centred(dims, [4.0; 3]))
            .expect("a volume")
    }

    fn is_head(mask: &Volume, at: Point<volsa_core::Patient>) -> bool {
        let voxel = mask.patient_to_voxel().apply(at);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "inside"
        )]
        let [c, r, s] = [voxel.x, voxel.y, voxel.z].map(|v| v.round() as u32);
        mask.get(c, r, s) == Some(1.0)
    }

    /// Shows WP-F12.
    #[test]
    fn the_head_is_found_whole_and_the_air_left_out() {
        for look in [Look::T1, Look::T2, Look::Flair, Look::Pd] {
            let mask = head_of(&scan(look), &|| false)
                .expect("not given up")
                .expect("a head");
            assert!(
                is_head(&mask, Point::new(2.0, 6.0, 30.0)),
                "{look:?}: the brain"
            );
            assert!(
                is_head(&mask, Point::new(9.0, 2.0, 14.0)),
                "{look:?}: a ventricle"
            );
            assert!(
                is_head(&mask, Point::new(0.0, 0.0, 80.0)),
                "{look:?}: the skull"
            );
            assert!(
                !is_head(&mask, Point::new(100.0, 100.0, 90.0)),
                "{look:?}: air"
            );
            assert!(
                !is_head(&mask, Point::new(-110.0, 0.0, 0.0)),
                "{look:?}: air"
            );
        }
    }

    /// Shows WP-F12.
    #[test]
    fn a_scan_of_noise_or_with_no_air_round_it_has_no_head_to_find() {
        // A slab inside the brain: no air on its border.
        let head = Head::new(Rigid::NONE);
        let dims = [20, 20, 10];
        let inside = head
            .volume(dims, centred(dims, [2.0; 3]))
            .expect("a volume");
        assert_eq!(head_of(&inside, &|| false), Ok(None));
        let flat = Volume::new([8, 8, 8], vec![5.0; 512], volsa_core::Affine::identity());
        assert_eq!(head_of(&flat.expect("ok"), &|| false), Ok(None));
    }

    /// Shows WP-F12.
    #[test]
    fn holes_are_filled_and_only_the_largest_piece_is_kept() {
        // A hollow ball and a speck apart from it, on air.
        let dims = [40, 40, 40];
        let values = (0..64_000_u32)
            .map(|at| {
                let [c, r, s] = [at % 40, at / 40 % 40, at / 1600].map(|v| f64::from(v) - 12.0);
                let from_middle = (c * c + r * r + s * s).sqrt();
                let speck = [c, r, s].iter().all(|v| (v - 23.0).abs() < 1.0);
                if (4.0..7.0).contains(&from_middle) || speck {
                    100.0
                } else {
                    0.0
                }
            })
            .collect();
        let ball = Volume::new(dims, values, volsa_core::Affine::identity()).expect("adds up");
        let mask = head_of(&ball, &|| false)
            .expect("not given up")
            .expect("a head");
        assert_eq!(mask.get(12, 12, 12), Some(1.0), "the hollow is filled");
        assert_eq!(mask.get(35, 35, 35), Some(0.0), "the speck is left out");
        assert_eq!(
            mask.get(12, 12, 21),
            Some(1.0),
            "the band of air round it is kept"
        );
        assert_eq!(mask.get(0, 0, 0), Some(0.0), "the air");
        assert_eq!(head_of(&ball, &|| true), Err(GaveUp));
    }

    /// Shows WP-F12.
    #[test]
    fn the_head_is_found_where_the_air_is_bright_too() {
        let dark = scan(Look::T1);
        let values = dark.values().iter().map(|v| 1000.0 - v).collect();
        let bright = Volume::new(dark.dims(), values, dark.voxel_to_patient()).expect("adds up");
        let mask = head_of(&bright, &|| false)
            .expect("not given up")
            .expect("a head");
        assert!(is_head(&mask, Point::new(2.0, 6.0, 30.0)));
        assert!(!is_head(&mask, Point::new(100.0, 100.0, 90.0)));
    }
}
