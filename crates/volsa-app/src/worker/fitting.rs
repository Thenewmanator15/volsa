//! Lining up two sittings for the scans compared: the fit by mutual information, run on a
//! worker while the window goes on drawing both as scanned, on the two sittings' scans most
//! alike (which a worker builds for it when they are not the two kept), given up when the
//! comparison stops or another scan is compared, and said with how far it has got.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use volsa_core::{Grid, HeldVolume, Patient, Point, SeriesId};
use volsa_dicom::{Index, IndexedSeries};
use volsa_volume::{FitOutcome, FitProgress, Guessed, fit_guessing};

use super::held::Built;
use super::volume::Build;
use super::{Shared, Workers, lock};
use crate::action::Action;
use crate::compare::{CompareAction, FitFound};

/// The most likenesses a fit asks for at one size, for saying how far it has got.
const ASKED_AT_A_SIZE: f32 = 400.0;

impl Workers {
    /// Line up the dates of the scans compared on the first of `pairs` (one scan of each date,
    /// the most promising first) that can be: each scan is taken from the store if it is kept
    /// there, and built otherwise, for the fit alone. The first fit to be used, or to find the
    /// two lined up already, is said; if none is, that they could not be lined up. Given up
    /// once the comparison stops or moves to another scan.
    pub(super) fn fit_second(&self, index: Option<&Index>, pairs: &[(SeriesId, SeriesId)]) {
        let listed = |series: &SeriesId| {
            index.and_then(|index| index.series.iter().find(|s| s.info.id == *series).cloned())
        };
        let pairs: Vec<(IndexedSeries, IndexedSeries)> = pairs
            .iter()
            .filter_map(|(of, with)| Some((listed(of)?, listed(with)?)))
            .collect();
        let Some((first, second)) = pairs.first().cloned() else {
            return;
        };
        let shared = Arc::clone(&self.shared);
        let build = Build {
            opened: shared.opened.load(Ordering::SeqCst),
            number: shared.second.number.load(Ordering::SeqCst),
            second: true,
        };
        self.spawn_build(move || {
            let given_up = || !shared.building(&build);
            let mut tried = Vec::new();
            for (of, with) in &pairs {
                let used = tried
                    .iter()
                    .filter(|it: &&Tried| it.outcome.to_use().is_some());
                if used.count() >= choose::WANTED {
                    break;
                }
                let Some((guessed, middle)) = shared.fit_pair((of, with), &build, &given_up) else {
                    continue;
                };
                let Guessed { outcome, guesses } = guessed;
                if given_up() {
                    return;
                }
                tracing::info!("two dates were lined up: {}", in_words(&outcome));
                let pair = (of.info.id.clone(), with.info.id.clone());
                tried.push(Tried {
                    pair,
                    outcome,
                    middle,
                    guesses,
                });
            }
            // Given up, nothing is said: not even that the two dates could not be lined up.
            if given_up() {
                return;
            }
            let fallback = (first.info.id, second.info.id);
            let ((of, with), found) = match choose::choose(&tried) {
                Some((pair, found)) => (pair.clone(), found),
                None => (fallback, FitFound::Failed),
            };
            shared.report(Action::Compare(CompareAction::Fitted { of, with, found }));
        });
    }
}

impl Shared {
    /// Fit the pair, saying how far it has got; `None` when either could not be had, or the
    /// fit was given up.
    fn fit_pair(
        &self,
        (of, with): (&IndexedSeries, &IndexedSeries),
        build: &Build,
        given_up: &(dyn Fn() -> bool + Sync),
    ) -> Option<(Guessed, Point<Patient>)> {
        let first = self.for_the_fit(of, build)?;
        let corners = first.corners();
        let middle = corners.iter().fold(Point::new(0.0, 0.0, 0.0), |sum, at| {
            Point::new(sum.x + at.x / 8.0, sum.y + at.y / 8.0, sum.z + at.z / 8.0)
        });
        let second = self.for_the_fit(with, build)?;
        let series = with.info.id.clone();
        let mut last = 0.0;
        let mut said = |progress: FitProgress| {
            let level = f32::from(progress.level.saturating_sub(1));
            #[expect(
                clippy::cast_precision_loss,
                reason = "a count of a few hundred, for a share"
            )]
            let within = (progress.asked as f32 / ASKED_AT_A_SIZE).min(1.0);
            let done = (level + within) / f32::from(progress.levels.max(1));
            // Said a twentieth at a time: the window has no use for more.
            if done < last + 0.05 {
                return;
            }
            last = done;
            let series = series.clone();
            self.report(Action::Compare(CompareAction::Fitting { series, done }));
        };
        let guessed = fit_guessing(&*first, &*second, None, given_up, &mut said);
        (guessed.outcome != FitOutcome::GivenUp).then_some((guessed, middle))
    }

    /// The volume of a scan for a fit: the one kept, as the scan shown or the scan compared,
    /// or one built now, counted against the memory budget while it is built and let go once
    /// the fit is done.
    fn for_the_fit(&self, listed: &IndexedSeries, build: &Build) -> Option<Arc<HeldVolume>> {
        let series = &listed.info.id;
        let store = lock(&self.volumes);
        let kept = store.get(series).or_else(|| store.second(series));
        drop(store);
        if kept.is_some() {
            return kept;
        }
        match self.build_held(listed, build) {
            Built::Whole(held) => Some(held),
            Built::Failed(..) | Built::Overtaken(_) => None,
        }
    }
}

/// How a fit ended, for the log: numbers only, nothing of the scans.
fn in_words(outcome: &FitOutcome) -> String {
    match outcome {
        FitOutcome::Fitted(fit) => format!(
            "used, {:?}, likeness {:.2} to {:.2}, covered {:.2}",
            fit.confidence(),
            fit.before,
            fit.after,
            fit.covered
        ),
        FitOutcome::AsScanned(fit) => format!("lined up as scanned, likeness {:.2}", fit.after),
        FitOutcome::Failed { found, why } => format!(
            "not used ({why:?}), likeness {:.2} to {:.2}",
            found.before, found.after
        ),
        FitOutcome::GivenUp => "given up".to_owned(),
    }
}

mod choose;
use choose::Tried;

#[cfg(test)]
mod tests;
