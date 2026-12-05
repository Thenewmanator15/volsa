//! What a fit works with: the copies of both scans at each size, the mask, the starts and how
//! far from them the search may look, and the likeness it climbs. The search itself is in
//! `finding`; what it found is judged in `judge`.

use volsa_core::{Grid, Patient, Point};

use super::copies::{GaveUp, NoCopy, level_sizes};
use super::levels::{Level, copies_of, levels, longest_side, scan_copies, together};
use super::likeness::{Likeness, likeness};
use super::places::{distance, middle, shared_middle, starts};
use super::{
    FARTHEST_MOVE_SHARE, FARTHEST_TURN_DEGREES, KEEP_COVER, NEAR_MOVE_MM, NEAR_TURN_DEGREES, Rigid,
};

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
    pub(super) fn climbed(&self, level: &Level, at: &[f64; 6], parts: &mut Vec<f64>) -> f64 {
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
