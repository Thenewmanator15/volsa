//! A turn and a move: how one scan's patient space lies against another's when the person
//! lay differently, written out by hand over [`Affine`].

use volsa_core::{Affine, Patient, Point};

/// A turn about a stated point followed by a move: the six numbers a fit finds, which take a
/// point of the first scan's patient space to the point of the second scan's patient space
/// where the same part of the body lies. Nothing is stretched.
///
/// The turn is made about the patient's x axis first, then y, then z, each by the right-hand
/// rule; a point `p` goes to `R (p - about) + about + shift`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rigid {
    /// The turns about the patient's x, y and z axes, in radians, made in that order.
    pub turn: [f64; 3],
    /// The point turned about, in the first scan's patient space, in millimetres. It changes
    /// nothing of where points go with no turn, and is kept so that the three turns and the
    /// move can be read apart: about the middle of a scan, a turn moves its middle nowhere.
    pub about: [f64; 3],
    /// The move made after the turn, in millimetres.
    pub shift: [f64; 3],
}

impl Rigid {
    /// No turn and no move: the scans as they were scanned.
    pub const NONE: Self = Self {
        turn: [0.0; 3],
        about: [0.0; 3],
        shift: [0.0; 3],
    };

    /// A turn given in degrees about `about`, then a move: for tests and the made-up scans,
    /// which are written in degrees.
    pub fn from_degrees(turn: [f64; 3], about: [f64; 3], shift: [f64; 3]) -> Self {
        Self {
            turn: turn.map(f64::to_radians),
            about,
            shift,
        }
    }

    /// The turn as a matrix, by rows: `R = Rz Ry Rx`.
    fn rows(&self) -> [[f64; 3]; 3] {
        let [(sx, cx), (sy, cy), (sz, cz)] = self.turn.map(f64::sin_cos);
        [
            [cz * cy, cz * sy * sx - sz * cx, cz * sy * cx + sz * sx],
            [sz * cy, sz * sy * sx + cz * cx, sz * sy * cx - cz * sx],
            [-sy, cy * sx, cy * cx],
        ]
    }

    /// From a point of the first scan's patient space to the matching point of the second's.
    pub fn first_to_second(&self) -> Affine<Patient, Patient> {
        let rows = self.rows();
        let turned = times(&rows, self.about);
        let origin = minus(plus(self.about, self.shift), turned);
        let [x, y, z] = columns(&rows);
        Affine::from_columns(x, y, z, origin)
    }

    /// From a point of the second scan's patient space back to the matching point of the
    /// first's: the turn undone, which is its transpose, after the move undone.
    pub fn second_to_first(&self) -> Affine<Patient, Patient> {
        let rows = self.rows();
        // The columns of the transpose are the rows of the turn.
        let [x, y, z] = rows;
        let back = times(&columns(&rows), plus(self.about, self.shift));
        let origin = minus(self.about, back);
        Affine::from_columns(x, y, z, origin)
    }

    /// The angle, in degrees, of the one turn that takes this fit's turn to `other`'s: how
    /// far apart the two turns are, whatever axis the difference is about.
    pub fn degrees_from(&self, other: &Self) -> f64 {
        let (mine, theirs) = (self.rows(), other.rows());
        // The trace of Rᵀ S is 1 + 2 cos θ for the turn θ from R to S.
        let trace: f64 = (0..3)
            .map(|i| {
                (0..3)
                    .map(|k| at(&mine, k, i) * at(&theirs, k, i))
                    .sum::<f64>()
            })
            .sum();
        ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos().to_degrees()
    }

    /// The farthest, in millimetres, that this fit and `other` send any of `points` apart:
    /// with a scan's eight corners, how far a fit is from another at the worst place.
    pub fn farthest_apart(&self, other: &Self, points: &[Point<Patient>]) -> f64 {
        let (mine, theirs) = (self.first_to_second(), other.first_to_second());
        points
            .iter()
            .map(|point| {
                let (a, b) = (mine.apply(*point), theirs.apply(*point));
                ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
            })
            .fold(0.0, f64::max)
    }
}

impl Default for Rigid {
    fn default() -> Self {
        Self::NONE
    }
}

fn at(rows: &[[f64; 3]; 3], row: usize, col: usize) -> f64 {
    rows.get(row)
        .and_then(|r| r.get(col))
        .copied()
        .unwrap_or(0.0)
}

fn columns(rows: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|col| std::array::from_fn(|row| at(rows, row, col)))
}

fn times(rows: &[[f64; 3]; 3], [x, y, z]: [f64; 3]) -> [f64; 3] {
    rows.map(|[a, b, c]| a * x + b * y + c * z)
}

fn plus(one: [f64; 3], other: [f64; 3]) -> [f64; 3] {
    let mut sum = one;
    for (part, add) in sum.iter_mut().zip(other) {
        *part += add;
    }
    sum
}

fn minus(one: [f64; 3], other: [f64; 3]) -> [f64; 3] {
    let mut left = one;
    for (part, take) in left.iter_mut().zip(other) {
        *part -= take;
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(a: Point<Patient>, b: Point<Patient>) -> f64 {
        ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
    }

    #[test]
    fn none_leaves_every_point_where_it_is() {
        let p = Point::new(12.0, -40.0, 7.5);
        assert!(apart(Rigid::NONE.first_to_second().apply(p), p) < 1e-12);
        assert!(apart(Rigid::NONE.second_to_first().apply(p), p) < 1e-12);
        assert_eq!(Rigid::default(), Rigid::NONE);
    }

    #[test]
    fn a_quarter_turn_about_z_takes_x_to_y_by_the_right_hand_rule() {
        let quarter = Rigid::from_degrees([0.0, 0.0, 90.0], [0.0; 3], [0.0; 3]);
        let p = quarter.first_to_second().apply(Point::new(1.0, 0.0, 0.0));
        assert!(apart(p, Point::new(0.0, 1.0, 0.0)) < 1e-12, "{p:?}");
        let about_x = Rigid::from_degrees([90.0, 0.0, 0.0], [0.0; 3], [0.0; 3]);
        let p = about_x.first_to_second().apply(Point::new(0.0, 1.0, 0.0));
        assert!(apart(p, Point::new(0.0, 0.0, 1.0)) < 1e-12, "y to z: {p:?}");
    }

    #[test]
    fn the_turns_are_made_about_x_then_y_then_z() {
        let both = Rigid::from_degrees([90.0, 0.0, 90.0], [0.0; 3], [0.0; 3]);
        // y goes to z about x; z stays where it is about z.
        let p = both.first_to_second().apply(Point::new(0.0, 1.0, 0.0));
        assert!(apart(p, Point::new(0.0, 0.0, 1.0)) < 1e-12, "{p:?}");
    }

    #[test]
    fn the_point_turned_about_stays_and_is_then_moved() {
        let fit = Rigid::from_degrees([3.0, -4.0, 5.0], [10.0, 20.0, 30.0], [1.0, 2.0, 3.0]);
        let p = fit.first_to_second().apply(Point::new(10.0, 20.0, 30.0));
        assert!(apart(p, Point::new(11.0, 22.0, 33.0)) < 1e-12, "{p:?}");
    }

    #[test]
    fn second_to_first_undoes_first_to_second() {
        let fit = Rigid::from_degrees([7.0, -3.0, 11.0], [-5.0, 30.0, 12.0], [14.0, -9.0, 4.5]);
        let there = fit.first_to_second();
        let back = fit.second_to_first();
        for p in [Point::new(0.0, 0.0, 0.0), Point::new(-80.0, 120.0, 45.0)] {
            assert!(apart(back.apply(there.apply(p)), p) < 1e-9);
            assert!(apart(there.apply(back.apply(p)), p) < 1e-9);
        }
        let inverse = there.inverse().expect("a turn can be undone");
        let p = Point::new(33.0, -7.0, 91.0);
        assert!(apart(inverse.apply(p), back.apply(p)) < 1e-9);
    }

    #[test]
    fn a_turn_keeps_lengths() {
        let fit = Rigid::from_degrees([20.0, 35.0, -50.0], [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
        let map = fit.first_to_second();
        let (a, b) = (Point::new(0.0, 0.0, 0.0), Point::new(30.0, -40.0, 0.0));
        assert!((apart(map.apply(a), map.apply(b)) - 50.0).abs() < 1e-9);
    }

    #[test]
    fn the_angle_between_two_turns_is_the_one_turn_between_them() {
        let one = Rigid::from_degrees([0.0, 0.0, 10.0], [0.0; 3], [0.0; 3]);
        let other = Rigid::from_degrees([0.0, 0.0, 13.0], [5.0; 3], [9.0; 3]);
        assert!((one.degrees_from(&other) - 3.0).abs() < 1e-9);
        assert!(one.degrees_from(&one).abs() < 1e-6);
        let tilted = Rigid::from_degrees([4.0, 0.0, 0.0], [0.0; 3], [0.0; 3]);
        assert!((Rigid::NONE.degrees_from(&tilted) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn the_farthest_apart_is_the_worst_of_the_points() {
        let moved = Rigid::from_degrees([0.0; 3], [0.0; 3], [3.0, 4.0, 0.0]);
        let points = [Point::new(0.0, 0.0, 0.0), Point::new(100.0, 0.0, 0.0)];
        assert!((Rigid::NONE.farthest_apart(&moved, &points) - 5.0).abs() < 1e-12);
        let turned = Rigid::from_degrees([0.0, 0.0, 90.0], [0.0; 3], [0.0; 3]);
        let far = Rigid::NONE.farthest_apart(&turned, &points);
        assert!((far - 100.0 * 2.0_f64.sqrt()).abs() < 1e-9, "{far}");
        assert_eq!(Rigid::NONE.farthest_apart(&turned, &[]), 0.0);
    }
}
