//! A made-up stage for pictures of light and shadow: a wall facing the patient's front, a
//! ball held in front of it, and a pit sunk into it.

use volsa_core::{Point, Volume};

use super::{MM, centred};

/// The value of everything on the stage; through the ball's window it is three quarters of
/// the way from black to white.
pub(crate) const STAGE_VALUE: f32 = 300.0;
/// The side of the stage, in voxels of 1 mm.
pub(crate) const STAGE_SIDE: u16 = 64;
/// How far behind the middle of the stage the front of the wall is, and how thick the wall
/// is, in millimetres.
pub(crate) const WALL_FRONT: f64 = 14.0;
const WALL_THICK: f64 = 12.0;
/// How far the wall reaches to each side of the middle, and up and down.
const WALL_HALF: f64 = 28.0;
/// The middle of the ball held in front of the wall, and its radius.
pub(crate) const BALL_AT: [f64; 3] = [-8.0, -6.0, 8.0];
pub(crate) const BALL_RADIUS: f64 = 6.0;
/// Where the pit is sunk into the wall, across and up, its radius and its depth.
pub(crate) const PIT_AT: [f64; 2] = [-14.0, -16.0];
pub(crate) const PIT_RADIUS: f64 = 8.0;
pub(crate) const PIT_DEPTH: f64 = 5.0;

/// The stage with or without the ball and the pit, on 64 voxels of 1 mm each way with its
/// middle at the patient origin. Seen from the front, the wall faces the viewer.
pub(crate) fn stage_with(ball: bool, pit: bool) -> Volume {
    let dims = [STAGE_SIDE; 3];
    let to_patient = centred(dims, MM);
    let mut values = Vec::new();
    for slice in 0..STAGE_SIDE {
        for row in 0..STAGE_SIDE {
            for col in 0..STAGE_SIDE {
                let voxel = Point::new(f64::from(col), f64::from(row), f64::from(slice));
                let at = to_patient.apply(voxel);
                let filled = in_the_wall(at, pit) || (ball && in_the_ball(at));
                values.push(if filled { STAGE_VALUE } else { 0.0 });
            }
        }
    }
    Volume::new(dims.map(u32::from), values, to_patient).expect("adds up")
}

/// The whole stage: the wall, the ball and the pit.
pub(crate) fn stage() -> Volume {
    stage_with(true, true)
}

fn in_the_wall(at: Point<volsa_core::Patient>, pit: bool) -> bool {
    let behind = at.y - WALL_FRONT;
    let within = at.x.abs() <= WALL_HALF && at.z.abs() <= WALL_HALF;
    let [across, up] = PIT_AT;
    let in_the_pit = pit && (at.x - across).hypot(at.z - up) <= PIT_RADIUS && behind < PIT_DEPTH;
    within && (0.0..=WALL_THICK).contains(&behind) && !in_the_pit
}

fn in_the_ball(at: Point<volsa_core::Patient>) -> bool {
    let [x, y, z] = BALL_AT;
    ((at.x - x).powi(2) + (at.y - y).powi(2) + (at.z - z).powi(2)).sqrt() <= BALL_RADIUS
}
