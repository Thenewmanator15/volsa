//! Made-up pairs of scans for the fit's tests and measurements, at any size: `apart` is the
//! voxel size of the plainest scan in millimetres, 1 for the full size and 4 for the size the
//! tests run at. Every number is made up.

use volsa_core::{Grid, Volume};

use super::{FitOutcome, Rigid, fit};
use crate::testkit::{Head, centred};

/// A pair to line up, and the fit that lines it up, where there is one.
pub(super) struct Case {
    pub name: &'static str,
    pub first: Volume,
    pub second: Volume,
    pub mask: Option<Volume>,
    pub truth: Option<Rigid>,
}

/// What came of fitting a case.
pub(super) struct Run {
    pub outcome: FitOutcome,
    /// How far the fit found sends the first scan's corners from where the truth does.
    pub worst_mm: Option<f64>,
    /// How far apart they send the corners of the smaller of the two scans: where both are
    /// shown, for a slab.
    pub shared_mm: Option<f64>,
    /// The angle of the turn between the fit found and the truth.
    pub degrees: Option<f64>,
    pub seconds: f64,
}

/// The turn and move the second date's head is placed by, in most pairs.
pub(super) fn moved() -> Rigid {
    Rigid::from_degrees([4.0, -3.0, 5.0], [0.0; 3], [12.0, -8.0, 15.0])
}

fn plain(apart: f64) -> ([u32; 3], [f64; 3]) {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred voxels"
    )]
    let count = |mm: f64| (mm / apart).round() as u32;
    ([count(256.0), count(256.0), count(200.0)], [apart; 3])
}

/// The head on one date in voxels `apart` millimetres across, as real scans of a head are:
/// noise of 60 either way at 1 mm (a fifteenth of white matter's brightness), falling as a
/// voxel grows as a scanner's does; and a brightness that slopes across the head by some 10
/// to 20 per cent, one way on odd dates and another on even ones.
pub(super) fn head_at(placed: Rigid, seed: u64, apart: f64) -> Head {
    let shading = if seed % 2 == 1 {
        [0.0012, -0.0008, 0.0016]
    } else {
        [-0.0010, 0.0012, -0.0006]
    };
    Head {
        #[expect(clippy::cast_possible_truncation, reason = "a few tens")]
        noise: (60.0 / apart.powf(1.5)) as f32,
        seed,
        shading,
        ..Head::new(placed)
    }
}

/// The head on the plain grid; on even dates the grid starts 9 mm higher and ends 1 mm
/// higher, as two scans of one head never cover quite the same.
pub(super) fn on_plain(head: &Head, apart: f64) -> Volume {
    let (dims, spacing) = plain(apart);
    if head.seed % 2 == 1 {
        return head.volume(dims, centred(dims, spacing)).expect("a volume");
    }
    let [cols, rows, _] = dims;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred"
    )]
    let shorter = [cols, rows, (192.0 / apart).round() as u32];
    let low = centred(shorter, spacing);
    let [x, y, z] = low.columns();
    let [ox, oy, oz] = low.origin();
    let grid = volsa_core::Affine::from_columns(x, y, z, [ox, oy, oz + 5.0]);
    head.volume(shorter, grid).expect("a volume")
}

pub(super) fn case(
    name: &'static str,
    first: Volume,
    second: Volume,
    truth: Option<Rigid>,
) -> Case {
    Case {
        name,
        first,
        second,
        mask: None,
        truth,
    }
}

/// The same head on two dates: turned a few degrees about each axis and moved 1 to 2 cm,
/// with a bead more and noise of its own.
pub(super) fn turned(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 1, apart), apart);
    let second = Head {
        bead: true,
        ..head_at(moved(), 2, apart)
    };
    case(
        "turned and moved",
        first,
        on_plain(&second, apart),
        Some(moved()),
    )
}

/// As [`turned`], the second's brightness turned upside down: tissue dark in one is bright in
/// the other.
pub(super) fn inverted(apart: f64) -> Case {
    let Case { first, second, .. } = turned(apart);
    let values = second.values().iter().map(|v| 1000.0 - v).collect();
    let second = Volume::new(second.dims(), values, second.voxel_to_patient()).expect("adds up");
    case("contrast inverted", first, second, Some(moved()))
}

/// As [`turned`], the second of another kind of scan that shows less: tissues of the first
/// fall together in it (its brightness is how far the first's is from 500), with more noise.
/// The two are little alike even lined up, as real scans of two kinds are.
pub(super) fn faint(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 1, apart), apart);
    #[expect(clippy::cast_possible_truncation, reason = "a few hundred")]
    let second = Head {
        noise: (250.0 / apart.powf(1.5)) as f32,
        bead: true,
        ..head_at(moved(), 2, apart)
    };
    let second = on_plain(&second, apart);
    let values = second.values().iter().map(|v| (v - 500.0).abs()).collect();
    let second = Volume::new(second.dims(), values, second.voxel_to_patient()).expect("adds up");
    case("faint likeness", first, second, Some(moved()))
}

/// The first in thick slices of fine voxels, the second in cubes, turned and moved.
pub(super) fn thick_slices(apart: f64) -> Case {
    let spacing = [0.9 * apart, 0.9 * apart, 3.0 * apart];
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred voxels"
    )]
    let dims = [230.0, 230.0, 180.0]
        .into_iter()
        .zip(spacing)
        .map(|(mm, apart)| (mm / apart).round() as u32);
    let dims: [u32; 3] = dims.collect::<Vec<_>>().try_into().expect("three");
    let first = head_at(Rigid::NONE, 3, apart)
        .volume(dims, centred(dims, spacing))
        .expect("a volume");
    let second = on_plain(&head_at(moved(), 4, apart), apart);
    case("0.9 x 0.9 x 3 against cubes", first, second, Some(moved()))
}

/// The second a slab of 60 mm across the top of the head, turned and moved.
pub(super) fn slab(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 5, apart), apart);
    let (dims, spacing) = plain(apart);
    let slices = (60.0 / apart).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few voxels"
    )]
    let slab = [dims[0], dims[1], slices as u32];
    let low = centred(slab, spacing);
    let [x, y, z] = low.columns();
    let mut origin = low.origin();
    origin[2] += 30.0;
    let grid = volsa_core::Affine::from_columns(x, y, z, origin);
    let second = head_at(moved(), 6, apart)
        .volume(slab, grid)
        .expect("a volume");
    case("a slab of the second", first, second, Some(moved()))
}

/// The same head twice, in the same place, with different noise.
pub(super) fn aligned(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 7, apart), apart);
    let second = on_plain(&head_at(Rigid::NONE, 8, apart), apart);
    case("already lined up", first, second, Some(Rigid::NONE))
}

/// A head lying turned far: 20 degrees about the vertical, 12 about the side.
pub(super) fn far_turned(apart: f64) -> Case {
    let truth = Rigid::from_degrees([12.0, -6.0, 20.0], [0.0; 3], [-10.0, 14.0, 6.0]);
    let first = on_plain(&head_at(Rigid::NONE, 9, apart), apart);
    let second = on_plain(&head_at(truth, 10, apart), apart);
    case("turned far", first, second, Some(truth))
}

/// The neck bent on the second date: the head turned and moved, the neck turned 25 degrees
/// more about the side and 12 more about the vertical, about the top of the neck. With a mask
/// over the head of the first when `masked`.
pub(super) fn bent_neck(apart: f64, masked: bool) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 11, apart), apart);
    let bend = Rigid::from_degrees([25.0, 0.0, 12.0], [0.0, 0.0, -60.0], [0.0; 3]);
    let second = on_plain(
        &Head {
            neck: Some(bend),
            ..head_at(moved(), 12, apart)
        },
        apart,
    );
    let mask = masked.then(|| {
        let values = (0..first.values().len())
            .map(|at| {
                let [cols, rows, _] = first.dims().map(|n| n as usize);
                let voxel = volsa_core::Point::new(
                    (at % cols) as f64,
                    (at / cols % rows) as f64,
                    (at / (cols * rows)) as f64,
                );
                let z = first.voxel_to_patient().apply(voxel).z;
                if z > -30.0 { 1.0 } else { 0.0 }
            })
            .collect();
        Volume::new(first.dims(), values, first.voxel_to_patient()).expect("adds up")
    });
    let name = if masked {
        "bent neck, head masked"
    } else {
        "bent neck, no mask"
    };
    Case {
        mask,
        ..case(name, first, second, Some(moved()))
    }
}

/// The head against a scan of things it is not: blocks and rods.
pub(super) fn unrelated(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 13, apart), apart);
    let (dims, spacing) = plain(apart);
    let grid = centred(dims, spacing);
    let values = (0..dims.iter().map(|n| *n as usize).product::<usize>())
        .map(|at| {
            let [cols, rows, _] = dims.map(|n| n as usize);
            let p = grid.apply(volsa_core::Point::new(
                (at % cols) as f64,
                (at / cols % rows) as f64,
                (at / (cols * rows)) as f64,
            ));
            let block = (p.x - 40.0).abs() < 30.0 && (p.y + 20.0).abs() < 50.0 && p.z.abs() < 70.0;
            let rod = (p.x + 60.0).hypot(p.y - 50.0) < 12.0;
            if block {
                700.0
            } else if rod {
                300.0
            } else {
                0.0
            }
        })
        .collect();
    let second = Volume::new(dims, values, grid).expect("adds up");
    case("unrelated shapes", first, second, None)
}

/// The head against a scan of one value.
pub(super) fn flat(apart: f64) -> Case {
    let first = on_plain(&head_at(Rigid::NONE, 14, apart), apart);
    let second = Volume::new(
        first.dims(),
        vec![300.0; first.values().len()],
        first.voxel_to_patient(),
    )
    .expect("adds up");
    case("one value", first, second, None)
}

/// Fit a case, timing it.
pub(super) fn run(case: &Case) -> Run {
    let start = std::time::Instant::now();
    let outcome = fit(
        &case.first,
        &case.second,
        case.mask.as_ref().map(|mask| mask as &dyn Grid),
        &|| false,
        &mut |_| {},
    );
    let seconds = start.elapsed().as_secs_f64();
    let found = match outcome {
        // What the window would show: as scanned when lined up already.
        FitOutcome::AsScanned(_) => Some(Rigid::NONE),
        FitOutcome::Fitted(fit) | FitOutcome::Failed { found: fit, .. } => Some(fit.rigid),
        FitOutcome::GivenUp => None,
    };
    let corners = case.first.corners();
    let worst_mm = case
        .truth
        .zip(found)
        .map(|(truth, found)| truth.farthest_apart(&found, &corners));
    let shared_mm = case.truth.zip(found).map(|(truth, found)| {
        let size = |volume: &Volume| {
            volume
                .dims()
                .into_iter()
                .zip(volume.spacing_mm())
                .map(|(count, apart)| f64::from(count) * apart)
                .product::<f64>()
        };
        let smaller = if size(&case.second) < size(&case.first) {
            let back = truth.second_to_first();
            case.second.corners().map(|corner| back.apply(corner))
        } else {
            corners
        };
        truth.farthest_apart(&found, &smaller)
    });
    let degrees = case
        .truth
        .zip(found)
        .map(|(truth, found)| truth.degrees_from(&found));
    Run {
        outcome,
        worst_mm,
        shared_mm,
        degrees,
        seconds,
    }
}
