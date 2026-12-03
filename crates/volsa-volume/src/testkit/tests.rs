use super::*;

#[test]
fn the_head_is_bright_inside_and_dark_outside() {
    let head = Head::new(Rigid::NONE);
    assert_eq!(head.value(Point::new(0.0, 0.0, 150.0)), 0.0);
    assert_eq!(
        head.value(Point::new(2.0, 6.0, 30.0)),
        860.0,
        "white matter"
    );
    assert_eq!(head.value(Point::new(0.0, 0.0, -88.0)), 430.0, "the neck");
}

#[test]
fn a_placed_head_is_the_same_head_moved() {
    let placed = Rigid::from_degrees([5.0, -3.0, 4.0], [0.0; 3], [12.0, -8.0, 15.0]);
    let (still, moved) = (Head::new(Rigid::NONE), Head::new(placed));
    for p in [Point::new(31.0, -38.0, 28.0), Point::new(-40.0, 10.0, -5.0)] {
        let there = placed.first_to_second().apply(p);
        assert!((still.value(p) - moved.value(there)).abs() < 1e-3);
    }
}

#[test]
fn the_bead_changes_one_small_place() {
    let (plain, changed) = (
        Head::new(Rigid::NONE),
        Head {
            bead: true,
            ..Head::new(Rigid::NONE)
        },
    );
    assert_eq!(changed.value(Point::new(-22.0, -28.0, 38.0)), 1150.0);
    assert_eq!(plain.value(Point::new(-22.0, -28.0, 38.0)), 860.0);
    assert_eq!(
        changed.value(Point::new(20.0, 0.0, 0.0)),
        plain.value(Point::new(20.0, 0.0, 0.0))
    );
}

#[test]
fn a_neck_placed_apart_moves_and_the_head_does_not() {
    let bent = Head {
        neck: Some(Rigid::from_degrees(
            [20.0, 0.0, 0.0],
            [0.0, 0.0, -60.0],
            [0.0; 3],
        )),
        ..Head::new(Rigid::NONE)
    };
    let still = Head::new(Rigid::NONE);
    assert_eq!(
        bent.value(Point::new(2.0, 6.0, 30.0)),
        still.value(Point::new(2.0, 6.0, 30.0))
    );
    // Along a line from the front of the neck to its back, the bent neck lies elsewhere.
    let differ = (-60..=80)
        .map(|y| Point::new(0.0, f64::from(y), -95.0))
        .filter(|p| (bent.value(*p) - still.value(*p)).abs() > 100.0)
        .count();
    assert!(differ > 5, "{differ} points");
}

#[test]
fn a_volume_is_the_same_every_time_and_its_noise_is_its_own() {
    let head = Head {
        noise: 20.0,
        seed: 7,
        ..Head::new(Rigid::NONE)
    };
    let grid = centred([16, 16, 12], [12.0, 12.0, 15.0]);
    let one = head.volume([16, 16, 12], grid).expect("a volume");
    assert_eq!(one, head.volume([16, 16, 12], grid).expect("a volume"));
    let other = Head { seed: 8, ..head }
        .volume([16, 16, 12], grid)
        .expect("a volume");
    assert_ne!(one, other);
    let most = one
        .values()
        .iter()
        .zip(other.values())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);
    assert!(most <= 40.0, "{most}");
}

#[test]
fn a_centred_grid_has_its_middle_at_the_origin() {
    let grid = centred([5, 4, 3], [1.0, 2.0, 3.0]);
    let middle = grid.apply(Point::new(2.0, 1.5, 1.0));
    assert_eq!((middle.x, middle.y, middle.z), (0.0, 0.0, 0.0));
}
