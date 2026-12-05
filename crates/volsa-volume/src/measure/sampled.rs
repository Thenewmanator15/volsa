//! How a region is sampled and summed up, the same way on a volume and on one slice of it: a
//! square grid over the part of the region the scan reaches, and the values taken there.

use super::RegionStats;

/// The most samples taken across a region either way. A larger region is sampled more
/// coarsely, so that no region takes long to measure.
const MOST_ACROSS: f64 = 1024.0;

/// The square grid a region is sampled on: the points, as (across, down) in millimetres, of
/// the part of the region's box `region` that the scan reaches, `reached` (each as the
/// stretch across and the stretch down, (least, most)). They lie half `finest` apart, the
/// scan's finest spacing, or further where that would take more than 1,024 samples either
/// way; row after row, the first half a step in. `None` when the scan reaches none of it or
/// the spacing is not a number above zero.
pub fn region_grid(
    region: [(f64, f64); 2],
    reached: [(f64, f64); 2],
    finest: f64,
) -> Option<impl Iterator<Item = (f64, f64)>> {
    let (left, right) = overlap(region[0], reached[0])?;
    let (top, bottom) = overlap(region[1], reached[1])?;
    let apart = (finest / 2.0).max((right - left).max(bottom - top) / MOST_ACROSS);
    if !(apart > 0.0 && apart.is_finite()) {
        return None;
    }
    let across = spread(left, right, apart);
    Some(spread(top, bottom, apart).flat_map(move |down| across.clone().map(move |at| (at, down))))
}

/// The part two stretches share, if they share any.
fn overlap(one: (f64, f64), other: (f64, f64)) -> Option<(f64, f64)> {
    let (from, to) = (one.0.max(other.0), one.1.min(other.1));
    (from < to).then_some((from, to))
}

/// Where samples fall along a stretch: every `apart` millimetres, the first half a step in.
fn spread(from: f64, to: f64, apart: f64) -> impl Iterator<Item = f64> + Clone {
    let count = whole(((to - from) / apart).ceil());
    (0..count).map(move |at| from + (f64::from(at) + 0.5) * apart)
}

/// A count of steps that has been held to a small whole number already.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held between 0 and just over MOST_ACROSS first"
)]
fn whole(count: f64) -> u32 {
    count.clamp(0.0, MOST_ACROSS + 1.0) as u32
}

/// The values a region's samples found, summed up as they are taken.
#[derive(Debug, Default)]
pub struct RegionSamples {
    count: usize,
    sum: f64,
    squares: f64,
    least: Option<f32>,
    most: Option<f32>,
}

impl RegionSamples {
    /// Count one value found.
    pub fn take(&mut self, value: f32) {
        let wide = f64::from(value);
        self.count += 1;
        self.sum += wide;
        self.squares += wide * wide;
        self.least = Some(self.least.map_or(value, |least| least.min(value)));
        self.most = Some(self.most.map_or(value, |most| most.max(value)));
    }

    /// What the values say of a region of `area_mm2`; `None` when none was taken.
    #[must_use]
    pub fn stats(&self, area_mm2: f64) -> Option<RegionStats> {
        let (min, max) = self.least.zip(self.most)?;
        let count = self.count as f64;
        let mean = self.sum / count;
        // Rounding can leave a hair below zero where every value is the same.
        let spread = (self.squares / count - mean * mean).max(0.0);
        Some(RegionStats {
            mean,
            sd: spread.sqrt(),
            min,
            max,
            area_mm2,
            samples: self.count,
        })
    }
}
