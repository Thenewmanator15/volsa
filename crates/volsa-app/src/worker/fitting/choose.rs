//! Which fit of two dates is used, when more than one pair of their scans was fitted. A single
//! fit on real scans can be off by several millimetres; two fits found on different pairs of
//! the same two dates that agree are trusted more than either alone.

use volsa_core::{Patient, Point, SeriesId};
use volsa_volume::{Confidence, Fit, FitOutcome, Guesses, Rigid};

use crate::compare::FitFound;

/// How far apart two fits may send any corner of the box about the first scan's middle and
/// still agree, in millimetres.
pub(super) const AGREE_MM: f64 = 4.0;
/// Half the side of that box, in millimetres: a box of 180 mm, about a head.
const BOX_HALF_MM: f64 = 90.0;
/// How many pairs that line up are wanted before a fit is chosen.
pub(super) const WANTED: usize = 2;

/// One pair of scans of the two dates, and what fitting them found.
pub(super) struct Tried {
    /// The scan of each date it was found on.
    pub(super) pair: (SeriesId, SeriesId),
    /// What was found.
    pub(super) outcome: FitOutcome,
    /// The middle of the first date's scan, in the patient.
    pub(super) middle: Point<Patient>,
    /// The places the fit found, best first, used or not.
    pub(super) guesses: Guesses,
}

/// The fit to use of those tried, and the pair it was found on. Where none can be used, the
/// guesses of the first pair tried (the most promising) that has any; `None` where none has.
/// One fit that can be used is used, said to be fair unless the fit itself is sure. Of two,
/// if they agree (no corner of a 180 mm box about the first scan's middle moves 4 mm or more
/// between them) the better is used and nothing more is said; if they do not, the one that
/// stands out more is used and said to be fair.
pub(super) fn choose(tried: &[Tried]) -> Option<(&(SeriesId, SeriesId), FitFound)> {
    let used: Vec<(&Tried, Rigid, &Fit)> = tried
        .iter()
        .filter_map(|tried| Some((tried, tried.outcome.to_use()?, fit_of(&tried.outcome)?)))
        .collect();
    match used.as_slice() {
        [] => tried
            .iter()
            .find(|tried| !tried.guesses.is_empty())
            .map(|tried| (&tried.pair, FitFound::Guessed(tried.guesses))),
        [(one, rigid, _)] => {
            let fair = one.outcome.confidence() != Confidence::Sure;
            Some((&one.pair, found(*rigid, fair)))
        }
        [a, b, ..] => {
            let corners = box_about(a.0.middle);
            let agree = a.1.farthest_apart(&b.1, &corners) < AGREE_MM;
            let pick = if agree {
                let better =
                    |one: &(&Tried, Rigid, &Fit)| (one.0.outcome.confidence(), one.2.after);
                if better(b) > better(a) { b } else { a }
            } else if b.2.standout > a.2.standout {
                b
            } else {
                a
            };
            Some((&pick.0.pair, found(pick.1, !agree)))
        }
    }
}

/// What was found, for a fit that is to be used.
fn fit_of(outcome: &FitOutcome) -> Option<&Fit> {
    match outcome {
        FitOutcome::Fitted(fit) | FitOutcome::AsScanned(fit) => Some(fit),
        FitOutcome::Failed { .. } | FitOutcome::GivenUp => None,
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

/// The eight corners of the box of 180 mm about `middle`.
fn box_about(middle: Point<Patient>) -> [Point<Patient>; 8] {
    std::array::from_fn(|at| {
        let side = |bit: usize| {
            if at & bit == 0 {
                -BOX_HALF_MM
            } else {
                BOX_HALF_MM
            }
        };
        Point::new(middle.x + side(1), middle.y + side(2), middle.z + side(4))
    })
}

#[cfg(test)]
mod tests {
    use volsa_volume::Guesses;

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
            middle: Point::new(0.0, 0.0, 0.0),
            guesses: *guesses,
        }
    }

    fn moved(mm: f64) -> Rigid {
        Rigid::from_degrees([2.0, 0.0, 0.0], [0.0; 3], [mm, -4.0, 3.0])
    }

    /// Shows WP-19.
    #[test]
    fn two_fits_that_agree_give_the_better_and_say_nothing_more() {
        // Made-up fits of two made-up dates, 1 mm apart at worst.
        let one = tried("a", FitOutcome::Fitted(fit(moved(10.0), 0.2, 0.30)));
        let two = tried("b", FitOutcome::Fitted(fit(moved(11.0), 0.15, 0.35)));
        let tried = [one, two];
        let (pair, found) = choose(&tried).expect("used");
        assert_eq!(pair.0.0, "b.1", "the more alike");
        assert!(
            matches!(found, FitFound::Lined { fair: false, .. }),
            "{found:?}"
        );
    }

    /// Shows WP-19.
    #[test]
    fn two_fits_that_disagree_give_the_one_that_stands_out_and_say_it_is_fair() {
        let one = tried("a", FitOutcome::Fitted(fit(moved(10.0), 0.25, 0.30)));
        let two = tried("b", FitOutcome::Fitted(fit(moved(16.0), 0.15, 0.40)));
        let tried = [one, two];
        let (pair, found) = choose(&tried).expect("used");
        assert_eq!(pair.0.0, "a.1", "the one that stands out");
        let FitFound::Lined { rigid, fair } = found else {
            panic!("{found:?}");
        };
        assert!(fair);
        assert_eq!(rigid, moved(10.0));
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
