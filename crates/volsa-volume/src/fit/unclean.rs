//! Made-up pairs as unclean as real scans of a head: tissues with a texture of their own, a
//! visit's blotches of brightness, softer edges and much more noise, beyond the noise, slope
//! and coverage of the other pairs. Two visits of this head lined up are as little alike as
//! real scans of a head are, and the fit's thresholds are set on them. Every number is made
//! up.

use volsa_core::Volume;

use super::Rigid;
use super::cases::{Case, case, head_at, moved, on_plain, unrelated};
use super::cases_more::{on_stack, stack};
use crate::testkit::Head;

/// How much each voxel's brightness within a tissue varies, as a share, over some 6 mm.
const TEXTURE: f32 = 0.45;
/// How much a visit's brightness varies, as a share, over some 30 mm.
const BLOTCHES: f32 = 0.45;
/// How much softer every edge is, in millimetres.
const SOFT_MM: f64 = 3.0;
/// How many times the noise of the other pairs.
const NOISIER: f32 = 8.0;

/// `head` made as unclean as a real one.
pub(super) fn as_real(head: Head) -> Head {
    Head {
        texture: TEXTURE,
        blotches: BLOTCHES,
        soft_mm: SOFT_MM,
        noise: head.noise * NOISIER,
        ..head
    }
}

/// The unclean head of a visit: seed 1 for the first, 2 for the second.
fn visit(placed: Rigid, seed: u64, apart: f64) -> Head {
    as_real(head_at(placed, seed, apart))
}

/// The unclean pairs, each with the truth where there is one.
pub(super) fn pairs(apart: f64) -> Vec<Case> {
    let first = || on_plain(&visit(Rigid::NONE, 1, apart), apart);
    let far = Rigid::from_degrees([12.0, -6.0, 20.0], [0.0; 3], [-10.0, 14.0, 6.0]);
    let second = on_plain(
        &Head {
            bead: true,
            ..visit(moved(), 2, apart)
        },
        apart,
    );
    let inverted = Volume::new(
        second.dims(),
        second.values().iter().map(|v| 1000.0 - v).collect(),
        second.voxel_to_patient(),
    )
    .expect("adds up");
    vec![
        case("unclean: turned and moved", first(), second, Some(moved())),
        case(
            "unclean: contrast inverted",
            first(),
            inverted,
            Some(moved()),
        ),
        case(
            "unclean: turned far",
            first(),
            on_plain(&visit(far, 2, apart), apart),
            Some(far),
        ),
        case(
            "unclean: cubes against 6.5 mm axial",
            first(),
            on_stack(&visit(moved(), 2, apart), stack(apart, 2, 6.5)),
            Some(moved()),
        ),
        case(
            "unclean: already lined up",
            first(),
            on_plain(&visit(Rigid::NONE, 2, apart), apart),
            Some(Rigid::NONE),
        ),
        case(
            "unclean: against unrelated shapes",
            first(),
            unrelated(apart).second,
            None,
        ),
    ]
}
