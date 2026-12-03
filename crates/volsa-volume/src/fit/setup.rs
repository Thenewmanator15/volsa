//! What a fit works with, and the fit itself: the copies at each size, the starts and the
//! search from coarse to fine. What it found is judged in `judge`.

use rayon::prelude::*;
use volsa_core::{Grid, Patient, Point};

use super::copies::{GaveUp, NoCopy, level_sizes};
use super::guesses::far_apart;
use super::levels::{Level, copies_of, levels, longest_side, scan_copies, together};
use super::likeness::{Likeness, likeness};
use super::places::{distance, middle, shared_middle, starts};
use super::polish::polish;
use super::search::{Found, Steps, climb};
use super::{
    FARTHEST_MOVE_SHARE, FARTHEST_TURN_DEGREES, FitProgress, KEEP_COVER, NEAR_MOVE_MM,
    NEAR_TURN_DEGREES, PROBE_MM, RIVAL_SHARE, Rigid, STARTS_KEPT, STEPS, TRIAL,
};

/// What the search found: the place chosen, whether another rivals it, and the other places
/// climbed to the finer copies, best first, none of them the same hill as one before it.
pub(super) struct Searched {
    pub at: [f64; 6],
    pub rivalled: bool,
    pub others: Vec<[f64; 6]>,
}

/// What a fit works with: the copies, coarsest first, and where the search starts.
pub(super) struct Setup {
    pub(super) levels: Vec<Level>,
    /// The point the turn is made about: the middle of what the two scans share as scanned.
    pub(super) about: [f64; 3],
    /// How far the first scan's farthest corner is from that point: a turn is counted in the
    /// millimetres it moves them, so that one step means as much along an axis as about it.
    pub(super) reach: f64,
    pub(super) corners: [Point<Patient>; 8],
    pub(super) starts: Vec<[f64; 6]>,
    /// How far, in degrees about each axis, a fit may turn from every start before it is not
    /// looked at.
    pub(super) farthest_turn: f64,
    /// How far, in millimetres, a fit may move from every start before it is not looked at.
    pub(super) farthest_move: f64,
}

impl Setup {
    /// The copies of both scans and of the mask, and the starts: with `near`, that place alone,
    /// searched only within [`NEAR_TURN_DEGREES`] and [`NEAR_MOVE_MM`] of it. `None` when the
    /// mask counts nothing.
    pub(super) fn new(
        first: &(impl Grid + ?Sized),
        second: &(impl Grid + ?Sized),
        mask: Option<&dyn Grid>,
        near: Option<&Rigid>,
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
        let about = [about.x, about.y, about.z];
        let (starts, farthest_turn, farthest_move) = match near {
            Some(start) => (
                vec![numbers(about, reach, start)],
                NEAR_TURN_DEGREES,
                NEAR_MOVE_MM,
            ),
            None => (
                starts(first, second, &firsts, &seconds, reach),
                FARTHEST_TURN_DEGREES,
                FARTHEST_MOVE_SHARE * longest_side(first).min(longest_side(second)),
            ),
        };
        if give_up() {
            return Err(NoCopy::GaveUp);
        }
        let mut setup = Self {
            levels: levels(&sizes, &firsts, &seconds, masks.as_ref()),
            about,
            reach,
            corners,
            starts,
            farthest_turn,
            farthest_move,
        };
        setup.hold_to_cover(give_up)?;
        Ok(Some(setup))
    }

    /// The fit six numbers stand for: the move, then the turns counted in millimetres at
    /// the corners.
    pub(super) fn rigid(&self, at: &[f64; 6]) -> Rigid {
        let [x, y, z, about_x, about_y, about_z] = *at;
        Rigid {
            turn: [about_x, about_y, about_z].map(|arc| arc / self.reach),
            about: self.about,
            shift: [x, y, z],
        }
    }

    pub(super) fn score(&self, level: &Level, at: &[f64; 6], parts: &mut Vec<f64>) -> Likeness {
        likeness(&level.fixed, &level.moving, &self.rigid(at), parts)
    }

    /// The six numbers that stand for `rigid` (its turn the same, made about this setup's point).
    pub(super) fn numbers_of(&self, rigid: &Rigid) -> [f64; 6] {
        numbers(self.about, self.reach, rigid)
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
        // A fine-tune's one start is turned: it is the place to cover from.
        let places = if places.is_empty() {
            self.starts.clone()
        } else {
            places
        };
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

    /// Whether six numbers lie within the farthest turn and the farthest move of some start
    /// (see [`FARTHEST_TURN_DEGREES`]): the search does not look beyond.
    pub(super) fn within(&self, at: &[f64; 6]) -> bool {
        let turn = self.farthest_turn.to_radians() * self.reach;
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

#[cfg(feature = "testkit")]
impl Setup {
    /// For trying the fit out: what the search climbs at `rigid` at each size, coarsest
    /// first, then the likeness and the cover on the finest copies.
    pub(super) fn climbed_with(&self, rigid: &Rigid) -> (Vec<f64>, f64, f64) {
        let at = self.numbers_of(rigid);
        let mut parts = Vec::new();
        let each = self
            .levels
            .iter()
            .map(|level| self.climbed(level, &at, &mut parts))
            .collect();
        let finest = self
            .levels
            .last()
            .map(|level| self.score(level, &at, &mut parts));
        (
            each,
            finest.map_or(0.0, |f| f.value),
            finest.map_or(0.0, |f| f.covered),
        )
    }
}

/// The six numbers that stand for `rigid`, its turn made about `about`, with turns counted in
/// the millimetres they move points `reach` away.
fn numbers(about: [f64; 3], reach: f64, rigid: &Rigid) -> [f64; 6] {
    let [ax, ay, az] = about;
    let there = rigid.first_to_second().apply(Point::new(ax, ay, az));
    let [tx, ty, tz] = rigid.turn.map(|angle| angle * reach);
    [there.x - ax, there.y - ay, there.z - az, tx, ty, tz]
}
