//! Measuring on a volume: lengths, angles, and the scan values inside a region. Everything
//! is worked out in patient millimetres and scan values, never from a picture on the screen.

use serde::{Deserialize, Serialize};
use volsa_core::{Grid, Patient, Point};

use crate::plane::Plane;
use crate::sample::sample;

mod sampled;

pub use sampled::{RegionSamples, region_grid};

/// The straight-line distance between two points of the patient, in millimetres.
pub fn distance_mm(a: Point<Patient>, b: Point<Patient>) -> f64 {
    let apart = between(a, b);
    dot(apart, apart).sqrt()
}

/// The angle at `vertex` between the lines to `a` and to `b`, from 0 to 180 degrees. `None`
/// when either line has no length, as there is then no angle to speak of.
pub fn angle_degrees(a: Point<Patient>, vertex: Point<Patient>, b: Point<Patient>) -> Option<f64> {
    let (one, other) = (between(vertex, a), between(vertex, b));
    let lengths = distance_mm(vertex, a) * distance_mm(vertex, b);
    if !(lengths.is_finite() && lengths > 0.0) {
        return None;
    }
    let cosine = dot(one, other) / lengths;
    Some(cosine.clamp(-1.0, 1.0).acos().to_degrees())
}

/// What the scan holds inside a region.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegionStats {
    /// The mean of the scan values sampled.
    pub mean: f64,
    /// How far they spread about the mean: their standard deviation.
    pub sd: f64,
    /// The smallest of them.
    pub min: f32,
    /// The largest of them.
    pub max: f32,
    /// The area of the region as drawn, in square millimetres, whatever of it lay outside
    /// the scan.
    pub area_mm2: f64,
    /// How many samples were inside the scan.
    pub samples: usize,
}

/// The scan values inside an ellipse drawn on a plane: its middle `centre_mm` across and down
/// from the middle of the plane, its half-widths `radii_mm` along the plane's sides.
///
/// The ellipse is sampled on a square grid half the volume's finest voxel spacing apart, each
/// sample blended from the eight voxels round it, and only samples inside the volume that
/// are finite numbers are counted. `None` when a radius is not above zero or no sample is.
pub fn ellipse_stats(
    volume: &(impl Grid + ?Sized),
    plane: &Plane,
    centre_mm: [f64; 2],
    radii_mm: [f64; 2],
) -> Option<RegionStats> {
    let [wide, high] = radii_mm;
    if !(wide > 0.0 && high > 0.0 && wide.is_finite() && high.is_finite()) {
        return None;
    }
    let [across, down] = centre_mm;
    // Only the part of the ellipse's box that the volume reaches is gone over, so a region
    // far larger than the scan is no more work than the scan itself.
    let reached = reach(volume, plane);
    let region = [(across - wide, across + wide), (down - high, down + high)];
    let finest = volume
        .spacing_mm()
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    let mut seen = RegionSamples::default();
    for (col, row) in region_grid(region, [reached.0, reached.1], finest)? {
        let inside = ((col - across) / wide).powi(2) + ((row - down) / high).powi(2) <= 1.0;
        let value = inside.then(|| sample(volume, plane.at([col, row])));
        // A value that is not a finite number is no value of the scan: counted, it would
        // make the mean and the spread not numbers either.
        if let Some(value) = value.flatten().filter(|value| value.is_finite()) {
            seen.take(value);
        }
    }
    seen.stats(std::f64::consts::PI * wide * high)
}

/// How far the volume's box reaches across and down a plane, each as (least, most), in
/// millimetres from the plane's middle.
fn reach(volume: &(impl Grid + ?Sized), plane: &Plane) -> ((f64, f64), (f64, f64)) {
    let none = (f64::INFINITY, f64::NEG_INFINITY);
    let widen = |(least, most): (f64, f64), at: f64| (least.min(at), most.max(at));
    let on_plane = volume.corners().map(|corner| plane.of(corner).0);
    on_plane
        .into_iter()
        .fold((none, none), |(across, down), [col, row]| {
            (widen(across, col), widen(down, row))
        })
}

fn dot([ax, ay, az]: [f64; 3], [bx, by, bz]: [f64; 3]) -> f64 {
    ax * bx + ay * by + az * bz
}

/// From one point to another, in millimetres along the patient's axes.
fn between(from: Point<Patient>, to: Point<Patient>) -> [f64; 3] {
    [to.x - from.x, to.y - from.y, to.z - from.z]
}

#[cfg(test)]
mod tests;
