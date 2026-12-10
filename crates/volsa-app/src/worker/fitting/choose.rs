//! Which fit of two dates is used: the first pair of their scans, the most promising first,
//! whose fit can be used, said to be fair unless the fit itself is sure.
//!
//! Two pairs of the same two dates were once fitted and compared, and fits more than 4 mm
//! apart said to be fair. That measured the person, not the fit: the head moves between the
//! scans of one visit (on public scans of five people, 0.7 to 6.3 mm at the corners of a
//! 180 mm box between the T1 and the T2 of a visit), so two right fits found on two pairs
//! differ by that much, and on three of the five people the T1s' and the T2s' fits, each
//! within 0.2 mm of `SimpleITK`'s, were 4.2 to 9.0 mm apart. How far a fit can be trusted rests
//! on what the fit itself measures: how far it stands out, how alike it leaves the scans and
//! how much it covers (`docs/measurements/2026-12-10-the-fit-on-whole-heads.md`).

use volsa_core::SeriesId;
use volsa_volume::{Confidence, FitOutcome, Guesses, Rigid};

use crate::compare::FitFound;

/// One pair of scans of the two dates, and what fitting them found.
pub(super) struct Tried {
    /// The scan of each date it was found on.
    pub(super) pair: (SeriesId, SeriesId),
    /// What was found.
    pub(super) outcome: FitOutcome,
    /// The places the fit found, best first, used or not.
    pub(super) guesses: Guesses,
}

/// The fit to use of those tried, and the pair it was found on: the first that can be used,
/// said to be fair unless the fit itself is sure. Where none can be used, the guesses of the
/// first pair tried (the most promising) that has any; `None` where none has.
pub(super) fn choose(tried: &[Tried]) -> Option<(&(SeriesId, SeriesId), FitFound)> {
    let used = tried
        .iter()
        .find_map(|tried| Some((tried, tried.outcome.to_use()?)));
    match used {
        Some((one, rigid)) => {
            let fair = one.outcome.confidence() != Confidence::Sure;
            Some((&one.pair, found(rigid, fair)))
        }
        None => tried
            .iter()
            .find(|tried| !tried.guesses.is_empty())
            .map(|tried| (&tried.pair, FitFound::Guessed(tried.guesses))),
    }
}

/// What the view is told of a turn and move to use: nothing to put right when it moves
/// nothing.
fn found(rigid: Rigid, fair: bool) -> FitFound {
    if rigid == Rigid::NONE {
        FitFound::Already
    } else {
        FitFound::Lined { rigid, fair }
    }
}

#[cfg(test)]
mod tests {
    use volsa_volume::{Fit, Guesses};

    use super::*;

    fn fit(rigid: Rigid, standout: f64, after: f64) -> Fit {
        Fit {
            rigid,
            before: 0.1,
            after,
            covered: 0.8,
            standout,
        }
    }

    fn tried(name: &str, outcome: FitOutcome) -> Tried {
        guessing(name, outcome, &Guesses::NONE)
    }

    fn guessing(name: &str, outcome: FitOutcome, guesses: &Guesses) -> Tried {
        Tried {
            pair: (SeriesId(format!("{name}.1")), SeriesId(format!("{name}.2"))),
            outcome,
            guesses: *guesses,
        }
    }

    fn moved(mm: f64) -> Rigid {
        Rigid::from_degrees([2.0, 0.0, 0.0], [0.0; 3], [mm, -4.0, 3.0])
    }

    /// Shows WP-19.
    #[test]
    fn the_first_fit_used_is_kept_sure_or_fair_as_the_fit_itself_says_whatever_another_finds() {
        // Two made-up pairs of two made-up dates, 6 mm apart at the corners, as two pairs of a
        // person who moved between the scans of a visit are: the first is kept either way.
        let sure = tried("a", FitOutcome::Fitted(fit(moved(10.0), 0.35, 0.30)));
        let other = tried("b", FitOutcome::Fitted(fit(moved(16.0), 0.5, 0.40)));
        let pairs = [sure, other];
        let (pair, found) = choose(&pairs).expect("used");
        assert_eq!(pair.0.0, "a.1", "the first that can be used");
        assert_eq!(
            found,
            FitFound::Lined {
                rigid: moved(10.0),
                fair: false
            },
            "sure: nothing more is said"
        );
        let fair = tried("c", FitOutcome::Fitted(fit(moved(10.0), 0.2, 0.30)));
        let same = tried("d", FitOutcome::Fitted(fit(moved(10.0), 0.2, 0.30)));
        let pairs = [fair, same];
        let (_, found) = choose(&pairs).expect("used");
        assert!(
            matches!(found, FitFound::Lined { fair: true, .. }),
            "fair however many pairs agree with it: {found:?}"
        );
    }

    /// Shows WP-19.
    #[test]
    fn one_fit_alone_is_fair_unless_sure_and_lined_up_as_scanned_is_already() {
        let failed = FitOutcome::Failed {
            found: fit(Rigid::NONE, 0.0, 0.0),
            why: volsa_volume::Unfit::Unlike,
        };
        let alone = [
            tried("a", failed),
            tried("b", FitOutcome::Fitted(fit(moved(10.0), 0.15, 0.2))),
        ];
        let (pair, found) = choose(&alone).expect("used");
        assert_eq!(pair.0.0, "b.1");
        assert!(
            matches!(found, FitFound::Lined { fair: true, .. }),
            "{found:?}"
        );
        let as_scanned = [tried("c", FitOutcome::AsScanned(fit(moved(0.5), 0.2, 0.4)))];
        assert_eq!(
            choose(&as_scanned).map(|(_, found)| found),
            Some(FitFound::Already)
        );
        let none = [tried("d", FitOutcome::GivenUp)];
        assert!(choose(&none).is_none());
    }

    /// Shows WP-H1.
    #[test]
    fn none_used_gives_the_guesses_of_the_first_pair_that_has_any() {
        let failed = FitOutcome::Failed {
            found: fit(Rigid::NONE, 0.0, 0.0),
            why: volsa_volume::Unfit::NoPeak,
        };
        let guess = |mm: f64, likeness| volsa_volume::Guess {
            rigid: moved(mm),
            likeness,
        };
        let guesses_b = Guesses::of([guess(10.0, 0.2), guess(40.0, 0.1)]);
        let guesses_c = Guesses::of([guess(20.0, 0.3)]);
        let tried = [
            tried("a", failed),
            guessing("b", failed, &guesses_b),
            guessing("c", failed, &guesses_c),
        ];
        let (pair, found) = choose(&tried).expect("a guess");
        assert_eq!(pair, &tried[1].pair);
        assert_eq!(found, FitFound::Guessed(guesses_b));
    }
}
