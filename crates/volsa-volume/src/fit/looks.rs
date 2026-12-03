//! The fit across kinds of MRI scan: every look of the made-up head against every other, on
//! two visits, in axial, coronal and sagittal stacks, thin and thick, with and without a
//! brightness that slopes across the head. Each pair must be lined up within 1 mm of the
//! truth or refused; a fit used that is wrong by more than 2 mm is a fault.

use volsa_core::Volume;

use super::cases::{Case, Run, moved, run};
use super::{FitOutcome, Rigid};
use crate::testkit::{Head, Look, centred};

/// Every look, in the order of the matrix.
pub(super) const LOOKS: [Look; 6] = [
    Look::T1,
    Look::T2,
    Look::Flair,
    Look::Pd,
    Look::Diffusion,
    Look::Noise,
];

/// How one visit's scan is made.
#[derive(Debug, Clone, Copy)]
pub(super) struct Scan {
    pub look: Look,
    /// Across which axis its slices lie: 0 sagittal, 1 coronal, 2 axial.
    pub across: usize,
    pub thick: bool,
    pub sloped: bool,
}

/// The ways the two visits' scans are laid, for each pair of looks: (across, thick, sloped)
/// for the first and the second.
pub(super) const LAYOUTS: [[(usize, bool, bool); 2]; 4] = [
    [(2, false, false), (2, false, false)],
    [(2, false, true), (0, true, true)],
    [(1, true, true), (2, false, false)],
    [(0, false, false), (1, true, true)],
];

/// One visit's scan of the head placed by `placed`, at `apart` millimetres within slices.
fn scan_of(scan: Scan, placed: Rigid, visit: u64, apart: f64) -> Volume {
    // A diffusion scan is coarse: 2.5 mm at the finest.
    let within = if scan.look == Look::Diffusion {
        apart.max(2.5)
    } else {
        apart
    };
    let thickness = if scan.thick {
        (2.0 * within).max(5.0)
    } else {
        within
    };
    let spacing: [f64; 3] = std::array::from_fn(|axis| {
        if axis == scan.across {
            thickness
        } else {
            within
        }
    });
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred voxels"
    )]
    let dims: [u32; 3] = std::array::from_fn(|axis| {
        let field = if axis == 2 { 200.0 } else { 256.0 };
        (field / spacing.get(axis).copied().unwrap_or(1.0)).round() as u32
    });
    // Noise of 60 at 1 mm, less in larger voxels; three times as much in a diffusion scan.
    let size = spacing.iter().product::<f64>().sqrt();
    let louder = if scan.look == Look::Diffusion {
        3.0
    } else {
        1.0
    };
    let shading = match (scan.sloped, visit % 2) {
        (false, _) => [0.0; 3],
        (true, 1) => [0.0012, -0.0008, 0.0016],
        (true, _) => [-0.0010, 0.0012, -0.0006],
    };
    let head = Head {
        #[expect(clippy::cast_possible_truncation, reason = "a few tens")]
        noise: (60.0 * louder / size) as f32,
        seed: visit,
        shading,
        look: scan.look,
        ..Head::new(placed)
    };
    head.volume(dims, centred(dims, spacing)).expect("a volume")
}

/// The pair of visits: the first scan of the head as it lay, the second of it turned and
/// moved, with a bead more.
pub(super) fn pair(first: Scan, second: Scan, apart: f64) -> Case {
    let truth = moved();
    Case {
        name: "a pair of looks",
        first: scan_of(first, Rigid::NONE, 1, apart),
        second: scan_of(second, truth, 2, apart),
        mask: None,
        truth: Some(truth),
    }
}

/// What came of one pair: the error of a fit used, in millimetres, or `None` when refused.
pub(super) fn ended(done: &Run) -> Option<f64> {
    match done.outcome {
        FitOutcome::Fitted(_) | FitOutcome::AsScanned(_) => done.worst_mm,
        FitOutcome::Failed { .. } | FitOutcome::GivenUp => None,
    }
}

/// The two scans of one layout for a pair of looks.
pub(super) fn scans(first: Look, second: Look, layout: usize) -> (Scan, Scan) {
    let [one, other] = LAYOUTS.get(layout).copied().unwrap_or(LAYOUTS[0]);
    let made = |look, (across, thick, sloped): (usize, bool, bool)| Scan {
        look,
        across,
        thick,
        sloped,
    };
    (made(first, one), made(second, other))
}

/// One cell of the matrix: the worst error of the fits used over every layout, and how many
/// layouts were refused, in words.
pub(super) fn cell(first: Look, second: Look, apart: f64) -> (Option<f64>, usize, String) {
    let (mut worst, mut refused) = (None::<f64>, 0);
    for layout in 0..LAYOUTS.len() {
        let (a, b) = scans(first, second, layout);
        match ended(&run(&pair(a, b, apart))) {
            Some(error) => worst = Some(worst.map_or(error, |w| w.max(error))),
            None => refused += 1,
        }
    }
    let words = match (worst, refused) {
        (None, _) => "refused".to_owned(),
        (Some(w), 0) => format!("{w:.2}"),
        (Some(w), n) => format!("{w:.2} ({n} refused)"),
    };
    (worst, refused, words)
}
