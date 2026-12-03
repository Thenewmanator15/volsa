//! Where a fit turns about and where its search starts.

use volsa_core::{Grid, Patient, Point, Volume};

use super::START_TURN_DEGREES;
use super::likeness::centre_of_brightness;

/// The middle of a grid in the patient.
pub(super) fn middle(grid: &(impl Grid + ?Sized)) -> Point<Patient> {
    let [x, y, z] = grid.dims().map(|count| (f64::from(count) - 1.0) / 2.0);
    grid.voxel_to_patient().apply(Point::new(x, y, z))
}

/// How far apart two points are, in millimetres.
pub(super) fn distance(a: Point<Patient>, b: Point<Patient>) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// The middle of the part of the first scan (of its mask, where there is one) that the
/// second covers as scanned: the turn is made about it, so that turning moves the part the
/// two share least and a turn and a move are told apart, even where the second is a slab far
/// from the first's middle. `None` where they share nothing.
pub(super) fn shared_middle(
    first: &Volume,
    second: &Volume,
    mask: Option<&Volume>,
) -> Option<Point<Patient>> {
    let [cols, rows, _] = first.dims().map(|count| count as usize);
    let onto = first.voxel_to_patient().then(&second.patient_to_voxel());
    let ends = second.dims().map(|count| f64::from(count) - 0.5);
    let (mut sums, mut weights) = ([0.0_f64; 3], 0.0);
    for at in 0..first.values().len() {
        let weight = mask.map_or(1.0, |mask| {
            mask.values().get(at).copied().map_or(0.0, f64::from)
        });
        let voxel = Point::new(
            (at % cols) as f64,
            (at / cols % rows) as f64,
            (at / (cols * rows)) as f64,
        );
        let there = onto.apply(voxel);
        let inside = [there.x, there.y, there.z]
            .iter()
            .zip(ends)
            .all(|(coord, end)| (-0.5..=end).contains(coord));
        if inside && weight > 0.0 {
            let place = first.voxel_to_patient().apply(voxel);
            for (sum, coord) in sums.iter_mut().zip([place.x, place.y, place.z]) {
                *sum += weight * coord;
            }
            weights += weight;
        }
    }
    let [x, y, z] = sums.map(|sum| sum / weights);
    (weights > 0.0).then(|| Point::new(x, y, z))
}

/// Where the search starts on the coarsest copies, as six numbers: each of three places (as
/// scanned, the two middles together, the two centres of brightness together, any within a
/// millimetre of one before left out), with no turn and with [`START_TURN_DEGREES`] either
/// way about each axis.
pub(super) fn starts(
    first: &(impl Grid + ?Sized),
    second: &(impl Grid + ?Sized),
    [first_coarse, ..]: &[Volume; 3],
    [second_coarse, ..]: &[Volume; 3],
    reach: f64,
) -> Vec<[f64; 6]> {
    let apart = |a: Point<Patient>, b: Point<Patient>| [b.x - a.x, b.y - a.y, b.z - a.z];
    let places = [
        [0.0; 3],
        apart(middle(first), middle(second)),
        apart(
            centre_of_brightness(first_coarse),
            centre_of_brightness(second_coarse),
        ),
    ];
    let mut kept: Vec<[f64; 3]> = Vec::new();
    for place in places {
        let near = |other: &[f64; 3]| {
            let gap: f64 = place.iter().zip(other).map(|(a, b)| (a - b).powi(2)).sum();
            gap.sqrt() < 1.0
        };
        if place.iter().all(|v| v.is_finite()) && !kept.iter().any(near) {
            kept.push(place);
        }
    }
    let arc = START_TURN_DEGREES.to_radians() * reach;
    let turns = [
        [0.0; 3],
        [arc, 0.0, 0.0],
        [-arc, 0.0, 0.0],
        [0.0, arc, 0.0],
        [0.0, -arc, 0.0],
        [0.0, 0.0, arc],
        [0.0, 0.0, -arc],
    ];
    kept.iter()
        .flat_map(|[x, y, z]| turns.iter().map(move |[a, b, c]| [*x, *y, *z, *a, *b, *c]))
        .collect()
}
