//! The search for the six numbers: Powell's method, which needs no slopes. It searches along
//! one direction at a time and, after each round, adds the way the round went as a new
//! direction, so that it follows a ridge that runs between the axes: a turn about one axis
//! that pays only with a move along another, as a slab or a mask far from the middle of the
//! scan gives. A search along the axes alone (a pattern search) was tried first and stopped
//! on such ridges. Each line is searched by golden sections inside a bracket, never by
//! fitting parabolas, which the roughness of mutual information at the scale of a voxel
//! leads astray. It takes no more likenesses than it is given and goes the same way every
//! time.

/// Steps of the search at one level, in millimetres; a turn is counted by how far it moves
/// the corners of the first scan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Steps {
    /// The first step along each line, either way.
    pub first: f64,
    /// How finely each line is searched: it stops when the bracket is narrower than this.
    pub last: f64,
    /// The most likenesses it may ask for.
    pub most: u32,
}

/// Where a search ended: the six numbers, how alike the scans are there, and how many
/// likenesses it asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Found {
    pub at: [f64; 6],
    pub value: f64,
    pub asked: u32,
}

/// A step must be better than where it is by more than this to be taken: so that the search
/// does not wander where the likeness is flat, as it is with scans already lined up.
const BETTER_BY: f64 = 1e-6;

/// A round of the search that gains less than this ends it: at the top, gains this small are
/// no more than the roughness of the likeness, and would only spend steps.
const ROUND_GAIN: f64 = 2e-5;

/// How many times a bracket may double before the line is searched within it.
const MOST_DOUBLINGS: u32 = 5;

/// The golden section: the share of a bracket's larger part at which the next probe goes.
const GOLDEN: f64 = 0.381_966_011_250_105;

/// What a search asks: the likeness at six numbers, or `None` when it is to be given up.
pub(super) type Score<'a> = dyn FnMut(&[f64; 6]) -> Option<f64> + 'a;

/// `at` moved `t` along `way`.
fn along(at: &[f64; 6], way: &[f64; 6], t: f64) -> [f64; 6] {
    let mut point = *at;
    for (number, part) in point.iter_mut().zip(way) {
        *number += t * part;
    }
    point
}

/// Climb from `start`, whose likeness is `value`, by `steps`; `told` hears the likenesses
/// asked for so far and the best found, after each round. `None` when given up.
pub(super) fn climb(
    score: &mut Score<'_>,
    start: [f64; 6],
    value: f64,
    steps: &Steps,
    told: &mut dyn FnMut(u32, f64),
) -> Option<Found> {
    let mut search = Search {
        score,
        asked: 0,
        steps: *steps,
    };
    let axes: [[f64; 6]; 6] =
        std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
    let (mut directions, mut on_axes) = (axes, true);
    let (mut at, mut best) = (start, value);
    while !search.spent() {
        let (from, before) = (at, best);
        let (mut most_gained, mut which) = (0.0, 0);
        for (index, direction) in directions.iter().enumerate() {
            let (to, reached) = search.line(at, best, direction)?;
            if reached - best > most_gained {
                (most_gained, which) = (reached - best, index);
            }
            (at, best) = (to, reached);
        }
        told(search.asked, best);
        if best <= before + ROUND_GAIN {
            // The directions gathered can come to lie nearly in one another and miss a way
            // up; the axes are searched once more before the search ends.
            if on_axes {
                break;
            }
            (directions, on_axes) = (axes, true);
            continue;
        }
        on_axes = false;
        // The way the round went, as one direction: searched along, and kept in place of
        // the direction that gained most, which it mostly holds already.
        let went = along(&at, &from, -1.0);
        let length = went.iter().map(|v| v * v).sum::<f64>().sqrt();
        if length > steps.last {
            let way = went.map(|v| v / length);
            (at, best) = search.line(at, best, &way)?;
            if let Some(slot) = directions.get_mut(which) {
                *slot = way;
            }
        }
    }
    Some(Found {
        at,
        value: best,
        asked: search.asked,
    })
}

struct Search<'s, 'a> {
    score: &'s mut Score<'a>,
    asked: u32,
    steps: Steps,
}

impl Search<'_, '_> {
    /// The likeness `t` along `way` from `at`.
    fn ask(&mut self, at: &[f64; 6], way: &[f64; 6], t: f64) -> Option<f64> {
        self.asked += 1;
        (self.score)(&along(at, way, t))
    }

    fn spent(&self) -> bool {
        self.asked >= self.steps.most
    }

    /// The best place along `way` from `at` (where the likeness is `value`): a bracket found
    /// by a step either way and doubling, then golden sections of it down to the last step.
    fn line(&mut self, at: [f64; 6], value: f64, way: &[f64; 6]) -> Option<([f64; 6], f64)> {
        let step = self.steps.first;
        if self.spent() {
            return Some((at, value));
        }
        let ahead = self.ask(&at, way, step)?;
        let better = if ahead > value + BETTER_BY {
            Some((1.0, ahead))
        } else if self.spent() {
            return Some((at, value));
        } else {
            let behind = self.ask(&at, way, -step)?;
            (behind > value + BETTER_BY).then_some((-1.0, behind))
        };
        let (mut low, mut middle, mut high, mut top) = match better {
            None => (-step, 0.0, step, value),
            Some((sign, there)) => {
                let (back, best, next, top) = self.bracket(&at, way, sign, there)?;
                (back.min(next), best, back.max(next), top)
            }
        };
        while high - low > self.steps.last && !self.spent() {
            let probe = if high - middle > middle - low {
                middle + GOLDEN * (high - middle)
            } else {
                middle - GOLDEN * (middle - low)
            };
            let there = self.ask(&at, way, probe)?;
            if there > top + BETTER_BY {
                if probe > middle {
                    low = middle;
                } else {
                    high = middle;
                }
                (middle, top) = (probe, there);
            } else if probe > middle {
                high = probe;
            } else {
                low = probe;
            }
        }
        Some((along(&at, way, middle), top))
    }

    /// Steps along `way` in the direction of `sign`, doubling, while the likeness grows, from
    /// the first step, where it is `there`:
    /// the last three places and the best likeness, the best place between the other two.
    fn bracket(
        &mut self,
        at: &[f64; 6],
        way: &[f64; 6],
        sign: f64,
        there: f64,
    ) -> Option<(f64, f64, f64, f64)> {
        let step = self.steps.first;
        // The first step, already asked for, was better than where the line starts.
        let (mut back, mut middle, mut top) = (0.0, sign * step, there);
        let mut stride = step;
        for _ in 0..MOST_DOUBLINGS {
            stride *= 2.0;
            let next = middle + sign * stride;
            if self.spent() {
                return Some((back, middle, next, top));
            }
            let further = self.ask(at, way, next)?;
            if further <= top + BETTER_BY {
                return Some((back, middle, next, top));
            }
            (back, middle, top) = (middle, next, further);
        }
        Some((back, middle, middle + sign * stride, top))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A smooth hill with its top at `top`.
    fn hill(top: [f64; 6]) -> impl FnMut(&[f64; 6]) -> Option<f64> {
        move |at| {
            let off: f64 = at.iter().zip(top).map(|(a, t)| (a - t).powi(2)).sum();
            Some(1.0 / (1.0 + off / 100.0))
        }
    }

    fn steps(most: u32) -> Steps {
        Steps {
            first: 4.0,
            last: 0.01,
            most,
        }
    }

    #[test]
    fn the_search_climbs_to_the_top_of_a_hill() {
        let top = [12.0, -7.0, 3.5, 20.0, -15.0, 1.0];
        let mut score = hill(top);
        let start = score(&[0.0; 6]).expect("a number");
        let found =
            climb(&mut score, [0.0; 6], start, &steps(2000), &mut |_, _| {}).expect("not given up");
        for (at, want) in found.at.iter().zip(top) {
            assert!((at - want).abs() < 0.1, "{:?}", found.at);
        }
        assert!(found.asked < 2000, "{}", found.asked);
    }

    #[test]
    fn the_search_follows_a_ridge_between_the_axes() {
        // Narrow across the line where the first and fourth numbers are equal, gentle along
        // it: a step along either axis alone loses.
        let mut score = |at: &[f64; 6]| {
            let across = at[0] - at[3];
            let along = at[0] + at[3] - 30.0;
            let rest: f64 = at[1..3].iter().chain(&at[4..]).map(|v| v * v).sum();
            Some(-(400.0 * across * across + along * along + rest))
        };
        let start = score(&[0.0; 6]).expect("a number");
        let found =
            climb(&mut score, [0.0; 6], start, &steps(3000), &mut |_, _| {}).expect("not given up");
        assert!((found.at[0] - 15.0).abs() < 0.2, "{:?}", found.at);
        assert!((found.at[3] - 15.0).abs() < 0.2, "{:?}", found.at);
    }

    /// Shows WP-F8.
    #[test]
    fn the_search_asks_no_more_than_it_is_given() {
        let mut score = hill([40.0; 6]);
        let start = score(&[0.0; 6]).expect("a number");
        let found =
            climb(&mut score, [0.0; 6], start, &steps(30), &mut |_, _| {}).expect("not given up");
        assert!(found.asked <= 30, "{}", found.asked);
    }

    #[test]
    fn on_the_top_the_search_does_not_move() {
        let mut score = hill([0.0; 6]);
        let found =
            climb(&mut score, [0.0; 6], 1.0, &steps(2000), &mut |_, _| {}).expect("not given up");
        assert_eq!(found.at, [0.0; 6]);
    }

    /// Shows WP-F8.
    #[test]
    fn a_search_given_up_stops_at_once() {
        let mut asked = 0;
        let mut score = |_: &[f64; 6]| {
            asked += 1;
            (asked < 5).then_some(0.5)
        };
        assert!(climb(&mut score, [0.0; 6], 0.5, &steps(2000), &mut |_, _| {}).is_none());
        assert_eq!(asked, 5);
    }
}
