//! What a fit works with, and the fit itself: the copies at each size, the starts, the
//! search from coarse to fine, and the judgment of what it found.

use rayon::prelude::*;
use volsa_core::{Grid, Patient, Point};

use super::copies::{GaveUp, NoCopy, level_sizes};
use super::levels::{Level, copies_of, levels, longest_side, scan_copies, together};
use super::likeness::{Likeness, likeness};
use super::places::{distance, middle, shared_middle, starts};
use super::polish::polish;
use super::search::{Found, Steps, climb};
use super::verdict::verdict;
use super::{
    FARTHEST_MOVE_SHARE, FARTHEST_TURN_DEGREES, Fit, FitOutcome, FitProgress, KEEP_COVER, PROBE_MM,
    Rigid, STARTS_KEPT, STEPS, TRIAL,
};

/// What a fit works with: the copies, coarsest first, and where the search starts.
pub(super) struct Setup {
    levels: Vec<Level>,
    /// The point the turn is made about: the middle of what the two scans share as scanned.
    about: [f64; 3],
    /// How far the first scan's farthest corner is from that point: a turn is counted in the
    /// millimetres it moves them, so that one step means as much along an axis as about it.
    reach: f64,
    corners: [Point<Patient>; 8],
    starts: Vec<[f64; 6]>,
    /// How far, in millimetres, a fit may move from every start before it is not looked at.
    farthest_move: f64,
}

impl Setup {
    /// The copies of both scans and of the mask, and the starts. `None` when the mask counts
    /// nothing.
    pub(super) fn new(
        first: &(impl Grid + ?Sized),
        second: &(impl Grid + ?Sized),
        mask: Option<&dyn Grid>,
        give_up: &(dyn Fn() -> bool + Sync),
    ) -> Result<Option<Self>, NoCopy> {
        let sizes = level_sizes(first);
        let (firsts, head) = scan_copies(first, &sizes, give_up)?;
        let (seconds, _) = scan_copies(second, &sizes, give_up)?;
        let masks = mask
            .map(|mask| copies_of(mask, &sizes, give_up))
            .transpose()?;
        if masks
            .as_ref()
            .is_some_and(|[_, _, fine]| fine.values().iter().all(|w| w.is_nan() || *w <= 0.0))
        {
            return Ok(None);
        }
        // Only the head of the first counts, within the mask where there is one.
        let masks = together(masks, head);
        // The middle copies are fine enough to find the middle of what the scans share.
        let [_, between_first, _] = &firsts;
        let [_, between_second, _] = &seconds;
        let between_mask = masks.as_ref().map(|[_, between, _]| between);
        let about =
            shared_middle(between_first, between_second, between_mask).unwrap_or(middle(first));
        let corners = first.corners();
        let reach = corners
            .iter()
            .map(|c| distance(*c, about))
            .fold(1.0, f64::max);
        let starts = starts(first, second, &firsts, &seconds, reach);
        let smaller = longest_side(first).min(longest_side(second));
        if give_up() {
            return Err(NoCopy::GaveUp);
        }
        let mut setup = Self {
            levels: levels(&sizes, &firsts, &seconds, masks.as_ref()),
            about: [about.x, about.y, about.z],
            reach,
            corners,
            starts,
            farthest_move: FARTHEST_MOVE_SHARE * smaller,
        };
        setup.hold_to_cover(give_up)?;
        Ok(Some(setup))
    }

    /// The fit six numbers stand for: the move, then the turns counted in millimetres at
    /// the corners.
    fn rigid(&self, at: &[f64; 6]) -> Rigid {
        let [x, y, z, about_x, about_y, about_z] = *at;
        Rigid {
            turn: [about_x, about_y, about_z].map(|arc| arc / self.reach),
            about: self.about,
            shift: [x, y, z],
        }
    }

    fn score(&self, level: &Level, at: &[f64; 6], parts: &mut Vec<f64>) -> Likeness {
        likeness(&level.fixed, &level.moving, &self.rigid(at), parts)
    }

    /// The six numbers that stand for `rigid` (its turn the same, made about this setup's point).
    #[cfg(test)]
    pub(super) fn numbers_of(&self, rigid: &Rigid) -> [f64; 6] {
        let [ax, ay, az] = self.about;
        let there = rigid.first_to_second().apply(Point::new(ax, ay, az));
        let [tx, ty, tz] = rigid.turn.map(|angle| angle * self.reach);
        [there.x - ax, there.y - ay, there.z - az, tx, ty, tz]
    }

    /// On the finest copies, the likeness at six numbers and what the search climbs there.
    #[cfg(test)]
    pub(super) fn on_finest(&self, at: &[f64; 6]) -> Option<(Likeness, f64)> {
        let finest = self.levels.last()?;
        let mut parts = Vec::new();
        Some((
            self.score(finest, at, &mut parts),
            self.climbed(finest, at, &mut parts),
        ))
    }

    /// How much of the first each level's second covers from the best starting place.
    fn hold_to_cover(&mut self, give_up: &(dyn Fn() -> bool + Sync)) -> Result<(), GaveUp> {
        let places: Vec<[f64; 6]> = self
            .starts
            .iter()
            .filter(|start| start.iter().skip(3).all(|turn| *turn == 0.0))
            .copied()
            .collect();
        let mut parts = Vec::new();
        let mut covered = Vec::with_capacity(self.levels.len());
        for level in &self.levels {
            let mut most = 0.0_f64;
            for place in &places {
                if give_up() {
                    return Err(GaveUp);
                }
                most = most.max(self.score(level, place, &mut parts).covered);
            }
            covered.push(most);
        }
        for (level, most) in self.levels.iter_mut().zip(covered) {
            level.covered_from = most;
        }
        Ok(())
    }

    /// Whether six numbers lie within [`FARTHEST_TURN_DEGREES`] and the farthest move of some
    /// start: the search does not look beyond.
    pub(super) fn within(&self, at: &[f64; 6]) -> bool {
        let turn = FARTHEST_TURN_DEGREES.to_radians() * self.reach;
        self.starts.iter().any(|start| {
            let moved: f64 = at
                .iter()
                .zip(start)
                .take(3)
                .map(|(a, s)| (a - s).powi(2))
                .sum();
            let turned = at
                .iter()
                .zip(start)
                .skip(3)
                .all(|(a, s)| (a - s).abs() <= turn);
            moved.sqrt() <= self.farthest_move && turned
        })
    }

    /// What the search climbs: the likeness, lowered in proportion where the second covers
    /// less than [`KEEP_COVER`] of what it covers from the best start, and nothing beyond
    /// where the search looks.
    fn climbed(&self, level: &Level, at: &[f64; 6], parts: &mut Vec<f64>) -> f64 {
        if !self.within(at) {
            return 0.0;
        }
        let found = self.score(level, at, parts);
        let held = KEEP_COVER * level.covered_from;
        if held > 0.0 && found.covered < held {
            found.value * found.covered / held
        } else {
            found.value
        }
    }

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
    /// best few climbed to the end there, and the best of those refined on each finer size.
    pub(super) fn search(
        &self,
        give_up: &(dyn Fn() -> bool + Sync),
        said: &mut dyn FnMut(FitProgress),
    ) -> Result<[f64; 6], GaveUp> {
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
        // The best; among equals, the one from the better start.
        let mut best: Option<Found> = None;
        for found in kept {
            if best.is_none_or(|best| found.value > best.value) {
                best = Some(found);
            }
        }
        if let Some(found) = best {
            said(FitProgress {
                level: 1,
                levels: u8::try_from(self.levels.len()).unwrap_or(u8::MAX),
                asked: found.asked,
                likeness: found.value,
            });
        }
        let mut at = best.map_or([0.0; 6], |found| found.at);
        for index in 1..self.levels.len() {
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
        Ok(at)
    }

    /// What the search found, measured on the finest copies, and whether it is to be used.
    pub(super) fn judge(
        &self,
        at: &[f64; 6],
        give_up: &(dyn Fn() -> bool + Sync),
    ) -> Result<FitOutcome, GaveUp> {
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
        let found = Fit {
            rigid,
            before: before.value,
            after: after.value,
            covered: after.covered,
            standout,
        };
        let moved = Rigid::NONE.farthest_apart(&rigid, &self.corners);
        Ok(verdict(found, moved))
    }
}
