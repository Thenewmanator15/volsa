//! What a region drawn on a slice holds, worked out from the slice's own values where they lie,
//! once, as the region is finished.

use volsa_core::{Patient, Point};
use volsa_dicom::Frame;
use volsa_volume::{RegionSamples, RegionStats, region_grid};

use super::{SlicePlacement, dot};

/// One slice's values, row by row, borrowed from wherever they are kept: the decoded slice, or
/// the series' volume.
#[derive(Debug, Clone, Copy)]
pub struct SliceValues<'a> {
    /// The values, row by row.
    pub values: &'a volsa_dicom::Values,
    /// How many columns and rows the slice has.
    pub size: [u32; 2],
}

impl<'a> From<&'a Frame> for SliceValues<'a> {
    fn from(frame: &'a Frame) -> Self {
        Self {
            values: &frame.values,
            size: [frame.cols, frame.rows],
        }
    }
}

impl SliceValues<'_> {
    /// The value of the pixel at `(column, row)`. `None` when the pixel is not in the slice.
    pub fn at(&self, (col, row): (usize, usize)) -> Option<f32> {
        let [cols, rows] = self.size.map(|count| usize::try_from(count).unwrap_or(0));
        if col >= cols || row >= rows {
            return None;
        }
        self.values.get(row.checked_mul(cols)?.checked_add(col)?)
    }

    /// The value of the pixel a place on the slice lies in, the place given as a column and a
    /// row that count from the middles of pixels. `None` off the slice, and for a value that
    /// is not a number.
    fn nearest(&self, column: f64, row: f64) -> Option<f32> {
        let [cols, rows] = self.size;
        let pixel = |at: f64, count: u32| {
            let nearest = (at + 0.5).floor();
            (0.0..f64::from(count))
                .contains(&nearest)
                .then(|| whole(nearest))
        };
        let value = self.at((pixel(column, cols)?, pixel(row, rows)?))?;
        value.is_finite().then_some(value)
    }
}

/// The ellipse a region is, in the millimetres of its slice: its middle, and the ways its two
/// half-widths run, each of length 1.
struct Ellipse {
    centre: [f64; 3],
    across: [f64; 3],
    down: [f64; 3],
}

impl Ellipse {
    /// The point `across` and `down` millimetres from the middle along the ellipse's sides.
    fn at(&self, across: f64, down: f64) -> Point<Patient> {
        let [x, y, z] = [0, 1, 2].map(|part| {
            let along = |v: [f64; 3]| v.get(part).copied().unwrap_or(0.0);
            along(self.centre) + across * along(self.across) + down * along(self.down)
        });
        Point::new(x, y, z)
    }

    /// Where a point falls along the ellipse's sides, in millimetres from its middle.
    fn of(&self, point: Point<Patient>) -> [f64; 2] {
        let [cx, cy, cz] = self.centre;
        let from = [point.x - cx, point.y - cy, point.z - cz];
        [dot(from, self.across), dot(from, self.down)]
    }
}

/// The values of slice `slice` inside an ellipse drawn on it, about `centre`, its half-widths
/// `radii_mm` along `across` and `down`, the ways the slice's rows and columns run.
///
/// The ellipse is gone over on a square grid half the slice's finer pixel spacing apart, as a
/// region on the planes is, and each sample takes the value of the pixel it lies in: the
/// slice's own values, never a blend of them. Only the part of the ellipse the slice reaches is
/// gone over. `None` when a half-width is not above zero or no sample falls on the slice.
pub fn frame_ellipse_stats(
    frame: SliceValues<'_>,
    at: &SlicePlacement,
    slice: usize,
    centre: [f64; 3],
    radii_mm: [f64; 2],
    across: [f64; 3],
    down: [f64; 3],
) -> Option<RegionStats> {
    let [wide, high] = radii_mm;
    if !(wide > 0.0 && high > 0.0 && wide.is_finite() && high.is_finite()) {
        return None;
    }
    let to_pixel = at.placement.inverse()?;
    let ellipse = Ellipse {
        centre,
        across,
        down,
    };
    let (reach_across, reach_down) = reach(frame.size, at, slice, &ellipse);
    let [along_rows, along_columns, _] = at.placement.columns();
    let finest = dot(along_rows, along_rows)
        .sqrt()
        .min(dot(along_columns, along_columns).sqrt());
    let region = [(-wide, wide), (-high, high)];
    let mut seen = RegionSamples::default();
    for (across_mm, down_mm) in region_grid(region, [reach_across, reach_down], finest)? {
        if (across_mm / wide).powi(2) + (down_mm / high).powi(2) > 1.0 {
            continue;
        }
        let pixel = to_pixel.apply(ellipse.at(across_mm, down_mm));
        if let Some(value) = frame.nearest(pixel.x, pixel.y) {
            seen.take(value);
        }
    }
    seen.stats(std::f64::consts::PI * wide * high)
}

/// How far a slice of `size` (columns, rows) reaches along the ellipse's two sides, each as
/// (least, most), in millimetres from its middle: from the outer edges of its corner pixels.
fn reach(
    size: [u32; 2],
    at: &SlicePlacement,
    slice: usize,
    ellipse: &Ellipse,
) -> ((f64, f64), (f64, f64)) {
    let [cols, rows] = size.map(|count| f64::from(count) - 0.5);
    let corners = [(-0.5, -0.5), (cols, -0.5), (-0.5, rows), (cols, rows)];
    let none = (f64::INFINITY, f64::NEG_INFINITY);
    let widen = |(least, most): (f64, f64), mm: f64| (least.min(mm), most.max(mm));
    corners
        .iter()
        .fold((none, none), |(across, down), (col, row)| {
            let corner = at.placement.apply(Point::new(*col, *row, slice as f64));
            let [along, below] = ellipse.of(corner);
            (widen(across, along), widen(down, below))
        })
}

/// A pixel's place, checked to lie between 0 and the number of pixels first.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "checked to lie between 0 and the number of pixels first"
)]
fn whole(at: f64) -> usize {
    at as usize
}
