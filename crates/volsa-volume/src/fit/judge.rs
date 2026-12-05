//! What the search found, measured on the finest copies: whether it is to be used, and the
//! guesses it leaves.

use super::copies::GaveUp;
use super::finding::Searched;
use super::guesses::{Guess, Guesses, MOST_GUESSES};
use super::setup::Setup;
use super::verdict::{verdict, verdict_near};
use super::{Fit, FitOutcome, LEAST_COVERED, PROBE_MM, Rigid};

impl Setup {
    /// What the search found, measured on the finest copies, and whether it is to be used.
    pub(super) fn judge(
        &self,
        at: &[f64; 6],
        rivalled: bool,
        give_up: &(dyn Fn() -> bool + Sync),
    ) -> Result<FitOutcome, GaveUp> {
        let found = self.measured(at, give_up)?;
        let moved = Rigid::NONE.farthest_apart(&found.rigid, &self.corners);
        Ok(verdict(found, moved, rivalled))
    }

    /// What a fine-tune found at `at`, measured on the finest copies, judged against the
    /// person's placement at `start` (see [`verdict_near`]).
    pub(super) fn judge_near(
        &self,
        at: &[f64; 6],
        start: &[f64; 6],
        give_up: &(dyn Fn() -> bool + Sync),
    ) -> Result<FitOutcome, GaveUp> {
        let found = self.measured(at, give_up)?;
        let Some(finest) = self.levels.last() else {
            return Err(GaveUp);
        };
        let person = self.score(finest, start, &mut Vec::new()).value;
        Ok(verdict_near(found, person, self.within(at)))
    }

    /// The fit at six numbers, measured on the finest copies: how alike as scanned and with
    /// it, how much it covers, and how far it stands out from the fits around it.
    pub(super) fn measured(
        &self,
        at: &[f64; 6],
        give_up: &(dyn Fn() -> bool + Sync),
    ) -> Result<Fit, GaveUp> {
        let Some(finest) = self.levels.last() else {
            return Err(GaveUp);
        };
        let rigid = self.rigid(at);
        let mut parts = Vec::new();
        let before = self.score(finest, &[0.0; 6], &mut parts);
        let after = self.score(finest, at, &mut parts);
        let mut around = 0.0;
        for axis in 0..6 {
            for way in [PROBE_MM, -PROBE_MM] {
                if give_up() {
                    return Err(GaveUp);
                }
                let mut probe = *at;
                if let Some(number) = probe.get_mut(axis) {
                    *number += way;
                }
                around += self.score(finest, &probe, &mut parts).value / 12.0;
            }
        }
        let standout = if after.value > 0.0 {
            (after.value - around) / after.value
        } else {
            0.0
        };
        Ok(Fit {
            rigid,
            before: before.value,
            after: after.value,
            covered: after.covered,
            standout,
        })
    }

    /// The places the search found, each measured on the finest copies: the one chosen first,
    /// then the others by how alike the scans are there, best first; one covering less than
    /// [`LEAST_COVERED`] of the first is left out, and at most [`MOST_GUESSES`] are kept.
    pub(super) fn guesses(
        &self,
        searched: &Searched,
        give_up: &(dyn Fn() -> bool + Sync),
    ) -> Result<Guesses, GaveUp> {
        let Some(finest) = self.levels.last() else {
            return Err(GaveUp);
        };
        let mut parts = Vec::new();
        let mut measure = |at: &[f64; 6]| {
            if give_up() {
                return Err(GaveUp);
            }
            let found = self.score(finest, at, &mut parts);
            Ok((found.covered >= LEAST_COVERED).then(|| Guess {
                rigid: self.rigid(at),
                likeness: found.value,
            }))
        };
        let chosen = measure(&searched.at)?;
        let mut others = Vec::with_capacity(searched.others.len());
        for at in &searched.others {
            others.extend(measure(at)?);
        }
        others.sort_by(|a, b| b.likeness.total_cmp(&a.likeness));
        Ok(Guesses::of(
            chosen.into_iter().chain(others).take(MOST_GUESSES),
        ))
    }
}
