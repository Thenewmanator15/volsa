//! The copies a fit compares at each size: both scans, the head found in the first, the
//! mask, each seen as the other sees the head.

use volsa_core::{Grid, Volume};

use super::copies::{FIT_SIDES, NoCopy, blocks_for, reduced};
use super::head::head_of;
use super::likeness::{Fixed, Moving, value_range};
use super::shading::evened;
use super::thick::as_seen_by;

/// One size of the copies.
pub(super) struct Level {
    pub(super) fixed: Fixed,
    pub(super) moving: Moving,
    /// Which of [`FIT_SIDES`] it is.
    pub(super) side: usize,
    /// The size of its voxels, in millimetres: the size asked for, or the first copy's
    /// finest spacing where a scan was coarser than that already. Steps are counted in it.
    pub(super) size: f64,
    /// The most of the first copy the second covers from any of the starting places, unturned:
    /// what a fit is held to (see [`super::KEEP_COVER`]).
    pub(super) covered_from: f64,
}

/// The copies of a grid at each size, coarsest first; a scan's with the slope of its brightness
/// evened out, a mask's as they are.
pub(super) fn copies_of(
    grid: &(impl Grid + ?Sized),
    sizes: &[f64; 3],
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<[Volume; 3], NoCopy> {
    let [_, _, fine] = sizes;
    let finest = reduced(grid, blocks_for(grid, *fine), give_up)?;
    coarser(finest, sizes, give_up)
}

/// The copies of a scan, evened out, and of the head found in it, where one was.
pub(super) fn scan_copies(
    grid: &(impl Grid + ?Sized),
    sizes: &[f64; 3],
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<([Volume; 3], Option<[Volume; 3]>), NoCopy> {
    let [_, _, fine] = sizes;
    let finest = reduced(grid, blocks_for(grid, *fine), give_up)?;
    let head = head_of(&finest, give_up)?;
    let finest = evened(&finest, head.as_ref(), give_up)?;
    let heads = head.map(|head| coarser(head, sizes, give_up)).transpose()?;
    Ok((coarser(finest, sizes, give_up)?, heads))
}

/// A finest copy and the coarser ones made from it, coarsest first.
fn coarser(
    finest: Volume,
    [coarse, between, _]: &[f64; 3],
    give_up: &(dyn Fn() -> bool + Sync),
) -> Result<[Volume; 3], NoCopy> {
    let middle = reduced(&finest, blocks_for(&finest, *between), give_up)?;
    let coarsest = reduced(&finest, blocks_for(&finest, *coarse), give_up)?;
    Ok([coarsest, middle, finest])
}

/// Two sets of weights at each size, voxel by voxel, as one: the user's mask and the head
/// found. The mask alone where the two share nothing.
pub(super) fn together(
    mask: Option<[Volume; 3]>,
    head: Option<[Volume; 3]>,
) -> Option<[Volume; 3]> {
    let (Some(mask), Some(head)) = (&mask, &head) else {
        return mask.or(head);
    };
    let product = |a: &Volume, b: &Volume| {
        let values = a
            .values()
            .iter()
            .zip(b.values())
            .map(|(x, y)| x * y)
            .collect();
        Volume::new(a.dims(), values, a.voxel_to_patient())
    };
    let [m0, m1, m2] = mask;
    let [h0, h1, h2] = head;
    let both = [product(m0, h0)?, product(m1, h1)?, product(m2, h2)?];
    let [_, _, fine] = &both;
    if fine.values().iter().all(|w| *w <= 0.0) {
        return Some(mask.clone());
    }
    Some(both)
}

/// The sizes the fit works at, coarsest first: a size whose copies are no smaller than the
/// next finer ones is left out.
pub(super) fn levels(
    sizes: &[f64; 3],
    firsts: &[Volume; 3],
    seconds: &[Volume; 3],
    masks: Option<&[Volume; 3]>,
) -> Vec<Level> {
    // A scan of one value has no bins to speak of: all its voxels go in the first.
    let range = |copy: &Volume| value_range(copy).unwrap_or((0.0, 1.0));
    let [_, _, fine_first] = firsts;
    let [_, _, fine_second] = seconds;
    let (first_range, second_range) = (range(fine_first), range(fine_second));
    let mut levels = Vec::new();
    for (side, (copy, other)) in firsts.iter().zip(seconds).enumerate() {
        let size = sizes.get(side).copied().unwrap_or(1.0);
        let no_smaller =
            blocks_for(fine_first, size) == [1; 3] && blocks_for(fine_second, size) == [1; 3];
        if side + 1 < FIT_SIDES.len() && no_smaller {
            continue;
        }
        let finest_spacing = copy.spacing_mm().into_iter().fold(f64::INFINITY, f64::min);
        let size = size.max(finest_spacing);
        levels.push(Level {
            // Each seen as the other sees the head, where the other's slices are thick.
            fixed: Fixed::new(
                &as_seen_by(copy, other),
                first_range,
                masks.and_then(|copies| copies.get(side)),
            ),
            moving: Moving::new(&as_seen_by(other, copy), second_range),
            side,
            size,
            covered_from: 0.0,
        });
    }
    levels
}

/// The longest side of a grid, in millimetres.
pub(super) fn longest_side(grid: &(impl Grid + ?Sized)) -> f64 {
    grid.dims()
        .into_iter()
        .zip(grid.spacing_mm())
        .map(|(count, apart)| f64::from(count) * apart)
        .fold(0.0, f64::max)
}
