//! Lining two scans up while they are compared: done once for each pair of dates, on their
//! anatomical scans, used for every scan of the two dates whatever its kind, kept while the
//! export is open, and switched off and on. A fit that finds nothing to put right is not a
//! failure, and a failure is tried again when the person asks.

use volsa_core::{Affine, SeriesId};
use volsa_dicom::testkit::{SliceOptions, classic_slice};
use volsa_volume::Rigid;

use super::*;
use crate::compare::{
    ALREADY, AS_SCANNED, COULD_NOT, CompareAction, ELSEWHERE, FitFound, LINED_UP, LINING_UP,
    Lining, NOT_LINED_UP,
};
use crate::testing::indexed;

pub(super) fn act(state: &mut AppState, action: CompareAction) -> Vec<Effect> {
    reduce(state, Action::Compare(action))
}

/// The scan in view 0 compared with `with`, which a worker has ready.
pub(super) fn ready(state: &mut AppState, with: &SeriesId) -> Vec<Effect> {
    let start = CompareAction::Start {
        viewport: 0,
        with: with.clone(),
    };
    act(state, start);
    let series = with.clone();
    act(state, CompareAction::Ready { series, halved: 0 })
}

pub(super) fn moved() -> Rigid {
    Rigid::from_degrees([0.0; 3], [0.0; 3], [2.0, -3.0, 1.0])
}

pub(super) fn lined(rigid: Rigid, fair: bool) -> FitFound {
    FitFound::Lined { rigid, fair }
}

pub(super) fn words(state: &AppState) -> Vec<String> {
    state.comparing(0).expect("comparing").lining_words()
}

pub(super) fn lined_up(state: &AppState) -> Affine<volsa_core::Patient, volsa_core::Patient> {
    state.comparing(0).expect("comparing").lined_up()
}

/// The kinds of made-up scan a made-up visit holds.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// An anatomical scan: "T1" in its description.
    T1,
    /// Another anatomical scan: "T2" in its description.
    T2,
    /// A phase scan, of noise alone.
    Phase,
}

/// The number of a made-up visit's series of `kind`.
const fn number(kind: Kind) -> u8 {
    match kind {
        Kind::Phase => 1,
        Kind::T1 => 2,
        Kind::T2 => 3,
    }
}

/// The series of `kind` of made-up visit `visit` (1 or 2): 64 axial slices of 4 x 4, in the
/// visit's study and Frame of Reference.
fn series(visit: u8, kind: Kind) -> Vec<(String, Vec<u8>)> {
    let id = uid(visit, kind);
    let described = match kind {
        Kind::T1 => "made-up T1 axial",
        Kind::T2 => "made-up T2 axial",
        Kind::Phase => "made-up phase",
    };
    (0..64)
        .map(|place| {
            let options = SliceOptions {
                study_uid: format!("1.2.826.0.1.3680043.9.9999.4{visit}"),
                study_date: Some(format!("202{visit}0303")),
                series_uid: id.0.clone(),
                series_number: i32::from(number(kind)),
                series_description: described.to_owned(),
                instance_number: place + 1,
                position: Some([0.0, 0.0, f64::from(place) * 3.0]),
                frame_of_reference: Some(format!("1.2.826.0.1.3680043.9.9999.4{visit}.900")),
                ..SliceOptions::default()
            };
            (
                format!("V{visit}/{}/I{place:04}.dcm", id.0),
                classic_slice(&options),
            )
        })
        .collect()
}

pub(super) fn uid(visit: u8, kind: Kind) -> SeriesId {
    let number = number(kind);
    SeriesId(format!("1.2.826.0.1.3680043.9.9999.4{visit}.{number}"))
}

/// Two made-up visits, each with a phase scan of noise and, with `anatomical`, an anatomical
/// scan; the first visit's scan of `kind` shown.
pub(super) fn two_visits(kind: Kind, anatomical: bool) -> AppState {
    let kinds: &[Kind] = if anatomical {
        &[Kind::Phase, Kind::T1]
    } else {
        &[Kind::Phase]
    };
    visits_of(kinds, kind)
}

/// Two made-up visits, each with a scan of each of `kinds`; the first visit's scan of `shown`
/// shown.
pub(super) fn visits_of(kinds: &[Kind], shown: Kind) -> AppState {
    let files: Vec<(String, Vec<u8>)> = kinds
        .iter()
        .flat_map(|kind| [series(1, *kind), series(2, *kind)].concat())
        .collect();
    let mut state = AppState::default();
    reduce(&mut state, Action::IndexProgress(indexed(files)));
    let shown = uid(1, shown);
    reduce(
        &mut state,
        Action::SelectSeries {
            viewport: 0,
            series: shown,
        },
    );
    state
}

/// What a worker says when it has lined the two visits up on their anatomical scans.
pub(super) fn fitted_on_the_t1s(found: &FitFound) -> CompareAction {
    CompareAction::Fitted {
        of: uid(1, Kind::T1),
        with: uid(2, Kind::T1),
        found: *found,
    }
}

/// Shows WP-15.
#[test]
fn a_phase_scan_of_one_date_is_lined_up_with_the_other_by_the_fit_of_their_anatomical_scans() {
    let mut state = two_visits(Kind::Phase, true);
    let effects = ready(&mut state, &uid(2, Kind::Phase));
    let asked = Effect::FitSecond {
        pairs: vec![(uid(1, Kind::T1), uid(2, Kind::T1))],
    };
    assert_eq!(
        effects,
        [asked],
        "the anatomical scans, never the phase ones"
    );
    let asked = act(&mut state, fitted_on_the_t1s(&lined(moved(), false)));
    assert_eq!(asked, [], "a phase scan is not fine-tuned on");
    assert_eq!(words(&state), [LINED_UP, ELSEWHERE]);
    assert_eq!(lined_up(&state), moved().first_to_second());
    // Any other scan of the two dates rides on the same fit, asked of no one.
    act(&mut state, CompareAction::Stop(0));
    assert_eq!(ready(&mut state, &uid(2, Kind::T1)), []);
    assert_eq!(lined_up(&state), moved().first_to_second());
}

/// Shows WP-14.
#[test]
fn the_fit_is_switched_off_and_on_and_kept_while_the_export_is_open() {
    let mut state = two_visits(Kind::T1, true);
    let asked = ready(&mut state, &uid(2, Kind::T1));
    assert!(matches!(asked[..], [Effect::FitSecond { .. }]), "{asked:?}");
    assert_eq!(words(&state), [LINING_UP]);
    let series = uid(2, Kind::T1);
    act(&mut state, CompareAction::Fitting { series, done: 0.4 });
    let lining = state.comparing(0).expect("comparing").lining;
    assert_eq!(lining, Lining::Fitting(0.4));
    act(&mut state, fitted_on_the_t1s(&lined(moved(), true)));
    assert_eq!(words(&state).len(), 2, "a fair match says so");
    assert_eq!(act(&mut state, CompareAction::ToggleFit(0)), []);
    assert_eq!(words(&state), [NOT_LINED_UP]);
    assert_eq!(lined_up(&state), Affine::identity());
    assert_eq!(act(&mut state, CompareAction::ToggleFit(0)), []);
    assert_eq!(words(&state)[0], LINED_UP);
    reduce(&mut state, Action::OpenPath("made-up".into()));
    assert_eq!(state.besides.fits, []);
}

/// Shows WP-16.
#[test]
fn nothing_to_put_right_is_already_lined_up_and_a_failure_is_tried_again_when_asked() {
    for (found, said) in [(FitFound::Already, ALREADY), (FitFound::Failed, COULD_NOT)] {
        let mut state = two_visits(Kind::T1, true);
        ready(&mut state, &uid(2, Kind::T1));
        act(&mut state, fitted_on_the_t1s(&found));
        assert_eq!(words(&state), [said]);
        assert_eq!(lined_up(&state), Affine::identity());
    }
    let mut state = two_visits(Kind::T1, true);
    ready(&mut state, &uid(2, Kind::T1));
    act(&mut state, fitted_on_the_t1s(&FitFound::Failed));
    act(&mut state, CompareAction::ToggleFit(0));
    let again = act(&mut state, CompareAction::ToggleFit(0));
    assert!(matches!(again[..], [Effect::FitSecond { .. }]), "{again:?}");
}

/// Shows WP-16.
#[test]
fn two_dates_with_no_anatomical_scan_cannot_be_lined_up_and_say_so_at_once() {
    let mut state = two_visits(Kind::Phase, false);
    assert_eq!(ready(&mut state, &uid(2, Kind::Phase)), []);
    assert_eq!(words(&state), [COULD_NOT]);
    assert_eq!(lined_up(&state), Affine::identity());
}

/// Shows WP-14.
#[test]
fn two_scans_of_one_sitting_are_as_scanned_until_the_person_asks_for_the_fit() {
    let mut state = two_visits(Kind::Phase, true);
    // The first visit's two scans share its Frame of Reference.
    assert_eq!(
        ready(&mut state, &uid(1, Kind::T1)),
        [],
        "nothing is fitted unasked"
    );
    assert_eq!(words(&state), [AS_SCANNED]);
    let asked = act(&mut state, CompareAction::ToggleFit(0));
    assert!(matches!(asked[..], [Effect::FitSecond { .. }]), "{asked:?}");
    assert_eq!(words(&state), [LINING_UP]);
}
