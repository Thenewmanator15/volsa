//! Which scans two dates are lined up on. Every scan of a date rides on its date's fit (two
//! anatomical scans shown are fine-tuned from it), whatever its kind; the fit itself is found on
//! the dates' anatomical scans (those Volsa reads as T1, T1 in 3D, T2, FLAIR or proton
//! density), never on phase, diffusion, ADC, perfusion or locating scans, whose brightness says
//! little of where the head lies. Pairs of one contrast and one plane come first, then the
//! finest and those that cover most.

use volsa_core::{Family, SeriesId, SeriesInfo, SeriesKind};
use volsa_plugins::{Contrast, contrasts_named};

use super::cannot_be_compared;
use super::lining::{Sitting, sitting_of};
use crate::naming::plain_name;
use crate::state::AppState;

/// How many pairs a worker tries, at most, before it says the two dates could not be lined up.
pub const MOST_PAIRS: usize = 3;
/// The fewest voxels along its longest side a scan needs to be lined up on.
const FEWEST: u32 = volsa_volume::FEWEST_VOXELS;
/// The anatomical contrasts.
const ANATOMICAL: [Contrast; 5] = [
    Contrast::T1,
    Contrast::T1In3d,
    Contrast::T2,
    Contrast::Flair,
    Contrast::Pd,
];
/// Words of a description that mark a scan that is not lined up on, whatever else it says.
const NEVER: [&str; 12] = [
    "phase",
    "pha",
    "adc",
    "dwi",
    "diffusion",
    "trace",
    "perf",
    "dsc",
    "asl",
    "loc",
    "scout",
    "survey",
];

/// The pairs of scans, one of each date, to line the dates of `of` and `with` up on, the most
/// promising first and [`MOST_PAIRS`] at most. Empty when either date has no anatomical scan
/// that can be lined up on.
#[must_use]
pub fn pairs_to_fit(state: &AppState, of: &SeriesId, with: &SeriesId) -> Vec<(SeriesId, SeriesId)> {
    let Some(index) = state.index.as_ref() else {
        return Vec::new();
    };
    let of_sitting = |sitting: &Sitting| {
        let in_it = |info: &&SeriesInfo| match sitting {
            Sitting::Frame(frame) => info.frame == Some(*frame),
            Sitting::Alone(series) => info.id == *series,
        };
        let infos = index.series.iter().map(|listed| &listed.info);
        let found: Vec<(&SeriesInfo, Contrast)> = infos
            .filter(in_it)
            .filter_map(|info| anatomical(info).map(|contrast| (info, contrast)))
            .collect();
        found
    };
    let (ones, others) = (
        of_sitting(&sitting_of(state, of)),
        of_sitting(&sitting_of(state, with)),
    );
    let mut scored: Vec<(f64, (SeriesId, SeriesId))> = ones
        .iter()
        .flat_map(|one| others.iter().map(move |other| (*one, *other)))
        .map(|(one, other)| (promise(one, other), (one.0.id.clone(), other.0.id.clone())))
        .collect();
    scored.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    scored
        .into_iter()
        .take(MOST_PAIRS)
        .map(|(_, pair)| pair)
        .collect()
}

/// The anatomical contrast a scan can be lined up on, if it is one: a single grey volume of
/// enough voxels that its description, or its plain name, says is T1, T1 in 3D, T2, FLAIR or
/// proton density, and nothing that marks it as a map, a phase, a diffusion or perfusion scan
/// or a locating one, nor read out in one shot as those are.
#[must_use]
pub fn anatomical(info: &SeriesInfo) -> Option<Contrast> {
    let slices = u32::try_from(info.slices).unwrap_or(u32::MAX);
    let large = info.cols.max(info.rows).max(slices) >= FEWEST;
    if cannot_be_compared(info).is_some() || !large || info.kind() != SeriesKind::Volume {
        return None;
    }
    let text = format!("{} {}", info.description, plain_name(info)).to_lowercase();
    let words = text.split(|letter: char| !letter.is_alphanumeric());
    let marked = words.into_iter().any(|word| NEVER.contains(&word));
    if marked || info.scan.family.contains(&Family::EchoPlanar) {
        return None;
    }
    let named = contrasts_named(&text);
    let mut kinds = named
        .iter()
        .filter(|contrast| ANATOMICAL.contains(contrast));
    let first = *kinds.next()?;
    let against = named.iter().any(|contrast| !ANATOMICAL.contains(contrast));
    (!against).then_some(first)
}

/// How promising a pair is: one contrast counts most, then one plane, both acquired in 3D,
/// then the finer the voxels and the more of the head they cover.
fn promise(
    (one, one_kind): (&SeriesInfo, Contrast),
    (other, other_kind): (&SeriesInfo, Contrast),
) -> f64 {
    let same = |a: Contrast, b: Contrast| {
        let t1 = |c| matches!(c, Contrast::T1 | Contrast::T1In3d);
        a == b || (t1(a) && t1(b))
    };
    let contrast = if same(one_kind, other_kind) { 4.0 } else { 0.0 };
    let plane = if one.scan.plane.is_some() && one.scan.plane == other.scan.plane {
        2.0
    } else {
        0.0
    };
    let in_3d = if one.scan.in_3d == Some(true) && other.scan.in_3d == Some(true) {
        1.0
    } else {
        0.0
    };
    let fine = |info: &SeriesInfo| -info.spacing_mm.iter().product::<f64>().max(1e-3).ln() / 3.0;
    #[expect(clippy::cast_precision_loss, reason = "a count of slices")]
    let cover = |info: &SeriesInfo| (info.slices as f64 * info.spacing_mm[2]).max(1.0).ln();
    contrast + plane + in_3d + fine(one) + fine(other) + cover(one) + cover(other)
}

#[cfg(test)]
mod tests {
    use volsa_core::{Affine, ScanFacts};

    use super::*;

    /// A made-up series of 64 slices of 4 x 4, described as `description`.
    fn described(description: &str) -> SeriesInfo {
        SeriesInfo {
            description: description.to_owned(),
            modality: "MR".to_owned(),
            rows: 4,
            cols: 4,
            slices: 64,
            spacing_mm: [1.0, 1.0, 2.0],
            voxel_to_patient: Some(Affine::identity()),
            ..SeriesInfo::default()
        }
    }

    /// Shows WP-15.
    #[test]
    fn anatomical_scans_are_lined_up_on_and_phase_diffusion_maps_and_perfusion_never() {
        let kinds = [
            ("made-up T1 axial", Some(Contrast::T1)),
            ("made-up T2 tse", Some(Contrast::T2)),
            ("made-up FLAIR", Some(Contrast::Flair)),
            ("made-up PD", Some(Contrast::Pd)),
            ("made-up T1 phase", None),
            ("made-up ADC", None),
            ("made-up T2 perf", None),
            ("made-up T1 localiser loc", None),
            ("made-up", None),
        ];
        for (description, wanted) in kinds {
            assert_eq!(anatomical(&described(description)), wanted, "{description}");
        }
        let one_shot = SeriesInfo {
            scan: ScanFacts {
                family: vec![Family::EchoPlanar],
                ..ScanFacts::default()
            },
            ..described("made-up T2")
        };
        assert_eq!(
            anatomical(&one_shot),
            None,
            "read out in one shot, as diffusion is"
        );
        let small = SeriesInfo {
            slices: 20,
            ..described("made-up T1")
        };
        assert_eq!(anatomical(&small), None, "too few voxels to line up on");
    }
}
