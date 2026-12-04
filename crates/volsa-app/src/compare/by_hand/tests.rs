//! A step of lining up by hand carries the scan compared as the pointer does. Every number is
//! made up.

use volsa_core::{Patient, Point};
use volsa_volume::Rigid;

use super::*;

fn apart(a: Point<Patient>, b: Point<Patient>) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

fn placed() -> Rigid {
    Rigid::from_degrees([3.0, -2.0, 4.0], [5.0, 6.0, 7.0], [8.0, -6.0, 10.0])
}

/// Shows WP-H3.
#[test]
fn a_move_carries_the_scan_compared_along_with_it() {
    let d = [4.0, -2.5, 1.0];
    let new = stepped(&placed(), &HandStep::Move { mm: d });
    let p = Point::new(20.0, -30.0, 40.0);
    let there = Point::new(p.x + d[0], p.y + d[1], p.z + d[2]);
    let (a, b) = (
        new.first_to_second().apply(there),
        placed().first_to_second().apply(p),
    );
    assert!(apart(a, b) < 1e-9);
    assert_eq!(new.about, placed().about);
}

/// Shows WP-H4.
#[test]
fn a_turn_carries_it_round_the_point_about_the_axis() {
    let c = [10.0, 20.0, 30.0];
    let turn = HandStep::Turn {
        about: c,
        axis: [0.0, 0.0, 1.0],
        degrees: 90.0,
    };
    let new = stepped(&placed(), &turn);
    let at = |x, y| Point::new(c[0] + x, c[1] + y, c[2]);
    let (old, now) = (placed().first_to_second(), new.first_to_second());
    assert!(apart(now.apply(at(0.0, 0.0)), old.apply(at(0.0, 0.0))) < 1e-9);
    // A quarter turn about z takes x to y: what was shown at c + 10 x is now shown at c + 10 y.
    assert!(apart(now.apply(at(0.0, 10.0)), old.apply(at(10.0, 0.0))) < 1e-9);
}

#[test]
fn a_step_that_is_not_a_number_leaves_the_placement_as_it_was() {
    let turn = HandStep::Turn {
        about: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        degrees: f64::NAN,
    };
    assert_eq!(stepped(&placed(), &turn), placed());
    let moved = HandStep::Move {
        mm: [f64::INFINITY, 0.0, 0.0],
    };
    assert_eq!(stepped(&placed(), &moved), placed());
}
