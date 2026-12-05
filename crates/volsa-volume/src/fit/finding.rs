//! The fit itself, over what [`Setup`] holds: every start climbed a little on the coarsest
//! copies, the best of them, far enough apart, refined on the finer ones, and the place chosen
//! at the finest, with whether another rivals it.

use rayon::prelude::*;

use super::copies::GaveUp;
use super::guesses::far_apart;
use super::polish::polish;
use super::search::{Found, Steps, climb};
use super::setup::Setup;
use super::{FitProgress, PROBE_MM, RIVAL_SHARE, STARTS_KEPT, STEPS, TRIAL};

/// What the search found: the place chosen, whether another rivals it, and the other places
/// climbed to the finer copies, best first, none of them the same hill as one before it.
pub(super) struct Searched {
    pub at: [f64; 6],
    pub rivalled: bool,
    pub others: Vec<[f64; 6]>,
}

impl Setup {
    /// Climb at one level from `start`, telling `said` how it goes.
    fn climb_at(
        &self,
        index: usize,
        start: [f64; 6],
        (first, last, most): (f64, f64, u32),
        give_up: &(dyn Fn() -> bool + Sync),
        said: &mut dyn FnMut(FitProgress),
    ) -> Result<Found, GaveUp> {
        let Some(level) = self.levels.get(index) else {
            return Err(GaveUp);
        };
        let mut parts = Vec::new();
        let mut score = |at: &[f64; 6]| (!give_up()).then(|| self.climbed(level, at, &mut parts));
        let value = score(&start).ok_or(GaveUp)?;
        let steps = Steps {
            first: first * level.size,
            last: last * level.size,
            most,
        };
        let levels = u8::try_from(self.levels.len()).unwrap_or(u8::MAX);
        let number = u8::try_from(index + 1).unwrap_or(u8::MAX);
        let mut told = |asked, likeness| {
            said(FitProgress {
                level: number,
                levels,
                asked,
                likeness,
            });
        };
        climb(&mut score, start, value, &steps, &mut told).ok_or(GaveUp)
    }

    /// The search, coarse to fine: every start climbed a little on the coarsest copies, the
    /// best few climbed to the end there and on each size between, and the one the finest
    /// copies find most alike refined there.
    pub(super) fn search(
        &self,
        give_up: &(dyn Fn() -> bool + Sync),
        said: &mut dyn FnMut(FitProgress),
    ) -> Result<Searched, GaveUp> {
        // Each start on a thread of its own: the coarsest copies are too small to share out.
        let mut tried: Vec<Found> = self
            .starts
            .par_iter()
            .map(|start| self.climb_at(0, *start, TRIAL, give_up, &mut |_| {}))
            .collect::<Result<_, _>>()?;
        // The best first; among equals, the earlier start, so that the order is fixed.
        tried.sort_by(|a, b| b.value.total_cmp(&a.value));
        let coarsest = self.levels.first().map_or(0, |level| level.side);
        let steps = STEPS.get(coarsest).copied().unwrap_or(TRIAL);
        let kept: Vec<Found> = tried
            .get(..STARTS_KEPT.min(tried.len()))
            .unwrap_or_default()
            .par_iter()
            .map(|start| self.climb_at(0, start.at, steps, give_up, &mut |_| {}))
            .collect::<Result<_, _>>()?;
        if let Some(found) = kept.iter().max_by(|a, b| a.value.total_cmp(&b.value)) {
            said(FitProgress {
                level: 1,
                levels: u8::try_from(self.levels.len()).unwrap_or(u8::MAX),
                asked: found.asked,
                likeness: found.value,
            });
        }
        let mut searched = self.choose_finer(&kept, give_up)?;
        let mut at = searched.at;
        if let Some(index) = self.levels.len().checked_sub(1).filter(|index| *index > 0) {
            let side = self.levels.get(index).map_or(0, |level| level.side);
            let steps = STEPS.get(side).copied().unwrap_or(TRIAL);
            at = self.climb_at(index, at, steps, give_up, said)?.at;
        }
        // The last step, on the finest copies: to the top of a quadratic fitted around it.
        if let Some(finest) = self.levels.last() {
            let mut parts = Vec::new();
            let mut score =
                |p: &[f64; 6]| (!give_up()).then(|| self.climbed(finest, p, &mut parts));
            let value = score(&at).ok_or(GaveUp)?;
            at = polish(&mut score, at, value, finest.size).ok_or(GaveUp)?.0;
        }
        searched.at = at;
        Ok(searched)
    }

    /// Which of the fits kept on the coarsest copies to refine on the finest, and whether
    /// another rivals it: each is climbed on every size between the coarsest and the finest,
    /// and the one most alike on the last of them is chosen. On the coarsest copies of a thin
    /// slab a wrong turn can look as alike as the right one, or more, while finer copies tell
    /// them apart. Among equals, the one found better coarsest. It is rivalled where another,
    /// more than twice [`PROBE_MM`] from it, is at least [`RIVAL_SHARE`] as alike: two places
    /// fit nearly as well, and nothing says which is right.
    fn choose_finer(
        &self,
        kept: &[Found],
        give_up: &(dyn Fn() -> bool + Sync),
    ) -> Result<Searched, GaveUp> {
        let mut ranked: Vec<&Found> = kept.iter().collect();
        ranked.sort_by(|a, b| b.value.total_cmp(&a.value));
        let between = 1..self.levels.len().saturating_sub(1);
        let valued: Vec<([f64; 6], f64)> = ranked
            .par_iter()
            .map(|found| {
                let mut last = (found.at, found.value);
                for index in between.clone() {
                    let side = self.levels.get(index).map_or(0, |level| level.side);
                    let steps = STEPS.get(side).copied().unwrap_or(TRIAL);
                    let climbed = self.climb_at(index, last.0, steps, give_up, &mut |_| {})?;
                    last = (climbed.at, climbed.value);
                }
                Ok(last)
            })
            .collect::<Result<_, _>>()?;
        let mut best: Option<(usize, [f64; 6], f64)> = None;
        for (index, (at, value)) in valued.iter().enumerate() {
            if best.is_none_or(|(_, _, most)| *value > most) {
                best = Some((index, *at, *value));
            }
        }
        let Some((chosen, at, most)) = best else {
            return Ok(Searched {
                at: [0.0; 6],
                rivalled: false,
                others: Vec::new(),
            });
        };
        let far = |other: &[f64; 6]| {
            let gap: f64 = at.iter().zip(other).map(|(a, b)| (a - b).powi(2)).sum();
            gap.sqrt() > 2.0 * PROBE_MM
        };
        let rivalled = valued
            .iter()
            .any(|(other, value)| far(other) && *value >= RIVAL_SHARE * most);
        // The others, best first (among equals, the one found better coarsest), each left out
        // where it is the same hill as the chosen one or a better other.
        let mut others: Vec<(usize, [f64; 6], f64)> = valued
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != chosen)
            .map(|(index, (place, value))| (index, *place, *value))
            .collect();
        others.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        let ranked: Vec<[f64; 6]> = std::iter::once(at)
            .chain(others.iter().map(|(_, place, _)| *place))
            .collect();
        let others = far_apart(&ranked).into_iter().skip(1).collect();
        Ok(Searched {
            at,
            rivalled,
            others,
        })
    }
}
